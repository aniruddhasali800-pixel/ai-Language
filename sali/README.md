# `sali` CLI Package

Local npm package for the **Sali** (`.si` and `.one`) web language.

## Workflow

```sh
npm install ./sali/sali-0.1.0.tgz
npx sali create demo-language
cd demo-language
npm run dev
```

## Commands

- `sali create <project-name>` — scaffolds a full Next.js + React + `.si` project and installs dependencies
- `sali add module <name>` — scaffolds a reusable `.si` component inside `modules/<name>/`
- `sali check <file.si|file.one>` — parses and type-checks a source file via the bundled Rust compiler
- `sali build [file.si|file.one]` — compiles `.si` / `.one` into React TSX and Next.js routes
- `sali dev [file.si|file.one]` — builds `.si` pages, watches for changes, and runs Next.js dev server

## Rust Prerequisite

The Windows x64 release compiler binary (`compiler/bin/compiler.exe`) is bundled inside the tarball produced by `npm pack`. To rebuild from source on Windows or another platform, install Rust stable (`https://rustup.rs/`).
