export * from "./changes.ts";
import {
  comparePaths,
  sequence,
  fingerprint,
  isFilePath,
  sha256,
  type Fingerprint,
} from "../../foundation/src/index.ts";

export interface ReleaseInputs {
  readonly releaseId: string;
  readonly commit: string;
  readonly sourceDateEpoch: number;
}

export interface ManifestFile extends Fingerprint {
  readonly path: string;
}

export interface ReleaseManifest extends ReleaseInputs {
  readonly files: ReadonlyArray<ManifestFile>;
}

export interface VerifyResult {
  readonly ok: boolean;
  readonly missing: ReadonlyArray<string>;
  readonly extra: ReadonlyArray<string>;
  readonly changed: ReadonlyArray<string>;
}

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
