import { readFile } from "node:fs/promises";
import { releaseIdOf as createReleaseId } from "@packages/release";
import type { ReleaseOptions, SourceIdentity } from "./types.ts";

const lockFiles = ["os/etc/build.lock", "os/etc/packages.lock", "pnpm-lock.yaml", "Cargo.lock"];

export async function releaseIdOf(source: SourceIdentity, options: ReleaseOptions) {
  const locks = await Promise.all(
    lockFiles.map(async (path) => [path, await readFile(path)] as const),
  );

  return createReleaseId(source, options, locks, process.version);
}
