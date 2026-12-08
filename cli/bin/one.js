#!/usr/bin/env node

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, "..", "..");
const COMPILER_DIR = path.join(REPO_ROOT, "compiler");
const DEFAULT_DEMO_DIR = path.join(REPO_ROOT, "demo");
const DEMO_LANGUAGE_MODULES_DIR = path.join(REPO_ROOT, "demo-language", "modules");

function printUsage() {
  console.log(`One CLI - build and run .one and .si web applications

Usage:
  one check  <file.one|file.si>
  one build  <file.one|file.si> [--out <demo-dir>]
  one dev    <file.one|file.si> [--out <demo-dir>] [--port <port>]
  one create module <name> [--force]

Commands:
  check          Parse and type-check a .one or .si file and its imports
  build          Compile .one or .si into React/Next.js TSX and Node.js route handlers
  dev            Build source output, watch .one/.si files, and run Next.js dev server
  create module  Create a starter module inside demo-language/modules/<name>/
`);
}

function parseArgs(argv) {
  const args = argv.slice(2);
  if (args.length === 0 || args[0] === "-h" || args[0] === "--help") {
    return { help: true };
  }

  const command = args[0];
  if (command === "create") {
    const kind = args[1];
    const name = args[2];
    const force = args.includes("--force");
    if (args.includes("-h") || args.includes("--help")) {
      return { help: true };
    }
    return { help: false, command: "create", kind, name, force };
  }

  let file = null;
  let outDir = DEFAULT_DEMO_DIR;
  let port = null;

  for (let i = 1; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === "--out" && i + 1 < args.length) {
      outDir = path.resolve(process.cwd(), args[i + 1]);
      i += 1;
    } else if (arg === "--port" && i + 1 < args.length) {
      port = args[i + 1];
      i += 1;
    } else if (arg === "-h" || arg === "--help") {
      return { help: true };
    } else if (!arg.startsWith("-") && !file) {
      file = path.resolve(process.cwd(), arg);
    } else {
      console.error(`Unknown or unexpected argument: ${arg}`);
      process.exit(1);
    }
  }

  return { help: false, command, file, outDir, port };
}

function findCompilerBinary() {
  const exeName = process.platform === "win32" ? "compiler.exe" : "compiler";
  const releaseBin = path.join(COMPILER_DIR, "target", "release", exeName);
  if (fs.existsSync(releaseBin)) {
    return { bin: releaseBin, baseArgs: [] };
  }
  const debugBin = path.join(COMPILER_DIR, "target", "debug", exeName);
  if (fs.existsSync(debugBin)) {
    return { bin: debugBin, baseArgs: [] };
  }
  return {
    bin: "cargo",
    baseArgs: [
      "run",
      "--quiet",
      "--manifest-path",
      path.join(COMPILER_DIR, "Cargo.toml"),
      "--",
    ],
  };
}

function runCompiler(compilerArgs) {
  const { bin, baseArgs } = findCompilerBinary();
  const res = spawnSync(bin, [...baseArgs, ...compilerArgs], {
    stdio: "inherit",
    cwd: process.cwd(),
  });
  if (res.error) {
    console.error(`Failed to launch One Rust compiler (${bin}): ${res.error.message}`);
    return 1;
  }
  return res.status ?? 1;
}

function collectSourceFiles(dir) {
  const files = [];
  if (!fs.existsSync(dir)) return files;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === "node_modules" || entry.name === ".next" || entry.name === "target") {
        continue;
      }
      files.push(...collectSourceFiles(full));
    } else if (entry.isFile() && (entry.name.endsWith(".one") || entry.name.endsWith(".si"))) {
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
      // Ignore transient file errors during saves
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

function startDev(entryFile, outDir, port) {
  const buildStatus = runCompiler(["build", entryFile, "--out", outDir]);
  if (buildStatus !== 0) {
    process.exit(buildStatus);
  }

  const npmCmd = process.platform === "win32" ? "npm.cmd" : "npm";
  const nextArgs = ["run", "dev"];
  if (port) {
    nextArgs.push("--", "-p", port);
  }

  console.log(`\nStarting Next.js dev server in ${outDir}...`);
  const devProc = spawn(npmCmd, nextArgs, {
    cwd: outDir,
    stdio: "inherit",
    shell: process.platform === "win32",
  });

  // Watch the parent folder tree of the entry file (e.g. examples/) for .one edits.
  const watchRoot = path.dirname(path.dirname(entryFile));
  let lastMtimes = snapshotMtimes(watchRoot);
  const watchTimer = setInterval(() => {
    const nextMtimes = snapshotMtimes(watchRoot);
    if (hasChanges(lastMtimes, nextMtimes)) {
      lastMtimes = nextMtimes;
      console.log("\nDetected .one change, rebuilding...");
      runCompiler(["build", entryFile, "--out", outDir]);
    }
  }, 500);

  const shutdown = () => {
    clearInterval(watchTimer);
    if (!devProc.killed) {
      devProc.kill("SIGINT");
    }
  };

  process.on("SIGINT", shutdown);
  process.on("SIGTERM", shutdown);

  devProc.on("exit", (code) => {
    clearInterval(watchTimer);
    process.exit(code ?? 0);
  });
}

function toPascalCase(name) {
  return name
    .split(/[-_]+/)
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

function createModule(kind, rawName, force) {
  if (kind !== "module" || !rawName || rawName.startsWith("-")) {
    console.error("Usage: one create module <name> [--force]");
    process.exit(1);
  }

  if (!/^[a-zA-Z][a-zA-Z0-9_-]*$/.test(rawName)) {
    console.error(
      `Invalid module name '${rawName}'. Use letters, numbers, '-' or '_', starting with a letter.`
    );
    process.exit(1);
  }

  const folderName = rawName.toLowerCase();
  const componentName = toPascalCase(folderName);
  const moduleDir = path.join(DEMO_LANGUAGE_MODULES_DIR, folderName);
  const moduleFile = path.join(moduleDir, `${componentName}.si`);

  if (fs.existsSync(moduleFile) && !force) {
    console.error(`Module already exists: ${moduleFile} (pass --force to overwrite)`);
    process.exit(1);
  }

  fs.mkdirSync(moduleDir, { recursive: true });
  const template = `component ${componentName}(
  text: Text = "Hello from ${componentName}!",
  accent: Color = "#786cff"
) {
  <Box margin="14px 0 0 0" padding="12px 14px" background="#F8FAFC" border="1px solid {accent}" radius="12px">
    <Text color="#0F172A">{text}</Text>
  </Box>
}
`;
  fs.writeFileSync(moduleFile, template, "utf8");
  console.log(`Created One module at ${moduleFile}`);
  console.log(`Use it in a .si or .one page:`);
  console.log(`  import ${componentName} from "../modules/${folderName}/${componentName}"`);
  console.log(`  <${componentName} text="Hello from ${folderName}!" />`);
}

function main() {
  const parsed = parseArgs(process.argv);
  if (parsed.help) {
    printUsage();
    process.exit(0);
  }

  if (parsed.command === "create") {
    createModule(parsed.kind, parsed.name, parsed.force);
    process.exit(0);
  }

  if (!["check", "build", "dev"].includes(parsed.command)) {
    console.error(`Unknown command '${parsed.command}'.`);
    printUsage();
    process.exit(1);
  }

  if (!parsed.file) {
    console.error(`Missing <file.one|file.si> argument for 'one ${parsed.command}'.`);
    printUsage();
    process.exit(1);
  }

  if (parsed.command === "check") {
    process.exit(runCompiler(["check", parsed.file]));
  } else if (parsed.command === "build") {
    process.exit(runCompiler(["build", parsed.file, "--out", parsed.outDir]));
  } else if (parsed.command === "dev") {
    startDev(parsed.file, parsed.outDir, parsed.port);
  }
}

main();
