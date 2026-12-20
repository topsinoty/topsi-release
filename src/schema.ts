import * as z from "zod/mini";

export const writeSchema = z.object({
  type: z.literal("write"),
  path: z.string(),
  content: z.string(),
});

export const removalSchema = z.object({
  type: z.literal("delete"),
  path: z.string(),
});
