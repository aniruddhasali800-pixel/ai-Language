import { mongoFindProducts, readMongoConfig } from "./client";
import {
  clearMockCart,
  filterProducts,
  getMockCartState,
  getMockProducts,
  mutateMockCart,
} from "./mock";

export async function listProducts(query?: string, category?: string) {
  const cfg = readMongoConfig();
  if (cfg.backend === "mongodb") {
    const docs = await mongoFindProducts();
    return { ...filterProducts(docs, query, category), source: "mongodb" as const };
  }
  return getMockProducts(query, category);
}

export async function getCart() {
  const cfg = readMongoConfig();
  if (cfg.backend === "mongodb" && (!cfg.dataApiUrl || !cfg.dataApiKey)) {
    throw new Error(
      "DATA_BACKEND=mongodb selected for cart, but MongoDB Data API credentials are not configured."
    );
  }
  return getMockCartState();
}

export async function mutateCart(
  action: "add" | "set" | "remove",
  productId: string,
  quantity: number
) {
  const cfg = readMongoConfig();
  if (cfg.backend === "mongodb" && (!cfg.dataApiUrl || !cfg.dataApiKey)) {
    throw new Error(
      "DATA_BACKEND=mongodb selected for cart, but MongoDB Data API credentials are not configured."
    );
  }
  return mutateMockCart(action, productId, quantity);
}

export async function clearCart() {
  return clearMockCart();
}
