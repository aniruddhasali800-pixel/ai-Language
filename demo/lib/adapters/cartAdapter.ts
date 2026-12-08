import { readMongoConfig } from "./mongoAdapter";
import { createProductAdapter } from "./productAdapter";
import type { CartAdapter, CartItem, CartState } from "./types";

// In-memory demo cart store for local Next.js mock mode.
const mockCartStore = new Map<string, CartItem>();

function computeState(source: "mock" | "mongodb"): CartState {
  const items = Array.from(mockCartStore.values());
  const subtotal = items.reduce((sum, item) => sum + item.price * item.quantity, 0);
  return { items, subtotal, source };
}

class MockCartAdapter implements CartAdapter {
  readonly source = "mock" as const;

  async getCart(): Promise<CartState> {
    return computeState(this.source);
  }

  async mutateCart(
    action: "add" | "set" | "remove",
    productId: string,
    quantity: number
  ): Promise<CartState> {
    if (action === "remove" || (action === "set" && quantity <= 0)) {
      mockCartStore.delete(productId);
      return computeState(this.source);
    }

    const existing = mockCartStore.get(productId);
    if (existing) {
      const nextQty = action === "add" ? existing.quantity + Math.max(1, quantity) : quantity;
      mockCartStore.set(productId, { ...existing, quantity: nextQty });
      return computeState(this.source);
    }

    const product = await createProductAdapter().getProductById(productId);
    if (!product) {
      throw new Error(`Unknown product id '${productId}'`);
    }

    mockCartStore.set(productId, {
      productId: product.id,
      name: product.name,
      price: product.price,
      quantity: Math.max(1, quantity),
    });
    return computeState(this.source);
  }

  async clearCart(): Promise<CartState> {
    mockCartStore.clear();
    return computeState(this.source);
  }
}

export function createCartAdapter(): CartAdapter {
  const cfg = readMongoConfig();
  if (cfg.backend === "mongodb" && (!cfg.dataApiUrl || !cfg.dataApiKey)) {
    throw new Error(
      "DATA_BACKEND=mongodb selected for cart, but MongoDB Data API credentials are not configured."
    );
  }
  return new MockCartAdapter();
}
