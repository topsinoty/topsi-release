import { create, type Effect, type Message } from "../build/index.js";
import type { Change, ChangeSet, Collected, WorkspaceChange } from "./types.ts";
import { changeSetSchema } from "./schema.ts";

function step(message: Message): Array<Effect> {
  return create({}).step(message);
}

export function secretIn(path: string, text: string): string | undefined {
  const effects = step({
    secretIn: {
      path,
      text,
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "secret" in effect);

  return found && typeof found !== "string" && "secret" in found ? found.secret.reason : undefined;
}

export function exclusion(path: string, bytes?: Uint8Array): string | undefined {
  const effects = step({
    exclusion: {
      path,
      ...(bytes && { bytes }),
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "excluded" in effect);

  return found && typeof found !== "string" && "excluded" in found
    ? found.excluded.reason
    : undefined;
}

export function isText(bytes: Uint8Array): boolean {
  const effects = step({ isText: { bytes } });
  const found = effects.find((effect) => typeof effect !== "string" && "text" in effect);

  return Boolean(found && typeof found !== "string" && "text" in found && found.text.value);
}

export function collectChanges(changes: ReadonlyArray<WorkspaceChange>): Collected {
  const effects = step({ collectChanges: { changes: [...changes] } });
  const found = effects.find((effect) => typeof effect !== "string" && "collected" in effect);

  if (!found || typeof found === "string" || !("collected" in found)) {
    throw new Error("Missing release collection effect");
  }

  return found.collected.value;
}

export async function renderPatch(
  changes: ReadonlyArray<Change>,
  readBase: (path: string) => Promise<string | undefined>,
) {
  const entries = await Promise.all(
    changes.map(async (change): Promise<[string, string | undefined]> => {
      const before = await readBase(change.path);

      return [change.path, before];
    }),
  );

  const effects = step({
    renderPatch: {
      changes: [...changes],
      base: new Map(entries),
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "patch" in effect);

  if (!found || typeof found === "string" || !("patch" in found)) {
    throw new Error("Missing release patch effect");
  }

  return found.patch.text;
}

export function zipChanges(input: ChangeSet): Uint8Array {
  const changes = changeSetSchema.parse(input);
  const effects = step({ zipChanges: { changes } });
  const found = effects.find((effect) => typeof effect !== "string" && "archive" in effect);

  if (!found || typeof found === "string" || !("archive" in found)) {
    throw new Error("Missing release archive effect");
  }

  return found.archive.bytes;
}

export function groupByRepository(changes: ReadonlyArray<Change>) {
  const effects = step({ groupByRepository: { changes: [...changes] } });
  const found = effects.find((effect) => typeof effect !== "string" && "groups" in effect);

  if (!found || typeof found === "string" || !("groups" in found)) {
    throw new Error("Missing release groups effect");
  }

  return new Map(found.groups.values);
}
