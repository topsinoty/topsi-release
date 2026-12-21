import { readFile } from "node:fs/promises";
import { releaseIdOf as createReleaseId } from "@packages/release";
import type { ReleaseOptions, SourceIdentity } from "./types.ts";

const lockFiles = ["os/etc/build.lock", "os/etc/packages.lock", "pnpm-lock.yaml", "Cargo.lock"];

async function lockEntry(path: string): Promise<readonly [string, Uint8Array]> {
  return [path, await readFile(path)];
}

export async function releaseIdOf(source: SourceIdentity, options: ReleaseOptions) {
  const locks = await Promise.all(lockFiles.map((path) => lockEntry(path)));

  return createReleaseId(source, options, locks, process.version);
}
