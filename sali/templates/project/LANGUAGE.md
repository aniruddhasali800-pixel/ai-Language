# Sali Language Guide (`.si` and `.one`)

Authors write clean `.si` pages and reusable component modules without mixing Rust, JavaScript, TypeScript, React, or Python syntax into source files.

## 1. Writing a Page (`pages/homepage.si`)

```text
import Greeting from "../modules/greeting/Greeting"

<Page title="Sali Store — Built with .si">
  <Border color="#786cff" size="2px" radius="22px" padding="28px">
    <Heading>Hello from Sali</Heading>
    <Text>This page is written in .si.</Text>
    <Greeting text="Welcome!" accent="#786cff" />
    <Button>Run my first .si page</Button>
  </Border>
</Page>
```

Use `<Page route="/products" title="...">` to target custom routes (`/products`, `/cart`, `/blog`).

## 2. Creating Reusable Modules

Run:

```sh
npx sali add module home
```

This scaffolds `modules/home/Home.si`:

```text
component Home(
  title: Text = "Home",
  subtitle: Text = "Reusable home module written in .si",
  accent: Color = "#786cff"
) {
  <Box margin="14px 0 0 0" padding="14px" background="#F8FAFC" border="1px solid {accent}" radius="12px">
    <Heading color="#0F172A">{title}</Heading>
    <Text color="#334155">{subtitle}</Text>
  </Box>
}
```

## 3. Built-in Tags & Styles

- **Tags:** `Page`, `Border`, `Box`, `Heading`, `Text`, `Button`, `Nav`, `Link`, `Shop`, `BlogFeed`.
- **Style properties:** `border`, `color`, `background`, `padding`, `margin`, `width`, `height`, `radius` (`borderRadius`).
- **Storefront tags:**
  - `<Shop productsApi="/api/products" cartApi="/api/cart" checkoutApi="/api/checkout" accent="#786cff" mode="full" />`
  - `<BlogFeed api="/api/posts" accent="#786cff" />`

Existing `.one` files (`component`, `function`, `page`, `load`, `api`) continue to work with the same compiler.
