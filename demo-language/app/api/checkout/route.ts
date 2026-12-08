import { NextResponse } from "next/server";
import { clearCart, getCart } from "@/lib/adapters/mongo";

export async function POST(request: Request) {
  try {
    const body = (await request.json()) as {
      customerName?: string;
      customerEmail?: string;
    };
    const customerName = (body.customerName ?? "").trim();
    const customerEmail = (body.customerEmail ?? "").trim();

    if (!customerName || !customerEmail) {
      return NextResponse.json(
        { error: "Please enter a demo name and email." },
        { status: 400 }
      );
    }

    const cart = await getCart();
    if (cart.items.length === 0) {
      return NextResponse.json({ error: "Your cart is empty." }, { status: 400 });
    }

    const itemCount = cart.items.reduce((sum, i) => sum + i.quantity, 0);
    const total = cart.subtotal;
    await clearCart();

    return NextResponse.json({
      demoOrderId: `DEMO-${Date.now().toString().slice(-6)}`,
      customerName,
      itemCount,
      total,
      note: "Sample checkout only — no real payment was processed.",
    });
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Mock checkout error" },
      { status: 500 }
    );
  }
}
