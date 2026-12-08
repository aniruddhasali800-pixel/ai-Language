# Run Instructions — Portable Sali Language Kit

## Prerequisites

- **Rust stable** (`rustc` and `cargo`): install from https://rustup.rs/ (Windows: `winget install Rustlang.Rustup`).
  - On Windows (`x86_64-pc-windows-msvc`), also install Visual Studio Build Tools with the **Desktop development with C++** workload so `link.exe` is available.
- **Node.js LTS** (`node` and `npm`): install from https://nodejs.org/ (Windows: `winget install OpenJS.NodeJS.LTS`).

## 1. Build the Rust Compiler

### Windows (PowerShell)
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
```

Or manually from Command Prompt (replacing `<VS_INSTALL>` with your Visual Studio Build Tools path):
```cmd
"<VS_INSTALL>\VC\Auxiliary\Build\vcvars64.bat" && cd /d compiler && cargo test && cargo build --release
```

### Linux / macOS
```sh
sh ./scripts/setup.sh
```

Or manually:
```sh
cd compiler
cargo test
cargo build --release
```

## 2. Check the Example `.si` and `.one` Files

From the extracted kit root:

```sh
node sali/bin/sali.js check examples/hello.si
node sali/bin/sali.js check examples/pages/Home.one
```

## 3. Compile Your Own `.si` File

1. Create a `.si` workspace or module (optional):
   ```sh
   node sali/bin/sali.js create my-project
   cd my-project
   node ../sali/bin/sali.js add module card
   ```
2. Check your `.si` file:
   ```sh
   node sali/bin/sali.js check path/to/your-file.si
   ```
3. Compile it to React TSX / Next.js output directory:
   ```sh
   node sali/bin/sali.js build path/to/your-file.si --out ./out
   ```

## 4. Recreating the Language Kit ZIP

From a clean checkout of the full repository:

```sh
node scripts/build-language-kit.mjs
```

This writes `dist/sali-language-kit.zip` using only relative paths and excludes `demo/`, `demo-language/`, `node_modules/`, `.next/`, `target/`, prebuilt binaries, and `.env*` secrets.
