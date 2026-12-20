export interface ReleaseInputs {
  readonly releaseId: string;
  readonly commit: string;
  readonly sourceDateEpoch: number;
}

export interface ManifestFile {
  readonly path: string;
  readonly size: number;
  readonly sha256: string;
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

async function hash(value: Uint8Array): Promise<string> {
  const buffer = new ArrayBuffer(value.byteLength);
  new Uint8Array(buffer).set(value);
  const digest = await globalThis.crypto.subtle.digest('SHA-256', buffer);
  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

function sortedPaths(files: ReadonlyMap<string, Uint8Array>): string[] {
  return files.keys().toArray().toSorted(comparePaths);
}

function comparePaths(a: string, b: string): number {
  if (a < b) {
    return -1;
  }
  if (a > b) {
    return 1;
  }
  return 0;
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
    if (!path.startsWith('/') || path.includes('..')) {
      throw new Error(`INVALID_PATH: ${path}`);
    }
    entries.push({ path, size: value.byteLength, sha256: await hash(value) });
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
    if (file.size !== value.byteLength || file.sha256 !== (await hash(value))) {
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
