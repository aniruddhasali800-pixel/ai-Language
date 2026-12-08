import { NextResponse } from "next/server";
import { listBlogPosts } from "@/lib/adapters/blog";

export async function GET() {
  try {
    return NextResponse.json(await listBlogPosts());
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Blog adapter error" },
      { status: 500 }
    );
  }
}
