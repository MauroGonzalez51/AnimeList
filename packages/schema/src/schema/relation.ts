import { z } from "zod";
import { MESSAGES } from "@/messages";

export const RelationSchema = z
    .union([
        z.literal("prequel").describe(MESSAGES.ENTRY_RELATION.PREQUEL),
        z.literal("sequel").describe(MESSAGES.ENTRY_RELATION.SEQUEL),
        z.literal("universe").describe(MESSAGES.ENTRY_RELATION.UNIVERSE),
        z.literal("author").describe(MESSAGES.ENTRY_RELATION.AUTHOR),
        z.literal("unknown").describe(MESSAGES.ENTRY_RELATION.UNKNOWN),
    ])
    .meta({ id: "Relation" });

export const EntryReferenceSchema = z
    .object({
        id: z.string().describe(MESSAGES.ENTRY_REFERENCE.ID),
        relation: z
            .array(RelationSchema)
            .optional()
            .describe(MESSAGES.ENTRY_REFERENCE.RELATION),
    })
    .meta({ id: "EntryReference" });
