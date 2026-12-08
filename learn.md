# One / Sani Language Project Memory

Read [`run.md`](run.md), this file (`learn.md`), and [`PRD.md`](PRD.md) before starting each implementation task.

## Purpose

Sali (`.si`, earlier prototype name One `.one`) is a readable language compiled by Rust into React TSX and Next.js App Router pages/APIs. Users write only `.si` or `.one` syntax in source files.

## Current Project Layout & Implemented Files

- **`compiler/`** (Rust crate, Edition 2024):
  - Crates in `compiler/Cargo.toml`: `clap` (`derive`), `miette` (`fancy`), `pest`, `pest_derive`, `thiserror`.
  - Supports `.one` (`import`, `function`, `component`, `page`, `load`, `api`) and `.si` (`<Page title="..." route="...">`, `<Border>`, `<Box>`, `<Heading>`, `<Text>`, `<Button>`, `<Nav>`, `<Link>`, `<Shop>`, `<BlogFeed>`), plus extensionless `.one`/`.si` imports.
- **`sali/`** (npm package named `sali`, `bin: { sali: "./bin/sali.js" }`):
  - `sali/package.json` & `sali/scripts/prepare-package.mjs`: bundles `compiler.exe`, Rust compiler source, and `sali/templates/project/`.
  - `sali/bin/sali.js`: implements `sali create <project-name>` (creates full Next.js + `.si` project, compiles `.si` pages, runs `npm install`), `sali add module <name>`, `sali check <file>`, `sali build [file]`, and `sali dev [file]`.
  - `sali/sali-0.1.0.tgz`: local tarball installed in the project root and globally for local CLI testing. Note: `npm view sali` shows `sali@0.0.1-security.2` on the public registry; nothing has been published.
- **`demo-language/`** (Standalone Next.js + `.si` e-commerce project generated via `npx sali create demo-language`):
  - `pages/homepage.si`, `pages/products.si`, `pages/cart.si`, `pages/blog.si`
  - `modules/`: `greeting/Greeting.si`, `badge/Badge.si`, `banner/PromoBanner.si`, `home/Home.si`
  - `lib/adapters/mongo/` & `lib/adapters/blog/` (mock data active by default; read `DATA_BACKEND`, `MONGODB_*`, `BLOG_BACKEND`, `BLOG_API_*` from server env vars; `.env.example` included with no secrets).
  - `app/api/`: `products`, `cart`, `checkout` (mock demo receipt only), `posts`.
  - `README.md`, `LANGUAGE.md`, `run.md`, `API.md`, `scripts/` (`setup-windows.ps1`, `run-demo.ps1`, `run-demo.cmd`).
- **`cli/`, `demo/`, `examples/`**: Preserved `.one` toolchain and samples (`examples/pages/Home.one`, `examples/components/Border.one`, `examples/hello.si`).

## Verified Working Commands

- `npm pack` in `sali/` -> `sali/sali-0.1.0.tgz`
- `npm install ./sali/sali-0.1.0.tgz` & `npx sali create demo-language`
- `sali add module home` inside `demo-language/`
- `npm run check`, `npm run lint`, `npm run build`, and `npm run dev` inside `demo-language/`
- `node cli/bin/one.js check examples/pages/Home.one`

## Future / Unconnected Work

1. **MongoDB & External Blog API adapters:** Implemented as environment-driven adapter folders (`lib/adapters/mongo/`, `lib/adapters/blog/`), **not connected or live-tested** until real credentials/endpoints are configured. Mock adapters run by default.
2. **Real payment processing:** Not implemented (`POST /api/checkout` returns a mock demo receipt only).
3. **Public npm publishing, Python service, and AI/LLM adapters:** Deferred future phases.
