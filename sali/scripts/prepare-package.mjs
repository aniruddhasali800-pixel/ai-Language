import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const SALI_ROOT = path.resolve(__dirname, "..");
const REPO_ROOT = path.resolve(SALI_ROOT, "..");
const SRC_COMPILER = path.join(REPO_ROOT, "compiler");
const DEST_COMPILER = path.join(SALI_ROOT, "compiler");

function copyRecursive(src, dest) {
  fs.mkdirSync(dest, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const srcPath = path.join(src, entry.name);
    const destPath = path.join(dest, entry.name);
    if (entry.isDirectory()) {
      copyRecursive(srcPath, destPath);
    } else if (entry.isFile()) {
      fs.copyFileSync(srcPath, destPath);
    }
  }
}

if (!fs.existsSync(path.join(SRC_COMPILER, "Cargo.toml"))) {
  console.error(`Expected Rust compiler at ${SRC_COMPILER}`);
  process.exit(1);
}

fs.rmSync(DEST_COMPILER, { recursive: true, force: true });
fs.mkdirSync(DEST_COMPILER, { recursive: true });
fs.copyFileSync(path.join(SRC_COMPILER, "Cargo.toml"), path.join(DEST_COMPILER, "Cargo.toml"));
copyRecursive(path.join(SRC_COMPILER, "src"), path.join(DEST_COMPILER, "src"));

const exeName = process.platform === "win32" ? "compiler.exe" : "compiler";
const releaseBin = path.join(SRC_COMPILER, "target", "release", exeName);
const debugBin = path.join(SRC_COMPILER, "target", "debug", exeName);
const binDestDir = path.join(DEST_COMPILER, "bin");
fs.mkdirSync(binDestDir, { recursive: true });

if (fs.existsSync(releaseBin)) {
  fs.copyFileSync(releaseBin, path.join(binDestDir, exeName));
  console.log(`Bundled release compiler binary: ${path.join(binDestDir, exeName)}`);
} else if (fs.existsSync(debugBin)) {
  fs.copyFileSync(debugBin, path.join(binDestDir, exeName));
  console.log(`Bundled debug compiler binary: ${path.join(binDestDir, exeName)}`);
} else {
  console.log("No prebuilt compiler binary found; bundled Rust source for cargo build.");
}
