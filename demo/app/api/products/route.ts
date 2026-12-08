import { NextResponse } from "next/server";
import { createProductAdapter } from "@/lib/adapters";

export async function GET(request: Request) {
  try {
    const { searchParams } = new URL(request.url);
    const q = searchParams.get("q") ?? undefined;
    const category = searchParams.get("category") ?? undefined;

    const adapter = createProductAdapter();
    const data = await adapter.listProducts(q, category);
    return NextResponse.json(data);
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Product adapter error" },
      { status: 500 }
    );
  }
}
