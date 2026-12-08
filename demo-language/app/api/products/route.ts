import { NextResponse } from "next/server";
import { listProducts } from "@/lib/adapters/mongo";

export async function GET(request: Request) {
  try {
    const { searchParams } = new URL(request.url);
    const q = searchParams.get("q") ?? undefined;
    const category = searchParams.get("category") ?? undefined;
    const data = await listProducts(q, category);
    return NextResponse.json(data);
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Product adapter error" },
      { status: 500 }
    );
  }
}
