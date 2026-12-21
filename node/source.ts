import * as z from "zod/mini";

const blobs = z.record(z.string(), z.string());

export const sourceSchema = z.strictObject({
  commit: z.string().check(z.length(40)),
  sourceDateEpoch: z.int(),
  tracked: blobs,
  local: blobs,
});
