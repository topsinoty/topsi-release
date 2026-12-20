import { createTwoFilesPatch } from "diff";
import { zipSync } from "fflate";
import * as z from "zod/mini";
import { canonicalBytes, comparePaths, isFilePath } from "../../foundation/src/index.ts";

export const maximumFileBytes = 1024 * 1024;
export const maximumFiles = 200;

const writeSchema = z.object({
  type: z.literal("write"),
  path: z.string(),
  content: z.string(),
});

const removalSchema = z.object({
  type: z.literal("delete"),
  path: z.string(),
});

export const changeSetSchema = z.object({
  baseRelease: z.string().check(z.length(64)),
  baseCommit: z.string().check(z.length(40)),
  files: z.array(z.union([writeSchema, removalSchema])).check(z.maxLength(maximumFiles)),
});

export type ChangeSet = z.infer<typeof changeSetSchema>;
export type Change = ChangeSet["files"][number];

export interface WorkspaceChange {
  readonly type: "write" | "remove" | "mkdir";
  readonly path: string;
  readonly value?: Uint8Array;
}
export interface Skipped {
  readonly path: string;
  readonly reason: string;
}
export interface Collected {
  readonly changes: ReadonlyArray<Change>;
  readonly skipped: ReadonlyArray<Skipped>;
}

const personal = ["home", "tmp", "run", "proc", "sys", "dev", "mnt"].map((name) => `/${name}/`);
const generated = ["/var/", "/usr/share/applications/", "/opt/"];

const secretMarkers = [
  "-----BEGIN RSA PRIVATE KEY",
  "-----BEGIN OPENSSH PRIVATE KEY",
  "-----BEGIN EC PRIVATE KEY",
  "-----BEGIN PRIVATE KEY",
  "ghp_",
  "gho_",
  "github_pat_",
  "AKIA",
  "xoxb-",
  "sk-ant-",
];

const secretNames = [".env", ".npmrc", ".netrc", "id_rsa", "id_ed25519", ".pem", ".key"];

function isUnder(path: string, prefixes: ReadonlyArray<string>) {
  return prefixes.some((prefix) => path.startsWith(prefix));
}

export function secretIn(path: string, text: string): string | undefined {
  const name = path.slice(path.lastIndexOf("/") + 1);

  if (secretNames.some((suffix) => name === suffix || name.endsWith(suffix))) {
    return "a file that usually holds secrets";
  }

  const marker = secretMarkers.find((item) => text.includes(item));

  return marker === undefined ? undefined : `text that looks like a secret (${marker.trim()})`;
}

export function exclusion(path: string, bytes?: Uint8Array): string | undefined {
  if (!isFilePath(path) || path.includes("\\")) {
    return "an invalid path";
  }

  if (isUnder(path, personal)) {
    return "a personal or runtime file";
  }

  if (isUnder(path, generated)) {
    return "generated or installed output";
  }

  if (bytes && bytes.byteLength > maximumFileBytes) {
    return "larger than 1 MB";
  }

  if (bytes && !isText(bytes)) {
    return "not UTF-8 text";
  }

  return bytes ? secretIn(path, new TextDecoder().decode(bytes)) : undefined;
}

export function isText(bytes: Uint8Array) {
  try {
    new TextDecoder("utf-8", { fatal: true }).decode(bytes);

    return !bytes.includes(0);
  } catch {
    return false;
  }
}

export function collectChanges(changes: ReadonlyArray<WorkspaceChange>): Collected {
  const latest = new Map<string, WorkspaceChange>();

  for (const change of changes) {
    if (change.type !== "mkdir") {
      latest.set(change.path, change);
    }
  }

  const sorted = latest
    .values()
    .toArray()
    .toSorted((left, right) => comparePaths(left.path, right.path));

  const skipped = sorted.flatMap((change) => {
    const reason = exclusion(change.path, change.value);

    return reason === undefined
      ? []
      : {
          path: change.path,
          reason,
        };
  });

  const refused = new Set(skipped.map((item) => item.path));

  const kept = sorted
    .filter((change) => !refused.has(change.path))
    .map((change): Change =>
      change.type === "write"
        ? {
            type: "write",
            path: change.path,
            content: new TextDecoder().decode(change.value),
          }
        : {
            type: "delete",
            path: change.path,
          },
    );

  return {
    changes: kept,
    skipped,
  };
}

function modeLine(before?: string, after?: string) {
  if (before === undefined) {
    return "new file mode 100644\n";
  }

  return after === undefined ? "deleted file mode 100644\n" : "";
}

export type ReadBase = (path: string) => Promise<string | undefined>;

export async function renderPatch(changes: ReadonlyArray<Change>, readBase: ReadBase) {
  const parts = await Promise.all(
    changes.map(async (change) => {
      const before = await readBase(change.path);
      const after = change.type === "write" ? change.content : undefined;

      if (before === after) {
        return "";
      }

      const repositoryPath = `os${change.path}`;
      const header = `diff --git a/${repositoryPath} b/${repositoryPath}\n`;

      const mode = modeLine(before, after);

      const body = createTwoFilesPatch(
        before === undefined ? "/dev/null" : `a/${repositoryPath}`,
        after === undefined ? "/dev/null" : `b/${repositoryPath}`,
        before ?? "",
        after ?? "",
        undefined,
        undefined,
        { context: 3 },
      );

      return header + mode + body.slice(body.indexOf("---"));
    }),
  );

  return parts.join("");
}

export function zipChanges(set: ChangeSet): Uint8Array {
  const entries: Record<string, Uint8Array> = {};
  const encoder = new TextEncoder();

  for (const change of set.files) {
    if (change.type === "write") {
      entries[`files/os${change.path}`] = encoder.encode(change.content);
    }
  }

  entries["changes.json"] = canonicalBytes({
    baseRelease: set.baseRelease,
    baseCommit: set.baseCommit,
    written: set.files
      .filter((change) => change.type === "write")
      .map((change) => `os${change.path}`),
    deleted: set.files
      .filter((change) => change.type === "delete")
      .map((change) => `os${change.path}`),
  });

  return zipSync(entries, { mtime: new Date(Date.UTC(1980, 0, 1)) });
}

export function groupByRepository(changes: ReadonlyArray<Change>) {
  const groups = new Map<string, Array<Change>>();

  for (const change of changes) {
    const [, root = "", name = "", owner = ""] = change.path.split("/", 4);

    const repository =
      root === "usr" && name === "src" ? `package ${owner}` : "topsinoty/portfolio";

    const list = groups.get(repository) ?? [];

    list.push(change);
    groups.set(repository, list);
  }

  return groups;
}
