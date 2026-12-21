import assert from "node:assert/strict";
import { test } from "node:test";
import { createManifest, verifyManifest } from "@packages/release";

const bytes = (value: string) => new TextEncoder().encode(value);

const homePage = "/index.html";

void test("release manifest is deterministic and verifies payload bytes", async () => {
  const files = new Map([
    [homePage, bytes("<h1>CV</h1>")],
    ["/styles.css", bytes("body{}")],
  ]);

  const manifest = await createManifest(files, {
    releaseId: "fixture",
    commit: "abc",
    sourceDateEpoch: 0,
  });

  assert.equal(manifest.releaseId, "fixture");

  assert.deepEqual(await verifyManifest(files, manifest), {
    ok: true,
    missing: [],
    extra: [],
    changed: [],
  });

  assert.deepEqual(
    manifest,
    await createManifest(files, {
      releaseId: "fixture",
      commit: "abc",
      sourceDateEpoch: 0,
    }),
  );
});

void test("release verifier separates missing, extra and changed payloads", async () => {
  const original = new Map([
    [homePage, bytes("one")],
    ["/old.css", bytes("old")],
  ]);

  const manifest = await createManifest(original, {
    releaseId: "fixture",
    commit: "abc",
    sourceDateEpoch: 0,
  });

  const changed = new Map([
    [homePage, bytes("two")],
    ["/new.css", bytes("new")],
  ]);

  const result = await verifyManifest(changed, manifest);

  assert.deepEqual(result, {
    ok: false,
    missing: ["/old.css"],
    extra: ["/new.css"],
    changed: [homePage],
  });
});
