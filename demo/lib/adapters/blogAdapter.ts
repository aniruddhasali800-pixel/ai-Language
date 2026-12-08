import { SAMPLE_POSTS } from "./mockData";
import type { BlogAdapter, BlogPost } from "./types";

class MockBlogAdapter implements BlogAdapter {
  readonly source = "mock" as const;

  async listPosts() {
    return { items: SAMPLE_POSTS, source: this.source };
  }
}

/**
 * External blog API adapter.
 * Reads BLOG_API_URL and optional BLOG_API_TOKEN from server environment variables.
 * Never logs tokens or authorization headers.
 */
class ExternalBlogAdapter implements BlogAdapter {
  readonly source = "external" as const;

  async listPosts() {
    const apiUrl = process.env.BLOG_API_URL ?? "";
    const apiToken = process.env.BLOG_API_TOKEN ?? "";
    if (!apiUrl) {
      throw new Error(
        "BLOG_BACKEND=external is set, but BLOG_API_URL is missing in environment variables."
      );
    }

    const headers: Record<string, string> = { Accept: "application/json" };
    if (apiToken) {
      headers.Authorization = `Bearer ${apiToken}`;
    }

    const res = await fetch(apiUrl, { headers, cache: "no-store" });
    if (!res.ok) {
      throw new Error(`External blog API failed with HTTP ${res.status}`);
    }

    const raw = (await res.json()) as BlogPost[] | { items?: BlogPost[] };
    const items = Array.isArray(raw) ? raw : (raw.items ?? []);
    return { items, source: this.source };
  }
}

export function createBlogAdapter(): BlogAdapter {
  const backend = (process.env.BLOG_BACKEND ?? "mock").toLowerCase();
  if (backend === "external") {
    return new ExternalBlogAdapter();
  }
  return new MockBlogAdapter();
}
