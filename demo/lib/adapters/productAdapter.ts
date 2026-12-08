import { SAMPLE_PRODUCTS } from "./mockData";
import { mongoDataApiFindProducts, readMongoConfig } from "./mongoAdapter";
import type { Product, ProductAdapter } from "./types";

function filterProducts(items: Product[], query?: string, category?: string) {
  const q = (query ?? "").trim().toLowerCase();
  const cat = (category ?? "").trim();

  const categories = Array.from(new Set(items.map((p) => p.category))).sort();
  const filtered = items.filter((item) => {
    const matchesCategory = !cat || cat === "All" || item.category === cat;
    const matchesQuery =
      !q ||
      item.name.toLowerCase().includes(q) ||
      item.summary.toLowerCase().includes(q) ||
      item.category.toLowerCase().includes(q);
    return matchesCategory && matchesQuery;
  });

  return { items: filtered, categories };
}

class MockProductAdapter implements ProductAdapter {
  readonly source = "mock" as const;

  async listProducts(query?: string, category?: string) {
    return {
      ...filterProducts(SAMPLE_PRODUCTS, query, category),
      source: this.source,
    };
  }

  async getProductById(id: string) {
    return SAMPLE_PRODUCTS.find((p) => p.id === id) ?? null;
  }
}

class MongoProductAdapter implements ProductAdapter {
  readonly source = "mongodb" as const;

  async listProducts(query?: string, category?: string) {
    const docs = await mongoDataApiFindProducts();
    return {
      ...filterProducts(docs, query, category),
      source: this.source,
    };
  }

  async getProductById(id: string) {
    const docs = await mongoDataApiFindProducts();
    return docs.find((p) => p.id === id) ?? null;
  }
}

export function createProductAdapter(): ProductAdapter {
  const cfg = readMongoConfig();
  if (cfg.backend === "mongodb") {
    return new MongoProductAdapter();
  }
  return new MockProductAdapter();
}
