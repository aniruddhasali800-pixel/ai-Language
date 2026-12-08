# API & Adapter Guide

API routes live in `app/api/` and delegate to server-side adapter folders in `lib/adapters/`:

- `lib/adapters/mongo/` — Product catalog & cart adapter (`mock.ts` active by default when `DATA_BACKEND=mock`; reads `MONGODB_URI`, `MONGODB_DB`, `MONGODB_DATA_API_URL`, `MONGODB_DATA_API_KEY` when `DATA_BACKEND=mongodb`).
- `lib/adapters/blog/` — Blog posts adapter (`mock.ts` active by default when `BLOG_BACKEND=mock`; reads `BLOG_API_URL` and `BLOG_API_TOKEN` when `BLOG_BACKEND=external`).

## Environment Variables

Copy `.env.example` to `.env.local` (never commit `.env.local` or secrets).

> **Connection status:** By default, mock data is used. MongoDB and external blog connections are **not active or live-tested** until you supply valid credentials and endpoints. `POST /api/checkout` returns a mock order receipt only and does not process real payments.
