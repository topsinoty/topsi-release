import {
  comparePaths,
  fingerprint,
  isFilePath,
  sha256,
  type Fingerprint,
} from '../../foundation/src/index.ts';
export interface ReleaseInputs {
  readonly releaseId: string;
  readonly commit: string;
  readonly sourceDateEpoch: number;
}

export interface ManifestFile extends Fingerprint {
  readonly path: string;
}

export interface ReleaseManifest extends ReleaseInputs {
  readonly files: readonly ManifestFile[];
}

export interface VerifyResult {
  readonly ok: boolean;
  readonly missing: readonly string[];
  readonly extra: readonly string[];
  readonly changed: readonly string[];
}

function sortedPaths(files: ReadonlyMap<string, Uint8Array>): string[] {
  return files.keys().toArray().toSorted(comparePaths);
}

export async function createManifest(
  files: ReadonlyMap<string, Uint8Array>,
  inputs: ReleaseInputs,
): Promise<ReleaseManifest> {
  const entries: ManifestFile[] = [];
  for (const path of sortedPaths(files)) {
    const value = files.get(path);
    if (!value) {
      throw new Error(`MISSING_PAYLOAD: ${path}`);
    }
    if (!isFilePath(path)) {
      throw new Error(`INVALID_PATH: ${path}`);
    }
    entries.push({ path, ...(await fingerprint(value)) });
  }
  return { ...inputs, files: entries };
}

export async function verifyManifest(
  files: ReadonlyMap<string, Uint8Array>,
  manifest: ReleaseManifest,
): Promise<VerifyResult> {
  const expected = new Map(manifest.files.map((file) => [file.path, file]));
  const missing = manifest.files.map((file) => file.path).filter((path) => !files.has(path));
  const extra = sortedPaths(files).filter((path) => !expected.has(path));
  const changed: string[] = [];
  for (const path of sortedPaths(files)) {
    const file = expected.get(path);
    const value = files.get(path);
    if (!file || !value) {
      continue;
    }
    if (file.size !== value.byteLength || file.sha256 !== (await sha256(value))) {
      changed.push(path);
    }
  }
  return {
    ok: missing.length === 0 && extra.length === 0 && changed.length === 0,
    missing,
    extra,
    changed,
  };
}
