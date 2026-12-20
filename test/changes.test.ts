import assert from "node:assert/strict";
import { test } from "node:test";
import { collectChanges, groupByRepository } from "../src/index.ts";

const encode = (value: string) => new TextEncoder().encode(value);
const edited = "one\n2\nthree\n";
const page = "/srv/site/content/a.md";
const gone = "/srv/site/content/b.md";
const added = "/srv/site/content/c.md";

void test("only distribution source is collected and secrets are refused", () => {
  const { changes, skipped } = collectChanges([
    {
      type: "write",
      path: page,
      value: encode("old\n"),
    },
    {
      type: "write",
      path: page,
      value: encode(edited),
    },
    {
      type: "remove",
      path: gone,
    },
    {
      type: "write",
      path: added,
      value: encode("new\n"),
    },
    {
      type: "mkdir",
      path: "/srv/site/empty",
    },
    {
      type: "write",
      path: "/home/visitor/notes.txt",
      value: encode("private"),
    },
    {
      type: "write",
      path: "/var/lib/pkg/index.json",
      value: encode("{}"),
    },
    {
      type: "write",
      path: "/etc/token.txt",
      value: encode("token = ghp_abcdef"),
    },
    {
      type: "write",
      path: "/srv/site/.env",
      value: encode("A=1"),
    },
    {
      type: "write",
      path: "/srv/site/image.png",
      value: new Uint8Array([0, 159, 146]),
    },
  ]);

  assert.deepEqual(
    changes.map((change) => [change.type, change.path]),
    [
      ["write", page],
      ["delete", gone],
      ["write", added],
    ],
  );

  assert.deepEqual(
    skipped.map((item) => item.path),
    [
      "/etc/token.txt",
      "/home/visitor/notes.txt",
      "/srv/site/.env",
      "/srv/site/image.png",
      "/var/lib/pkg/index.json",
    ],
  );

  assert.deepEqual(groupByRepository(changes).keys().toArray(), ["topsinoty/portfolio"]);
});
