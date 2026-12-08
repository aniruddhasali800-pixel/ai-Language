# Run Guide — `sali` & Demo Project

## 1. Prerequisites on Windows

- **Node.js LTS** (`node --version`, `npm --version`) — `winget install OpenJS.NodeJS.LTS`
- **Rust stable** (only required if rebuilding the bundled compiler from source) — `winget install Rustlang.Rustup` + Visual Studio Build Tools (`vcvars64.bat`). The Windows x64 `sali` tarball includes a prebuilt `compiler.exe`.

## 2. Installing `sali` Locally (Before Publishing to npm)

From `D:\ai Language\sali`:

```powershell
npm pack
```

Install the generated `sali-0.1.0.tgz` tarball in your workspace or globally:

```powershell
npm install "D:\ai Language\sali\sani-0.1.0.tgz"
# or globally:
npm install -g "D:\ai Language\sali\sani-0.1.0.tgz"
```

> **Note:** On public npm, `sani` and `sali` (`sali@0.0.1-security.2`) are already occupied. Nothing has been published; use the local `sali-0.1.0.tgz` tarball.

## 3. Creating & Running the Demo

```powershell
npx sali create demo-language
cd demo-language
npm run dev
```

## 4. Module, Check, Build, & Production Commands

Inside `demo-language/`:

```powershell
npx sali add module home
npx sali check pages/homepage.si
npx sali build
npm run lint
npm run build
npm run start
```
