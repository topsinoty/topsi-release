import type { Files } from "../../core/src/index.ts";

export type ReleaseOptions = Readonly<{
  profiles: "all" | ReadonlyArray<string>;
  origin: string;
  base: string;
  features: Readonly<Record<string, boolean>>;
}>;

export type SourceIdentity = Readonly<{
  commit: string;
  sourceDateEpoch: number;
  tracked: ReadonlyMap<string, string>;
  isDirty: boolean;
}>;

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
