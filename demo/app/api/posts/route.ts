import { NextResponse } from "next/server";
import { createBlogAdapter } from "@/lib/adapters";

export async function GET() {
  try {
    const data = await createBlogAdapter().listPosts();
    return NextResponse.json(data);
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Blog adapter error" },
      { status: 500 }
    );
  }
}
