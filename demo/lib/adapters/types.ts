export interface Product {
  id: string;
  name: string;
  category: string;
  price: number;
  summary: string;
  description: string;
  stock: number;
  badge?: string;
}

export interface CartItem {
  productId: string;
  name: string;
  price: number;
  quantity: number;
}

export interface CartState {
  items: CartItem[];
  subtotal: number;
  source: "mock" | "mongodb";
}

export interface BlogPost {
  id: string;
  title: string;
  summary: string;
  author: string;
  publishedAt: string;
  tag: string;
}

export interface CheckoutOrder {
  demoOrderId: string;
  customerName: string;
  itemCount: number;
  total: number;
  note: string;
}

export interface ProductAdapter {
  readonly source: "mock" | "mongodb";
  listProducts(query?: string, category?: string): Promise<{
    items: Product[];
    categories: string[];
    source: "mock" | "mongodb";
  }>;
  getProductById(id: string): Promise<Product | null>;
}

export interface CartAdapter {
  readonly source: "mock" | "mongodb";
  getCart(): Promise<CartState>;
  mutateCart(
    action: "add" | "set" | "remove",
    productId: string,
    quantity: number
  ): Promise<CartState>;
  clearCart(): Promise<CartState>;
}

export interface BlogAdapter {
  readonly source: "mock" | "external";
  listPosts(): Promise<{ items: BlogPost[]; source: "mock" | "external" }>;
}
