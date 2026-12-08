import type { Product } from "./types";

export interface MongoConfig {
  backend: string;
  uri: string;
  dbName: string;
  dataApiUrl: string;
  dataApiKey: string;
}

export function readMongoConfig(): MongoConfig {
  return {
    backend: (process.env.DATA_BACKEND ?? "mock").toLowerCase(),
    uri: process.env.MONGODB_URI ?? "",
    dbName: process.env.MONGODB_DB ?? "sani_demo",
    dataApiUrl: process.env.MONGODB_DATA_API_URL ?? "",
    dataApiKey: process.env.MONGODB_DATA_API_KEY ?? "",
  };
}

/**
 * MongoDB HTTP Data API helper.
 * Reads credentials strictly from server-side environment variables and never logs secrets.
 * Not active unless DATA_BACKEND=mongodb and Data API variables are configured.
 */
export async function mongoDataApiFindProducts(): Promise<Product[]> {
  const cfg = readMongoConfig();
  if (!cfg.dataApiUrl || !cfg.dataApiKey) {
    throw new Error(
      cfg.uri
        ? "MONGODB_URI is set, but no MongoDB driver is bundled in demo/package.json; set MONGODB_DATA_API_URL and MONGODB_DATA_API_KEY or install mongodb when connecting live."
        : "MongoDB adapter is not configured. Set DATA_BACKEND=mongodb along with MONGODB_DATA_API_URL, MONGODB_DATA_API_KEY, and MONGODB_DB."
    );
  }

  const res = await fetch(`${cfg.dataApiUrl.replace(/\/$/, "")}/action/find`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "api-key": cfg.dataApiKey,
    },
    body: JSON.stringify({
      dataSource: process.env.MONGODB_DATA_SOURCE ?? "Cluster0",
      database: cfg.dbName,
      collection: process.env.MONGODB_PRODUCTS_COLLECTION ?? "products",
      filter: {},
    }),
    cache: "no-store",
  });

  if (!res.ok) {
    throw new Error(`MongoDB Data API request failed with HTTP ${res.status}`);
  }

  const payload = (await res.json()) as { documents?: Product[] };
  return payload.documents ?? [];
}
