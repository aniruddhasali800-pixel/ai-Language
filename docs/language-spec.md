# One Language Specification (Prototype v0.1)

One is a readable source language for building web applications. Users author `.one` files without mixing Rust, JavaScript, TypeScript, React, or Python syntax into their source files.

## 1. File Structure and Top-Level Declarations

A `.one` file may contain zero or more top-level declarations in any order, though imports conventionally appear at the top:

1. **Imports**
   ```text
   import Border from "../components/Border"
   ```
   - Paths resolve relative to the current `.one` file. If no `.one` extension is written, `.one` is appended automatically.
   - Imported components become available by name in the importing file.

2. **Typed Functions**
   ```text
   function greeting(name: Text) -> Text {
     return "Hello, {name}!"
   }
   ```
   - Supported built-in types: `Text`, `Color`, `Length`, `Number`, `Bool`, `Json`.
   - Return type is specified with `-> Type`.

3. **Reusable Components**
   ```text
   component Border(
     color: Color = "#334155",
     size: Length = "1px",
     radius: Length = "8px"
   ) {
     <Box border="{size} solid {color}" radius="{radius}" padding="16px">
       {children}
     </Box>
   }
   ```
   - Parameters may define default values with `= <expr>`.
   - `{children}` renders nested child content passed by the caller.

4. **Pages**
   ```text
   page Home {
     load apiGreeting from "/api/greeting"

     <Border color="#2563EB" size="2px" radius="12px">
       <Heading>{greeting("Sam")}</Heading>
       <Text>A simple bordered card.</Text>
     </Border>
   }
   ```
   - `page Home` maps to the root route (`/`, `demo/app/page.tsx`). Any other page name (e.g. `page About`) maps to `/<lowercase-name>/page.tsx`.
   - `load <name> from "<route>"` declares a reactive API data binding fetched from the server route on the client.

5. **API Endpoints**
   ```text
   api GET "/api/greeting" {
     return json { message: greeting("World") }
   }
   ```
   - Supported HTTP methods: `GET`, `POST`, `PUT`, `DELETE`, `PATCH`.
   - Compiles to a Next.js App Router route handler (`route.ts`) using `export const runtime = "nodejs"`.

## 2. Built-In UI Tags and Styles

Built-in tags:
- `Box` (renders a `<div>` container)
- `Heading` (renders an `<h1>` heading)
- `Text` (renders a `<p>` text block)
- `Button` (renders an interactive `<button>`)

Supported style properties on built-in tags:
- `border` -> CSS `border`
- `color` -> CSS `color`
- `background` -> CSS `background`
- `padding` -> CSS `padding`
- `margin` -> CSS `margin`
- `width` -> CSS `width`
- `height` -> CSS `height`
- `radius` -> CSS `borderRadius`

Supported event property on `Button`:
- `onClick={reload <loadBinding>}` triggers re-fetching the bound `load` resource.

## 3. String Interpolation and Expressions

- Strings enclosed in `"..."` support `{expr}` interpolation (e.g., `"Hello, {name}!"`, `"{size} solid {color}"`).
- Expressions support:
  - String literals with optional interpolation
  - Numbers and booleans (`true`, `false`)
  - Identifiers and dotted member access (`apiGreeting.message`)
  - Function calls (`greeting("Sam")`)
  - Reload actions (`reload apiGreeting`)
  - Binary operations (`+`, `-`, `==`, `!=`)

## 4. AST Shape

Every AST node carries a `Span { start: usize, end: usize }` byte range for source-accurate diagnostics via `miette`:

- `Program { imports, functions, components, pages, apis }`
- `ImportDecl { name, path, span }`
- `FunctionDecl { name, params, return_type, body, span }`
- `ComponentDecl { name, params, loads, body, span }`
- `PageDecl { name, loads, body, span }`
- `ApiDecl { method, path, body, span }`
- `UiNode`: `Element { tag, props, children, open_span, close_span }` | `Expr(Expr)` | `Text(String, Span)`
- `Stmt`: `Let { name, ty, value, span }` | `Return { value, span }` | `ReturnJson { fields, span }`
- `Expr`: `String(Vec<StringPart>, Span)` | `Number(String, Span)` | `Bool(bool, Span)` | `Ident(String, Span)` | `Member(Box<Expr>, String, Span)` | `Call(String, Vec<Expr>, Span)` | `Reload(String, Span)` | `Binary(Box<Expr>, BinOp, Box<Expr>, Span)`

## 5. Semantic Rules

- All tag closing names must match their opening tag (`<Box>...</Box>`).
- Imported `.one` files must exist and cannot form circular imports.
- Component props passed at call sites are checked against the component's declared parameters.
- Built-in tag properties are checked against the supported style/event property set.
- Function calls verify that the function exists and the argument count and basic types match.
- `reload <name>` and `<name>.field` expressions verify that `<name>` was declared by `load <name> from "..."` in the enclosing page/component.
