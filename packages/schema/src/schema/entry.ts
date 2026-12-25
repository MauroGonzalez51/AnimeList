/* eslint-disable ts/no-use-before-define -- recursive schema: variants reference EntrySchema lazily via getters */
import type { Entry } from "@/types";
import { z } from "zod";
import { MESSAGES } from "@/messages";
import { AdaptedUntilSchema } from "@/schema/adaptation";
import { AliasSchema } from "@/schema/alias";
import {
    ReadKindSchema,
    UniverseKindSchema,
    WatchKindSchema,
} from "@/schema/kind";
import { FlexibleValueSchema } from "@/schema/primitives";
import { EntryReferenceSchema } from "@/schema/relation";
import { ReadStatusSchema, WatchStatusSchema } from "@/schema/status";

export const EntryBaseSchema = z.object({
    id: z.string().optional().describe(MESSAGES.ENTRY.ID),
    references: z
        .array(EntryReferenceSchema)
        .optional()
        .describe(MESSAGES.ENTRY.REFERENCE),
    name: z.string().min(1),
    aliases: z.array(AliasSchema).optional().describe(MESSAGES.ENTRY.ALIASES),
    chronology: z.string().optional(),
    notes: FlexibleValueSchema.optional().describe(MESSAGES.ENTRY.NOTES),
});

const UniverseEntrySchema = EntryBaseSchema.safeExtend({
    kind: UniverseKindSchema,
    get children() {
        return z.array(EntrySchema).optional();
    },
    get related() {
        return z.array(EntrySchema).optional();
    },
}).meta({ id: "UniverseEntry" });

const WatchEntrySchema = EntryBaseSchema.safeExtend({
    kind: WatchKindSchema.default("anime"),
    status: WatchStatusSchema.optional().describe(MESSAGES.ENTRY.STATUS),
    adaptedUntil: AdaptedUntilSchema.optional().describe(
        MESSAGES.ENTRY.ADAPTED_UNTIL,
    ),
    get children() {
        return z.array(EntrySchema).optional();
    },
    get related() {
        return z.array(EntrySchema).optional();
    },
}).meta({ id: "WatchEntry" });

const ReadEntrySchema = EntryBaseSchema.safeExtend({
    kind: ReadKindSchema,
    status: ReadStatusSchema.optional().describe(MESSAGES.ENTRY.STATUS),
    adaptedUntil: AdaptedUntilSchema.optional().describe(
        MESSAGES.ENTRY.ADAPTED_UNTIL,
    ),
    get children() {
        return z.array(EntrySchema).optional();
    },
    get related() {
        return z.array(EntrySchema).optional();
    },
}).meta({ id: "ReadEntry" });

export const EntrySchema: z.ZodType<Entry> = z
    .discriminatedUnion("kind", [
        UniverseEntrySchema,
        WatchEntrySchema,
        ReadEntrySchema,
    ])
    .meta({ id: "Entry" });
