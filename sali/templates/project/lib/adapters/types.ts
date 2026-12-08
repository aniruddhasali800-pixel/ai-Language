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
