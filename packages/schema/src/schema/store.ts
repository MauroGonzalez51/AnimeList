import { z } from "zod";
import { MESSAGES } from "@/messages";
import { EntrySchema } from "@/schema/entry";

export const MetaSchema = z
    .object({
        name: z.string(),
        github: z.url(),
    })
    .meta({ id: "Meta" });

export const StoreSchema = z.object({
    meta: MetaSchema.describe(MESSAGES.SCHEMA.META),
    entries: z.array(EntrySchema).optional().describe(MESSAGES.SCHEMA.ENTRIES),
});
