# Sali Project (`.si` E-Commerce Demo)

This project is written in **Sani** (`.si`) and compiled by the `sali` Rust compiler into a **Next.js + React** web application.

## Structure

- `pages/homepage.si` — Storefront homepage (`/`) with navigation, configurable `<Border>`, reusable modules, product catalog, search, category filters, product details, cart, and mock checkout.
- `pages/products.si`, `pages/cart.si`, `pages/blog.si` — Dedicated `/products`, `/cart`, and `/blog` pages.
- `modules/` — Reusable `.si` components (`greeting/Greeting.si`, `badge/Badge.si`, `banner/PromoBanner.si`).
- `lib/adapters/mongo/` & `lib/adapters/blog/` — Server-side API adapters (mock data by default; optional MongoDB/external blog config via environment variables).
- `app/api/` — Next.js App Router API endpoints (`/api/products`, `/api/cart`, `/api/checkout`, `/api/posts`).
- `public/one-logo.png` & `assets/one-logo.png` — Language logo.
- `LANGUAGE.md`, `run.md`, `API.md` — Syntax guide, commands, and adapter reference.

## Quick Start

```sh
npm run dev
```

Create a new reusable `.si` module:

```sh
npx sali add module home
```

See `run.md` for full installation, tarball, build, and production commands.
