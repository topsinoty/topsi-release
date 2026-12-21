import {
  create,
  type Effect,
  type Manifest,
  type ManifestInput,
  type Verification,
} from "../build/index.js";

export type ReleaseInputs = ManifestInput;
export type ReleaseManifest = Manifest;
export type VerifyResult = Verification;

function step(message: Parameters<ReturnType<typeof create>["step"]>[0]): Array<Effect> {
  return create({}).step(message);
}

export function createManifest(
  files: ReadonlyMap<string, Uint8Array>,
  inputs: ReleaseInputs,
): ReleaseManifest {
  const effects = step({
    createManifest: {
      files: [...files],
      inputs,
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "manifest" in effect);

  if (!found || typeof found === "string" || !("manifest" in found)) {
    throw new Error("Missing release manifest effect");
  }

  return found.manifest.value;
}

export function verifyManifest(
  files: ReadonlyMap<string, Uint8Array>,
  manifest: ReleaseManifest,
): VerifyResult {
  const effects = step({
    verifyManifest: {
      files: [...files],
      manifest,
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "verification" in effect);

  if (!found || typeof found === "string" || !("verification" in found)) {
    throw new Error("Missing release verification effect");
  }

  return found.verification.value;
}
