import type { BlogPost, Product } from "./types";

export const SAMPLE_PRODUCTS: Product[] = [
  {
    id: "sku-headphones",
    name: "Studio Wireless Headphones",
    category: "Audio",
    price: 129.0,
    summary: "Closed-back wireless headphones for focused coding sessions.",
    description:
      "Lightweight memory-foam earcups, 35-hour battery life, USB-C fast charging, and low-latency monitoring mode.",
    stock: 14,
    badge: "Popular",
  },
  {
    id: "sku-keyboard",
    name: "Compact Mechanical Keyboard",
    category: "Workspace",
    price: 94.5,
    summary: "75% tactile mechanical keyboard with aluminum top frame.",
    description:
      "Hot-swappable tactile switches, PBT keycaps, dual-mode wired/wireless pairing, and clean desk footprint.",
    stock: 9,
    badge: "Staff Pick",
  },
  {
    id: "sku-stand",
    name: "Anodized Laptop Stand",
    category: "Workspace",
    price: 42.0,
    summary: "Ergonomic aluminum riser that keeps airflow open.",
    description:
      "CNC-finished aluminum stand with silicone grip pads, raising your laptop screen by 15 cm for better posture.",
    stock: 22,
  },
  {
    id: "sku-hub",
    name: "USB-C Multiport Dock",
    category: "Accessories",
    price: 58.0,
    summary: "4K HDMI, Gigabit Ethernet, SD reader, and 100W pass-through.",
    description:
      "Single-cable desk hub built for laptops, offering fast data transfer and external display output without clutter.",
    stock: 18,
  },
  {
    id: "sku-notebook",
    name: "Grid Architecture Notebook",
    category: "Books",
    price: 18.0,
    summary: "Lay-flat 5mm dot-grid notebook for UI and system sketches.",
    description:
      "192 fountain-pen friendly pages with numbered index and sturdy stitched binding.",
    stock: 35,
  },
  {
    id: "sku-speaker",
    name: "Desktop Nearfield Speaker",
    category: "Audio",
    price: 79.0,
    summary: "Compact stereo monitor tuned for clear voice and music.",
    description:
      "Minimal matte enclosure with front volume dial and balanced stereo clarity at low desk volumes.",
    stock: 7,
  },
];

export const SAMPLE_POSTS: BlogPost[] = [
  {
    id: "post-1",
    title: "Designing Readable .si Pages Without Boilerplate",
    summary:
      "How Sani separates readable component tags from generated React TSX and Next.js App Router handlers.",
    author: "Sani Team",
    publishedAt: "2026-12-01",
    tag: "language",
  },
  {
    id: "post-2",
    title: "Connecting Storefront Routes to Adapter Boundaries",
    summary:
      "Use mock data out of the box, then swap in MongoDB or an external blog API through environment configuration.",
    author: "Sani Team",
    publishedAt: "2026-12-05",
    tag: "architecture",
  },
  {
    id: "post-3",
    title: "Rust Compiler Diagnostics with Source Spans",
    summary:
      "Why Sani uses pest and miette in Rust to pinpoint mismatched tags and unknown properties before Next.js runs.",
    author: "Sani Team",
    publishedAt: "2026-12-08",
    tag: "compiler",
  },
];
