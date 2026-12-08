import { SAMPLE_POSTS } from "../mockData";

export function getMockBlogPosts() {
  return { items: SAMPLE_POSTS, source: "mock" as const };
}
