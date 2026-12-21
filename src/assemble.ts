import { create, type Effect } from "../build/index.js";
import type { ReleaseInput } from "./types.ts";

export function assembleRelease(parts: ReleaseInput): Map<string, Uint8Array> {
  const effects: Array<Effect> = create({}).step({
    assembleRelease: {
      parts: {
        releaseId: parts.releaseId,
        source: parts.source,
        pages: [...parts.pages],
        os: [...parts.os],
        installed: [...parts.installed],
        runtime: [...parts.runtime],
      },
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "files" in effect);

  if (!found || typeof found === "string" || !("files" in found)) {
    throw new Error("Missing release assembly effect");
  }

  return new Map(found.files.files);
}
