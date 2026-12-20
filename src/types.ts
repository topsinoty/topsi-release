import type * as z from "zod/mini";
import type { changeSetSchema } from "./changes.ts";

export type ChangeSet = z.infer<typeof changeSetSchema>;

export type Change = ChangeSet["files"][number];

export type WorkspaceChange = Readonly<{
  type: "write" | "remove" | "mkdir";
  path: string;
  value?: Uint8Array;
}>;

export type Skipped = Readonly<{
  path: string;
  reason: string;
}>;

export type Collected = Readonly<{
  changes: ReadonlyArray<Change>;
  skipped: ReadonlyArray<Skipped>;
}>;

export type ReadBase = (path: string) => Promise<string | undefined>;
