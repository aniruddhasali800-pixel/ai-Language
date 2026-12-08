# Sali Language Kit (`.si` and `.one`)

This portable language kit contains the **Sali** Rust compiler source, Node.js CLI (`sali` and `one`), grammar and language specification, setup/build scripts, and small `.si` and `.one` examples — with no website templates, generated app output, `node_modules`, binaries, or secrets.

> **npm registry note:** The unscoped package name `sali` is already taken on the public npm registry (`sali@0.0.1-security.2`). Nothing is published to npm; publishing (for example under a scoped name later) is deferred. Use the local CLI directly via `node sali/bin/sali.js` or `npm --prefix sali link`.

## Kit Contents

- `compiler/` — Rust compiler source (`src/one.pest`, `ast.rs`, `parser.rs`, `semantic.rs`, `codegen.rs`, `error.rs`, `main.rs`), `Cargo.toml`, and `Cargo.lock`.
- `sali/` — Node.js `sali` CLI (`sali/bin/sali.js`, `sali/package.json`) supporting `create`, `add module`, `check`, `build`, and `dev`.
- `cli/` — Preserved `one` CLI (`cli/bin/one.js`, `cli/package.json`).
- `docs/language-spec.md`, `PRD.md`, `readable-ui-language-prd.md`, `learn.md` — Language grammar, AST, and project docs.
- `examples/` — Minimal `.si` and `.one` language examples (`examples/hello.si`, `examples/components/Border.one`, `examples/pages/Home.one`).
- `scripts/` — Relative-path setup/build scripts (`setup.ps1` for Windows, `setup.sh` for Linux/macOS, and `build-language-kit.mjs` to recreate this ZIP from a clean checkout).
- `run.md` — Platform-by-platform build and usage instructions.

## Quick Start

### 1. Build the Rust Compiler & Test

**Windows (PowerShell):**
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
```

**macOS / Linux:**
```sh
sh ./scripts/setup.sh
```

### 2. Run the Sali CLI

Run directly with Node.js (no global install needed):

```sh
node sali/bin/sali.js --help
```

Or link `sali` locally for your user:

```sh
npm --prefix sali link
```

### 3. Check Included Language Examples

```sh
node sali/bin/sali.js check examples/hello.si
node sali/bin/sali.js check examples/pages/Home.one
```

### 4. Create a Module & Compile Your Own `.si` File

Create a reusable `.si` component module:

```sh
node sali/bin/sali.js add module greeting
```

Write a file `my-page.si`:

```text
<Page title="My First Sali Page">
  <Border color="#2563EB" size="2px" radius="16px" padding="24px">
    <Heading>Hello from .si</Heading>
    <Text>Compiled by the Sali Rust compiler.</Text>
    <Button>Continue</Button>
  </Border>
</Page>
```

Check and compile it to React TSX in `./out`:

```sh
node sali/bin/sali.js check my-page.si
node sali/bin/sali.js build my-page.si --out ./out
```

The compiler writes `./out/components/one/*.tsx` and `./out/app/page.tsx` (and `./out/app/api/**/route.ts` for `.one` `api` blocks).
