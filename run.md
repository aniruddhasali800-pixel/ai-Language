# Run Guide — Sali & One (`D:\ai Language`)

Read this file and [`learn.md`](learn.md) at the start of future tasks.

## 1. Prerequisites on Windows

Verify installed tools:

```powershell
rustc --version
cargo --version
node --version
npm --version
```

Install missing tools:
- **Node.js LTS:** `winget install OpenJS.NodeJS.LTS` (or https://nodejs.org/)
- **Rust stable:** `winget install Rustlang.Rustup` (or https://rustup.rs/)
- On Windows MSVC targets, building `compiler/` from source requires Visual Studio Build Tools (`link.exe`):
  ```cmd
  "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
  ```

## 2. Build the Rust Compiler & Pack the `sali` Tarball

```cmd
"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" && cd /d "D:\ai Language\compiler" && cargo test && cargo build --release
```

Pack `sali/` into a local `.tgz` tarball (bundles `compiler/bin/compiler.exe`, `compiler/Cargo.toml`, `compiler/src/`, and `templates/`):

```powershell
cd "D:\ai Language\sali"
npm pack
```

> **Public npm check:** `npm view sali name version` returns `sali@0.0.1-security.2` on the public npm registry. Do not publish; install from the local `sali-0.1.0.tgz` tarball.

## 3. Install `sali`, Create `demo-language`, and Run

From `D:\ai Language`:

```powershell
npm install .\sali\sali-0.1.0.tgz
npx sali create demo-language
cd demo-language
npm run dev
```

Or install `sali` globally:

```powershell
npm install -g .\sali\sali-0.1.0.tgz
```

## 4. `sali` Commands & Demo Scripts

Inside `demo-language/`:

```powershell
sali add module home
sali check pages/homepage.si
sali build
npm run lint
npm run build
npm run start
```

## 5. Preserved `.one` Workflow

From `D:\ai Language`:

```powershell
node cli/bin/one.js check examples/pages/Home.one
node cli/bin/one.js build examples/pages/Home.one
npm --prefix demo run dev
```
