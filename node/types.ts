import type * as z from "zod/mini";
import type { sourceSchema } from "./source.ts";
import type { Files } from "@packages/core";

export type ReleaseOptions = Readonly<{
  profiles: "all" | ReadonlyArray<string>;
  origin: string;
  base: string;
  features: Readonly<Record<string, boolean>>;
}>;

export type SourceIdentity = z.infer<typeof sourceSchema>;

export type OsEntry = Readonly<{
  path: string;
  size: number;
  sha256: string;
  kind: "tracked" | "generated" | "installed";
  blob?: string;
}>;

export type ReleaseParts = Readonly<{
  releaseId: string;
  source: SourceIdentity;
  pages: Files;
  os: Files;
  installed: Files;
  runtime: Files;
}>;
