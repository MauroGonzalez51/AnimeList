import { z } from "zod";
import { MESSAGES } from "@/messages";
import { ReadKindSchema, WatchKindSchema } from "@/schema/kind";
import { FlexibleNumberSchema, FlexibleValueSchema } from "@/schema/primitives";

export const AdaptedUntilSchema = z
    .object({
        kind: z.union([WatchKindSchema, ReadKindSchema]).optional(),
        chapter: FlexibleNumberSchema.optional().describe(
            MESSAGES.ADAPTATION.CHAPTER,
        ),
        volume: FlexibleNumberSchema.optional().describe(
            MESSAGES.ADAPTATION.VOLUME,
        ),
        episode: FlexibleNumberSchema.optional().describe(
            MESSAGES.ADAPTATION.EPISODE,
        ),
        arc: z.string().optional().describe(MESSAGES.ADAPTATION.ARC),
        notes: FlexibleValueSchema.optional().describe(
            MESSAGES.ADAPTATION.NOTES,
        ),
    })
    .meta({ id: "AdaptedUntil" });
