import { NextResponse } from "next/server";
import { createCartAdapter } from "@/lib/adapters";

export async function GET() {
  try {
    const state = await createCartAdapter().getCart();
    return NextResponse.json(state);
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

    const state = await createCartAdapter().mutateCart(
      body.action,
      body.productId,
      Number(body.quantity ?? 1)
    );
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
    const state = await createCartAdapter().clearCart();
    return NextResponse.json(state);
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Cart clear error" },
      { status: 500 }
    );
  }
}
