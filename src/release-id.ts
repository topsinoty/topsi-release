import { create, type Effect, type ReleaseOptions, type SourceIdentity } from "../build/index.js";

export function releaseIdOf(
  source: SourceIdentity,
  options: ReleaseOptions,
  locks: ReadonlyArray<readonly [string, Uint8Array]>,
  node: string,
): string {
  const effects: Array<Effect> = create({}).step({
    releaseId: {
      source,
      options,
      node,
      locks: locks.map(([path, bytes]) => [path, bytes]),
    },
  });

  const found = effects.find((effect) => typeof effect !== "string" && "identity" in effect);

  if (!found || typeof found === "string" || !("identity" in found)) {
    throw new Error("Missing release identity effect");
  }

  return found.identity.value;
}
