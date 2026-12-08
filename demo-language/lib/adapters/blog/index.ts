import { fetchExternalBlogPosts } from "./client";
import { getMockBlogPosts } from "./mock";

export async function listBlogPosts() {
  const backend = (process.env.BLOG_BACKEND ?? "mock").toLowerCase();
  if (backend === "external") {
    return fetchExternalBlogPosts();
  }
  return getMockBlogPosts();
}
