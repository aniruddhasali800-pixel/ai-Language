#!/usr/bin/env node

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const SALI_PKG_ROOT = path.resolve(__dirname, "..");
const TEMPLATES_DIR = path.join(SALI_PKG_ROOT, "templates");

function printUsage() {
  console.log(`sali - CLI for .si and .one web applications

Usage:
  sali create <project-name> [--skip-install] [--force]
  sali add module <module-name> [--force]
  sali check <file.si|file.one>
  sali build [file.si|file.one] [--out <dir>]
  sali dev [file.si|file.one] [--out <dir>] [--port <port>]

Commands:
  create      Create a complete Next.js + .si project folder and install packages
  add module  Create a reusable .si module inside modules/<name>/
  check       Parse and type-check a .si or .one file via the Rust compiler
  build       Compile .si or .one into React/Next.js TSX and route handlers
  dev         Build the app, watch .si/.one files, and run Next.js dev server
`);
}

function toPascalCase(name) {
  return name
    .split(/[-_]+/)
    .filter(Boolean)
    .map((p) => p.charAt(0).toUpperCase() + p.slice(1))
    .join("");
}

function findCompilerInvocation() {
  const exeName = process.platform === "win32" ? "compiler.exe" : "compiler";
  const candidates = [
    path.join(process.cwd(), "compiler", "target", "release", exeName),
    path.join(process.cwd(), "..", "compiler", "target", "release", exeName),
    path.join(SALI_PKG_ROOT, "..", "compiler", "target", "release", exeName),
    path.join(SALI_PKG_ROOT, "compiler", "bin", exeName),
    path.join(process.cwd(), "compiler", "target", "debug", exeName),
    path.join(SALI_PKG_ROOT, "..", "compiler", "target", "debug", exeName),
  ];

  for (const binPath of candidates) {
    if (fs.existsSync(binPath)) {
      return { bin: binPath, baseArgs: [] };
    }
  }

  const cargoManifests = [
    path.join(process.cwd(), "compiler", "Cargo.toml"),
    path.join(SALI_PKG_ROOT, "..", "compiler", "Cargo.toml"),
    path.join(SALI_PKG_ROOT, "compiler", "Cargo.toml"),
  ];
  for (const manifest of cargoManifests) {
    if (fs.existsSync(manifest)) {
      return {
        bin: "cargo",
        baseArgs: ["run", "--quiet", "--manifest-path", manifest, "--"],
      };
    }
  }

  console.error(
    "Could not locate the Sali Rust compiler binary or Cargo.toml. Install Rust stable and build compiler/ with `cargo build --release`."
  );
  process.exit(1);
}

function runCompiler(args) {
  const { bin, baseArgs } = findCompilerInvocation();
  const res = spawnSync(bin, [...baseArgs, ...args], {
    stdio: "inherit",
    cwd: process.cwd(),
  });
  if (res.error) {
    console.error(`Failed to invoke compiler (${bin}): ${res.error.message}`);
    return 1;
  }
  return res.status ?? 1;
}

function copyTemplateDir(src, dest) {
  fs.mkdirSync(dest, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const srcPath = path.join(src, entry.name);
    const destName = entry.name === "_gitignore" ? ".gitignore" : entry.name === "_env.example" ? ".env.example" : entry.name;
    const destPath = path.join(dest, destName);
    if (entry.isDirectory()) {
      copyTemplateDir(srcPath, destPath);
    } else if (entry.isFile()) {
      fs.copyFileSync(srcPath, destPath);
    }
  }
}

function findProjectRoot(startDir = process.cwd()) {
  let dir = path.resolve(startDir);
  for (let i = 0; i < 6; i += 1) {
    if (fs.existsSync(path.join(dir, "sali.config.json"))) {
      return dir;
    }
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }
  const demoLang = path.join(startDir, "demo-language");
  if (fs.existsSync(path.join(demoLang, "sali.config.json"))) {
    return demoLang;
  }
  return path.resolve(startDir);
}

function readProjectConfig(projectRoot) {
  const cfgPath = path.join(projectRoot, "sali.config.json");
  if (!fs.existsSync(cfgPath)) return null;
  try {
    return JSON.parse(fs.readFileSync(cfgPath, "utf8"));
  } catch (err) {
    console.error(`Invalid JSON in ${cfgPath}: ${err.message}`);
    process.exit(1);
  }
}

function resolveOutDir(explicitOut, projectRoot, config) {
  if (explicitOut) {
    return path.resolve(process.cwd(), explicitOut);
  }
  if (config?.outDir) {
    return path.resolve(projectRoot, config.outDir);
  }
  if (fs.existsSync(path.join(projectRoot, "package.json"))) {
    return projectRoot;
  }
  const siblingDemo = path.join(projectRoot, "demo");
  if (fs.existsSync(path.join(siblingDemo, "package.json"))) {
    return siblingDemo;
  }
  return projectRoot;
}

function resolveEntries(explicitFile, projectRoot, config) {
  if (explicitFile) {
    return [path.resolve(process.cwd(), explicitFile)];
  }
  if (config?.pages && Array.isArray(config.pages) && config.pages.length > 0) {
    return config.pages.map((p) => path.resolve(projectRoot, p));
  }
  if (config?.entry) {
    return [path.resolve(projectRoot, config.entry)];
  }
  const homepageCandidate = path.join(projectRoot, "pages", "homepage.si");
  if (fs.existsSync(homepageCandidate)) {
    return [homepageCandidate];
  }
  const helloCandidate = path.join(projectRoot, "examples", "hello.si");
  if (fs.existsSync(helloCandidate)) {
    return [helloCandidate];
  }
  console.error("No .si/.one entry file specified and no sali.config.json found.");
  process.exit(1);
}

function buildEntries(entries, outDir) {
  for (const entry of entries) {
    const status = runCompiler(["build", entry, "--out", outDir]);
    if (status !== 0) {
      return status;
    }
  }
  return 0;
}

function handleCreate(projectName, skipInstall, force) {
  if (!projectName || projectName.startsWith("-")) {
    console.error("Usage: sali create <project-name> [--skip-install] [--force]");
    process.exit(1);
  }

  const targetDir = path.resolve(process.cwd(), projectName);
  const templateProject = path.join(TEMPLATES_DIR, "project");
  const configPath = path.join(targetDir, "sali.config.json");

  if (fs.existsSync(configPath) && !force) {
    console.error(
      `Project already exists at ${targetDir} (pass --force to overwrite template files).`
    );
    process.exit(1);
  }

  if (fs.existsSync(templateProject)) {
    copyTemplateDir(templateProject, targetDir);
  } else {
    // Portable language-only kit fallback: create a pure .si starter workspace.
    fs.mkdirSync(path.join(targetDir, "pages"), { recursive: true });
    fs.mkdirSync(path.join(targetDir, "modules"), { recursive: true });
    fs.writeFileSync(
      path.join(targetDir, "pages", "homepage.si"),
      `<Page title="Hello from Sali">
  <Border color="#786cff" size="2px" radius="16px" padding="24px">
    <Heading>Hello from Sali</Heading>
    <Text>Written in .si and compiled by Rust.</Text>
    <Button>Click me</Button>
  </Border>
</Page>
`,
      "utf8"
    );
    fs.writeFileSync(
      configPath,
      `${JSON.stringify(
        {
          name: projectName,
          entry: "pages/homepage.si",
          pages: ["pages/homepage.si"],
          outDir: "./out",
        },
        null,
        2
      )}\n`,
      "utf8"
    );
  }

  const safePkgName = path
    .basename(targetDir)
    .toLowerCase()
    .replace(/[^a-z0-9-_]+/g, "-");

  const pkgPath = path.join(targetDir, "package.json");
  if (fs.existsSync(pkgPath)) {
    const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
    pkg.name = safePkgName || "sali-app";
    fs.writeFileSync(pkgPath, `${JSON.stringify(pkg, null, 2)}\n`, "utf8");
  }

  if (fs.existsSync(configPath)) {
    const cfg = JSON.parse(fs.readFileSync(configPath, "utf8"));
    cfg.name = safePkgName || "sali-app";
    fs.writeFileSync(configPath, `${JSON.stringify(cfg, null, 2)}\n`, "utf8");
  }

  // Compile initial .si pages using the Rust compiler.
  const cfg = readProjectConfig(targetDir);
  const entries = resolveEntries(null, targetDir, cfg);
  const outDir = resolveOutDir(null, targetDir, cfg);
  const buildStatus = buildEntries(entries, outDir);
  if (buildStatus !== 0) {
    process.exit(buildStatus);
  }

  if (!skipInstall && fs.existsSync(pkgPath)) {
    console.log(`\nInstalling React and Next.js dependencies in ${targetDir}...`);
    const npmCmd = process.platform === "win32" ? "npm.cmd" : "npm";
    const installRes = spawnSync(npmCmd, ["install"], {
      cwd: targetDir,
      stdio: "inherit",
      shell: process.platform === "win32",
    });
    if (installRes.status !== 0) {
      console.error("npm install failed inside created project.");
      process.exit(installRes.status ?? 1);
    }
  }

  console.log(`\nCreated Sali project at ${targetDir}`);
  console.log("Next steps:");
  console.log(`  cd ${projectName}`);
  if (fs.existsSync(pkgPath)) {
    console.log("  npm run dev");
  } else {
    console.log("  sali add module home");
    console.log("  sali check pages/homepage.si");
    console.log("  sali build pages/homepage.si --out ./out");
  }
}

function handleAddModule(kind, rawName, force) {
  if (kind !== "module" || !rawName || rawName.startsWith("-")) {
    console.error("Usage: sali add module <name> [--force]");
    process.exit(1);
  }
  if (!/^[a-zA-Z][a-zA-Z0-9_-]*$/.test(rawName)) {
    console.error(
      `Invalid module name '${rawName}'. Use letters, numbers, '-' or '_', starting with a letter.`
    );
    process.exit(1);
  }

  const projectRoot = findProjectRoot();
  const folderName = rawName.toLowerCase();
  const componentName = toPascalCase(folderName);
  const moduleDir = path.join(projectRoot, "modules", folderName);
  const moduleFile = path.join(moduleDir, `${componentName}.si`);

  if (fs.existsSync(moduleFile) && !force) {
    console.error(`Module already exists at ${moduleFile} (pass --force to overwrite).`);
    process.exit(1);
  }

  fs.mkdirSync(moduleDir, { recursive: true });
  const content = `component ${componentName}(
  title: Text = "${componentName}",
  subtitle: Text = "Reusable ${folderName} module written in .si",
  accent: Color = "#786cff"
) {
  <Box margin="14px 0 0 0" padding="14px" background="#F8FAFC" border="1px solid {accent}" radius="12px">
    <Heading color="#0F172A">{title}</Heading>
    <Text color="#334155">{subtitle}</Text>
  </Box>
}
`;
  fs.writeFileSync(moduleFile, content, "utf8");
  console.log(`Added Sali module at ${moduleFile}`);
  console.log("Import and use it in a .si page:");
  console.log(`  import ${componentName} from "../modules/${folderName}/${componentName}"`);
  console.log(`  <${componentName} title="${componentName}" />`);
}

function collectSourceFiles(dir) {
  const files = [];
  if (!fs.existsSync(dir)) return files;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (["node_modules", ".next", "target"].includes(entry.name)) continue;
      files.push(...collectSourceFiles(full));
    } else if (entry.isFile() && (entry.name.endsWith(".si") || entry.name.endsWith(".one"))) {
      files.push(full);
    }
  }
  return files;
}

function snapshotMtimes(watchRoot) {
  const map = new Map();
  for (const f of collectSourceFiles(watchRoot)) {
    try {
      map.set(f, fs.statSync(f).mtimeMs);
    } catch {
      // Ignore transient editor save errors
    }
  }
  return map;
}

function hasChanges(prev, next) {
  if (prev.size !== next.size) return true;
  for (const [k, v] of next.entries()) {
    if (prev.get(k) !== v) return true;
  }
  return false;
}

function handleDev(explicitFile, explicitOut, port) {
  const projectRoot = findProjectRoot();
  const config = readProjectConfig(projectRoot);
  const outDir = resolveOutDir(explicitOut, projectRoot, config);
  const entries = resolveEntries(explicitFile, projectRoot, config);

  const nextBin = path.join(outDir, "node_modules", "next", "dist", "bin", "next");
  if (!fs.existsSync(path.join(outDir, "package.json")) || !fs.existsSync(nextBin)) {
    console.error(
      `Next.js dependencies not found in ${outDir}. Run 'npm install' inside ${outDir} first.`
    );
    process.exit(1);
  }

  const buildStatus = buildEntries(entries, outDir);
  if (buildStatus !== 0) {
    process.exit(buildStatus);
  }

  const nextArgs = [nextBin, "dev"];
  if (port) {
    nextArgs.push("-p", port);
  }

  console.log(`\nStarting Next.js dev server in ${outDir}...`);
  const devProc = spawn(process.execPath, nextArgs, {
    cwd: outDir,
    stdio: "inherit",
  });

  let lastMtimes = snapshotMtimes(projectRoot);
  const watchTimer = setInterval(() => {
    const nextMtimes = snapshotMtimes(projectRoot);
    if (hasChanges(lastMtimes, nextMtimes)) {
      lastMtimes = nextMtimes;
      console.log("\nDetected .si/.one change, rebuilding...");
      buildEntries(entries, outDir);
    }
  }, 500);

  const shutdown = () => {
    clearInterval(watchTimer);
    if (!devProc.killed) devProc.kill("SIGINT");
  };
  process.on("SIGINT", shutdown);
  process.on("SIGTERM", shutdown);

  devProc.on("exit", (code) => {
    clearInterval(watchTimer);
    process.exit(code ?? 0);
  });
}

function main() {
  const argv = process.argv.slice(2);
  if (argv.length === 0 || argv[0] === "-h" || argv[0] === "--help") {
    printUsage();
    process.exit(0);
  }

  const cmd = argv[0];
  const force = argv.includes("--force");
  const skipInstall = argv.includes("--skip-install");

  if (cmd === "create") {
    handleCreate(argv[1], skipInstall, force);
    return;
  }

  if (cmd === "add") {
    handleAddModule(argv[1], argv[2], force);
    return;
  }

  let file = null;
  let out = null;
  let port = null;
  for (let i = 1; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === "--out" && i + 1 < argv.length) {
      out = argv[i + 1];
      i += 1;
    } else if (a === "--port" && i + 1 < argv.length) {
      port = argv[i + 1];
      i += 1;
    } else if (!a.startsWith("-") && !file) {
      file = a;
    } else {
      console.error(`Unknown or unexpected argument: ${a}`);
      process.exit(1);
    }
  }

  const projectRoot = findProjectRoot();
  const config = readProjectConfig(projectRoot);
  const outDir = resolveOutDir(out, projectRoot, config);

  if (cmd === "check") {
    if (!file) {
      console.error("Usage: sali check <file.si|file.one>");
      process.exit(1);
    }
    process.exit(runCompiler(["check", path.resolve(process.cwd(), file)]));
  } else if (cmd === "build") {
    const entries = resolveEntries(file, projectRoot, config);
    process.exit(buildEntries(entries, outDir));
  } else if (cmd === "dev") {
    handleDev(file, out, port);
  } else {
    console.error(`Unknown command '${cmd}'.`);
    printUsage();
    process.exit(1);
  }
}

main();
