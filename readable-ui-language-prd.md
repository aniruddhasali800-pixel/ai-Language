# One: readable language for web apps — starter PRD

**Status:** Draft for the first prototype. “One” is a temporary project name.

## Product goal

Create a readable language for web apps. A developer should be able to read `.one` files and understand the page, reusable components, functions, and styling without reading generated code. One source language will describe both the React interface and simple server endpoints.

## Technology roles

- **One** is the new language people write.
- **Rust** implements the compiler: it parses and checks `.one` files, then generates code.
- **Node.js** runs the One command-line/dev tools and the generated Next.js server. The Node tool invokes the Rust compiler as a separate process, keeping the boundary simple.
- **React** renders the generated interface. **Next.js** supplies pages, routing, and server endpoints.
- **Python** is a later integration for AI and data tasks. It is not required for the first prototype.

React is a UI library, Next.js is a web framework, and Node.js is a JavaScript runtime. The goal is to make one readable source language that connects these tools behind the scenes, not to combine their syntaxes in files the user has to write.

## First-version use case

Define a reusable bordered component in one file, configure its border color and size, and place it around a heading and text on a web page. Also define a small Node.js API endpoint in One and call it from the page.

## Proposed syntax

### `components/Border.one`

```text
component Border(
  color: Color = "#334155",
  size: Length = "1px",
  radius: Length = "8px"
) {
  <Box
    border="{size} solid {color}"
    radius="{radius}"
    padding="16px"
  >
    {children}
  </Box>
}
```

### `pages/Home.one`

```text
import Border from "../components/Border"

function greeting(name: Text) -> Text {
  return "Hello, {name}!"
}

page Home {
  <Border color="#2563EB" size="2px" radius="12px">
    <Heading>{greeting("Sam")}</Heading>
    <Text>A simple bordered card.</Text>
  </Border>
}
```

### Node.js API endpoint

```text
api GET "/api/greeting" {
  return json { message: greeting("World") }
}
```

Angle-bracket tags show nesting. A component is a reusable function with named values and `{children}`. The API block should compile to a Next.js route handler that runs in the Node.js runtime.

## MVP requirements

1. Read `.one` files and report clear file, line, and column errors.
2. Support components in separate files, named imports, typed functions, named properties, and nested child content.
3. Support `Box`, `Heading`, `Text`, and `Button`, plus common style values: border, color, background, padding, margin, width, height, and radius.
4. Compile page and component code to TSX for React/Next.js.
5. Compile a simple `api GET` block to a Next.js route handler using the Node.js runtime.
6. Provide a Node.js command interface with `one check`, `one build`, and `one dev`; it invokes the Rust compiler and starts the Next.js development server where appropriate.
7. Include a sample page with the reusable border and a sample API endpoint.

## AI, LLM, and latency direction

AI support belongs in a later Node.js server module, behind a provider adapter that can call a hosted or local LLM. The first language compiler should not train or embed a neural network. Later Python support can connect through a clearly defined HTTP/JSON service boundary for model or data workloads.

When that AI module is added, stream responses where the provider supports it and measure request latency, time to first token, and total response time. Report aggregate p50/p95 timings without logging API keys or user prompts by default. Do not set numeric latency targets until the selected model, provider, and workload are known.

## Out of scope for the first prototype

- Python execution or Python code generation.
- C++ integration or support for every feature of TypeScript, Python, C++, or Rust.
- Training an LLM or implementing neural-network inference in the language compiler.
- A custom browser runtime or package ecosystem.

Keep the compiler and Node interface modular so Python can be added later without changing the basic `.one` syntax.

## First prototype setup

Install Rust stable and Node.js LTS. Verify:

```sh
rustc --version
cargo --version
node --version
npm --version
```

Create a Rust compiler and a Next.js demo app:

```sh
cargo new one-compiler --bin
npx create-next-app@latest one-demo --typescript --eslint --app --use-npm
```

The Node.js CLI/orchestrator should provide a project command that invokes the Rust compiler to generate TSX and route handlers in the demo. From the demo app, `npm run dev` starts the website.

## Acceptance criteria

- A `.one` component file defines border color, size, radius, and padding.
- A page imports and calls the component with different values, and nested content appears inside it.
- An API endpoint written in One responds through the generated Node.js/Next.js route.
- The compiler explains a missing closing tag or invalid property with a source location.
- The generated Next.js app supports its normal production build command.
- `learn.md` records the current language syntax, architecture, commands, and decisions, and is read at the beginning of future implementation tasks.
