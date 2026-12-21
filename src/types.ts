export type {
  Change,
  ChangeSet,
  Collected,
  ReleaseOptions,
  Skipped,
  SourceIdentity,
  WorkspaceChange,
} from "../build/index.js";
import type { ReleaseParts as WireReleaseParts } from "../build/index.js";

export type ReleaseInput = Omit<WireReleaseParts, "pages" | "os" | "installed" | "runtime"> &
  Readonly<{
    pages: ReadonlyMap<string, Uint8Array>;
    os: ReadonlyMap<string, Uint8Array>;
    installed: ReadonlyMap<string, Uint8Array>;
    runtime: ReadonlyMap<string, Uint8Array>;
  }>;

export type ReadBase = (path: string) => Promise<string | undefined>;
