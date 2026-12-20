import type { ReleaseOptions, SourceIdentity, OsEntry, ReleaseParts } from "./types.ts";
import { readFile } from "node:fs/promises";
import {
  canonicalBytes,
  comparePaths,
  fingerprint,
  sha256,
  type Files,
} from "../../core/src/index.ts";
import { createManifest } from "../src/index.ts";
import { git } from "../../core/node/index.ts";

const lockFiles = ["os/etc/build.lock", "os/etc/packages.lock", "pnpm-lock.yaml"];

function trackedEntry(line: string): readonly [string, string, string] {
  const [meta = "", path = ""] = line.split("\t", 2);
  const [mode = "", , blob = ""] = meta.split(" ", 3);

  return [path, mode, blob];
}

export async function sourceIdentity(): Promise<SourceIdentity> {
  const commit = await git("rev-parse", "HEAD");
  const working = await git("stash", "create");
  const listing = await git("ls-tree", "-r", working || commit);

  return {
    commit,
    sourceDateEpoch: Number(await git("show", "-s", "--format=%ct", "HEAD")),
    isDirty: working !== "",
    tracked: new Map(
      listing
        .split("\n")
        .filter(Boolean)
        .map((line) => trackedEntry(line))
        .map(([path, mode, blob]) => [path, `${mode} ${blob}`]),
    ),
  };
}

async function lockEntry(path: string): Promise<readonly [string, string]> {
  const bytes = await readFile(path);

  return [path, await sha256(bytes)];
}

export async function releaseIdOf(
  source: SourceIdentity,
  options: ReleaseOptions & Readonly<{ origins?: Readonly<Record<string, string>> }>,
) {
  const locks = await Promise.all(lockFiles.map(async (path) => lockEntry(path)));

  return sha256(
    canonicalBytes({
      commit: source.commit,
      sourceDateEpoch: source.sourceDateEpoch,
      tracked: Object.fromEntries(source.tracked),
      locks: Object.fromEntries(locks),
      node: process.version,
      options,
    }),
  );
}

function origin(isInstalled: boolean, isTracked: boolean): OsEntry["kind"] {
  if (isInstalled) {
    return "installed";
  }

  return isTracked ? "tracked" : "generated";
}

async function osIndex(
  files: Files,
  source: SourceIdentity,
  installed: Files,
): Promise<Array<OsEntry>> {
  const paths = files.keys().toArray().toSorted(comparePaths);

  return Promise.all(
    paths.map(async (path) => {
      const bytes = files.get(path) ?? new Uint8Array();
      const tracked = source.tracked.get(`os${path}`);
      const blob = tracked?.split(" ", 2)[1];

      return {
        path,
        ...(await fingerprint(bytes)),
        kind: origin(installed.has(path), tracked !== undefined),
        ...(blob && { blob }),
      };
    }),
  );
}

export async function assembleRelease(parts: ReleaseParts): Promise<Map<string, Uint8Array>> {
  const { releaseId, source, pages, os, installed, runtime } = parts;
  const payload = new Map<string, Uint8Array>([...pages, ...runtime]);
  const index = await osIndex(os, source, installed);

  payload.set("/_os/index.json", canonicalBytes(index));

  for (const [path, bytes] of os) {
    payload.set(`/_os${path}`, bytes);
  }

  const manifest = canonicalBytes(
    await createManifest(payload, {
      releaseId,
      commit: source.commit,
      sourceDateEpoch: source.sourceDateEpoch,
    }),
  );

  const root = `/releases/${releaseId}`;
  const output = new Map<string, Uint8Array>(pages);

  for (const [path, bytes] of payload) {
    output.set(`${root}${path}`, bytes);
  }

  output.set(`${root}/manifest.json`, manifest);

  const pointer = {
    releaseId,
    manifest: `${root}/manifest.json`,
    sha256: await sha256(manifest),
  };

  const record = canonicalBytes(pointer);

  output.set(`${root}/_build.json`, record);
  output.set("/_build.json", record);

  return output;
}
