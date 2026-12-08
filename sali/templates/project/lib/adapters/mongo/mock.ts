import { SAMPLE_PRODUCTS } from "../mockData";
import type { CartItem, CartState, Product } from "../types";

const mockCartStore = new Map<string, CartItem>();

export function filterProducts(items: Product[], query?: string, category?: string) {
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

export function getMockProducts(query?: string, category?: string) {
  return { ...filterProducts(SAMPLE_PRODUCTS, query, category), source: "mock" as const };
}

export function getMockCartState(): CartState {
  const items = Array.from(mockCartStore.values());
  const subtotal = items.reduce((sum, item) => sum + item.price * item.quantity, 0);
  return { items, subtotal, source: "mock" };
}

export function mutateMockCart(
  action: "add" | "set" | "remove",
  productId: string,
  quantity: number
): CartState {
  if (action === "remove" || (action === "set" && quantity <= 0)) {
    mockCartStore.delete(productId);
    return getMockCartState();
  }
  const existing = mockCartStore.get(productId);
  if (existing) {
    const nextQty = action === "add" ? existing.quantity + Math.max(1, quantity) : quantity;
    mockCartStore.set(productId, { ...existing, quantity: nextQty });
    return getMockCartState();
  }
  const product = SAMPLE_PRODUCTS.find((p) => p.id === productId);
  if (!product) {
    throw new Error(`Unknown product id '${productId}'`);
  }
  mockCartStore.set(productId, {
    productId: product.id,
    name: product.name,
    price: product.price,
    quantity: Math.max(1, quantity),
  });
  return getMockCartState();
}

export function clearMockCart(): CartState {
  mockCartStore.clear();
  return getMockCartState();
}
