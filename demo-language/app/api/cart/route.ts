import { NextResponse } from "next/server";
import { clearCart, getCart, mutateCart } from "@/lib/adapters/mongo";

export async function GET() {
  try {
    return NextResponse.json(await getCart());
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Cart adapter error" },
      { status: 500 }
    );
  }
}

export async function POST(request: Request) {
  try {
    const body = (await request.json()) as {
      action?: "add" | "set" | "remove";
      productId?: string;
      quantity?: number;
    };
    if (!body.productId || !body.action) {
      return NextResponse.json(
        { error: "Expected 'action' and 'productId'." },
        { status: 400 }
      );
    }
    const state = await mutateCart(body.action, body.productId, Number(body.quantity ?? 1));
    return NextResponse.json(state);
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Cart update error" },
      { status: 400 }
    );
  }
}

export async function DELETE() {
  try {
    return NextResponse.json(await clearCart());
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Cart clear error" },
      { status: 500 }
    );
  }
}
