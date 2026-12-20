export * from "./changes.ts";
import {
  comparePaths,
  sequence,
  fingerprint,
  isFilePath,
  sha256,
  type Fingerprint,
} from "../../core/src/index.ts";

export type ReleaseInputs = Readonly<{
  releaseId: string;
  commit: string;
  sourceDateEpoch: number;
}>;

export type ManifestFile = Fingerprint &
  Readonly<{
    path: string;
  }>;

export type ReleaseManifest = ReleaseInputs &
  Readonly<{
    files: ReadonlyArray<ManifestFile>;
  }>;

export type VerifyResult = Readonly<{
  ok: boolean;
  missing: ReadonlyArray<string>;
  extra: ReadonlyArray<string>;
  changed: ReadonlyArray<string>;
}>;

function sortedPaths(files: ReadonlyMap<string, Uint8Array>): Array<string> {
  return files.keys().toArray().toSorted(comparePaths);
}

export async function createManifest(
  files: ReadonlyMap<string, Uint8Array>,
  inputs: ReleaseInputs,
): Promise<ReleaseManifest> {
  const entries: Array<ManifestFile> = [];

  await sequence(sortedPaths(files), async (path) => {
    const value = files.get(path);

    if (!value) {
      throw new Error(`MISSING_PAYLOAD: ${path}`);
    }

    if (!isFilePath(path)) {
      throw new Error(`INVALID_PATH: ${path}`);
    }

    entries.push({
      path,
      ...(await fingerprint(value)),
    });
  });

  return {
    ...inputs,
    files: entries,
  };
}

export async function verifyManifest(
  files: ReadonlyMap<string, Uint8Array>,
  manifest: ReleaseManifest,
): Promise<VerifyResult> {
  const expected = new Map(manifest.files.map((file) => [file.path, file]));
  const missing = manifest.files.map((file) => file.path).filter((path) => !files.has(path));
  const extra = sortedPaths(files).filter((path) => !expected.has(path));
  const changed: Array<string> = [];

  await sequence(sortedPaths(files), async (path) => {
    const file = expected.get(path);
    const value = files.get(path);

    if (!file || !value) {
      return;
    }

    if (file.size !== value.byteLength || file.sha256 !== (await sha256(value))) {
      changed.push(path);
    }
  });

  return {
    missing,
    extra,
    changed,
    ok: missing.length === 0 && extra.length === 0 && changed.length === 0,
  };
}

export * from "./types.ts";
export * from "./schema.ts";
