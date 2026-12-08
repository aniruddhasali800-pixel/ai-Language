# Antigravity prompt pack for One

Use the prompts in order, one stage at a time. Start every task by asking Antigravity to read [`learn.md`](learn.md) and the [PRD](../readable-ui-language-prd.md). Review each stage’s changes before pasting the next prompt. The first seven prompts build the web prototype; the last two are future phases.

## 1. Scaffold the projects

```text
Read ai-language/learn.md and readable-ui-language-prd.md before editing. Inspect the existing workspace and preserve its files.

Create a clear project structure with three parts: a Rust compiler, a Node.js/TypeScript CLI and development orchestrator, and a Next.js/React demo app. The Node CLI must invoke the Rust compiler as a separate process. The compiler owns parsing and code generation. The generated app uses React for UI and the Next.js Node.js runtime for API routes. Do not mix Rust, TypeScript, Python, or React syntax into the user's .one source language.

Set up the smallest useful skeleton and explain the purpose of each folder. Add the intended `one check`, `one build`, and `one dev` command names. Do not implement Python or C++ in this stage. Update learn.md and the README with the structure and current setup commands.
```

## 2. Define the source grammar

```text
Read learn.md and the PRD first. Define the first .one grammar for imports, typed functions, components with named properties, nested angle-bracket tags, `{children}`, pages, and `api GET` JSON routes. Use the Border, Home, and greeting examples from the PRD.

Write down the grammar and AST shape in a concise language reference before implementing it. Keep the syntax small and readable. Specify how text interpolation, quoted property values, closing tags, and source locations work. Update learn.md with any syntax decisions. Do not add Python or C++ syntax.
```

## 3. Implement the Rust compiler front end

```text
Read learn.md, the PRD, and the language reference. Implement the Rust compiler front end for the defined .one grammar. Parse source files into an AST, track file/line/column locations, and report clear errors for malformed tags, missing required values, and invalid nesting.

Keep parsing separate from code generation. Avoid parsing source with regular expressions. Add only the dependencies needed for a maintainable compiler front end, and document the choice. Update learn.md with implemented syntax and compiler commands.
```

## 4. Add semantic checks and imports

```text
Read learn.md and the PRD first. Add semantic checks for component and function names, imports, property names and types, function arguments, and page/API declarations. Resolve local .one imports and report actionable source locations for unresolved names or invalid values.

Keep diagnostics short and understandable to a new programmer. Do not silently guess when a source construct is invalid. Update learn.md and the language reference with supported rules.
```

## 5. Generate React and Node.js output

```text
Read learn.md, the PRD, and the language reference. Implement Rust code generation from the checked AST.

Generate valid TSX for components, pages, children, and styles such as border, color, background, padding, margin, width, height, and radius. Generate Next.js App Router route handlers for `api GET` blocks, using the Node.js runtime and JSON responses. Keep generated files in a clearly named output directory and do not overwrite user-authored .one files.

Document the generated file mapping. Update learn.md with the code-generation behavior.
```

## 6. Connect the Node.js CLI and Next.js app

```text
Read learn.md and the PRD first. Implement the Node.js/TypeScript `one` CLI commands: `one check`, `one build`, and `one dev`. The CLI should call the Rust compiler with explicit arguments, preserve its exit status, and display compiler diagnostics clearly.

`one build` should generate the demo app's TSX pages and route handlers. `one dev` should build the source and then start the Next.js development server. Keep Node.js orchestration separate from Rust parsing and code generation. Document install and run commands in the README and update learn.md.
```

## 7. Build the sample website and production path

```text
Read learn.md and the PRD first. Implement the sample Border component and Home page in .one files. The page must demonstrate configurable border color, size, and radius, nested Heading and Text content, and a request to the sample One API endpoint.

Make the sample app run through `one dev`. Document the production commands for compiling the One source and building the generated Next.js app. Review error messages and generated output for clarity. Update learn.md with the exact working commands and any current limitations. Do not claim a feature works unless it is implemented.
```

## 8. Future phase: AI and LLM integration

```text
Read learn.md and the PRD first. Design the next phase for calling a hosted or local LLM from a One application. Keep model calls in a Node.js server module behind a provider adapter. Keep provider credentials in server-side environment variables. Support streaming when available.

Before implementing, write an architecture proposal that covers the One API syntax, provider boundary, error handling, privacy-safe logging, and latency measurements: request duration, time to first token, total response time, and aggregate p50/p95. Do not train a neural model or add arbitrary numeric latency promises. Update learn.md with the proposal; wait for review before implementing this phase.
```

## 9. Future phase: Python integration

```text
Read learn.md and the PRD first. Propose a small, explicit Python integration for a real AI or data workload. Prefer a documented HTTP/JSON boundary between the Node.js app and a Python service so either side can be updated independently. Keep the One source syntax readable and avoid embedding Python code directly inside it.

Start with an architecture proposal and a tiny example contract. Do not add Python to the compiler or MVP unless the integration is approved. Update learn.md with the proposal and trade-offs.
```
