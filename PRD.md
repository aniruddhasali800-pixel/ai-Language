# One: Readable Web Language — PRD

**Status:** Prototype v0.1 implemented for web UI + Next.js API routes. “One” is a temporary project name.  
See also the starter draft preserved at [`readable-ui-language-prd.md`](readable-ui-language-prd.md).

## 1. Product Goal

One is a readable programming language for building web applications. Authors write `.one` source files using reusable components, named properties, nested angle-bracket tags, typed helper functions, and declarative API endpoints without mixing Rust, JavaScript, TypeScript, React, or Python syntax into `.one` files.

## 2. Technology Roles

- **One (`.one`)**: The source language authors write.
- **Rust (`compiler/`)**: Parses `.one` files (`pest`, `pest_derive`), performs semantic/import checks, reports readable source-span diagnostics (`thiserror`, `miette`), and emits TypeScript/TSX and Next.js route handlers (`clap` CLI).
- **Node.js (`cli/`)**: Runs the `one` CLI (`one check`, `one build`, `one dev`), invokes the Rust compiler binary as a separate process, watches `.one` changes during development, and launches the Next.js server.
- **React & Next.js (`demo/`)**: Renders generated UI components/pages (`demo/components/one/*.tsx`, `demo/app/page.tsx`) and executes generated API route handlers (`demo/app/api/**/route.ts`) on the Node.js runtime.
- **Python (Future Phase — Design Draft Only)**: Optional external service for AI or data workloads over an HTTP/JSON boundary. Not installed or implemented in v0.1.

## 3. Implemented MVP Scope

1. Separate `.one` component files (`examples/components/Border.one`) and page/API files (`examples/pages/Home.one`).
2. Local relative `.one` imports (`import Border from "../components/Border"`), circular import detection, and missing component checks.
3. Typed helper functions (`function greeting(name: Text) -> Text`) and string interpolation (`"Hello, {name}!"`).
4. Built-in tags (`Box`, `Heading`, `Text`, `Button`), `{children}`, component props with defaults, and common styles (`border`, `color`, `background`, `padding`, `margin`, `width`, `height`, `radius`).
5. Client data fetching via `load <name> from "<route>"` and `<Button onClick={reload <name>}>`.
6. Next.js App Router API handlers via `api GET "/api/greeting" { return json { ... } }`.
7. CLI commands `one check <file.one>`, `one build <file.one>`, and `one dev <file.one>`.

## 4. Future Phases (Design Drafts — Not Yet Implemented)

### AI / LLM Integration (Design Draft)
- No neural network is trained or embedded in the Rust compiler.
- Future AI calls belong in a **Node.js server-side provider adapter** capable of calling hosted or local models (supporting streaming responses where available).
- API keys remain strictly in server-side environment variables; prompts and secrets are **not logged by default**.
- Planned observability metrics: compile time, API response time, time to first token (TTFT), total response time, and aggregate p50/p95 distributions. Numeric latency targets will only be chosen after selecting a concrete model, provider, and workload.

### Optional Python Service (Design Draft)
- Future Python integration for specialized AI or data processing will run as an independent service behind an explicit **HTTP/JSON contract**, keeping `.one` syntax clean and decoupled from Python syntax.
