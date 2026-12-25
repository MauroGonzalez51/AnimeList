import { z } from "zod";
import { MESSAGES } from "@/messages";
import { FlexibleNumberSchema, FlexibleValueSchema } from "@/schema/primitives";
import { ReadProgressSchema, WatchProgressSchema } from "@/schema/progress";

export const StatusBaseSchema = z.object({
    favorite: z.boolean().optional().describe(MESSAGES.STATUS_BASE.FAVORITE),
    rating: z
        .number()
        .positive()
        .optional()
        .describe(MESSAGES.STATUS_BASE.RATING),
    review: FlexibleValueSchema.optional().describe(
        MESSAGES.STATUS_BASE.REVIEW,
    ),
});

export const WatchStatusSchema = StatusBaseSchema.safeExtend({
    watched: z.boolean().optional().describe(MESSAGES.WATCH_ENTRY.WATCHED),
    progress: z
        .union([WatchProgressSchema, z.array(WatchProgressSchema)])
        .optional()
        .describe(MESSAGES.WATCH_ENTRY.PROGRESS),
    episode: FlexibleNumberSchema.optional().describe(
        MESSAGES.WATCH_ENTRY.EPISODE,
    ),
}).meta({ id: "WatchStatus" });

export const ReadStatusSchema = StatusBaseSchema.safeExtend({
    progress: z
        .union([ReadProgressSchema, z.array(ReadProgressSchema)])
        .optional()
        .describe(MESSAGES.READ_ENTRY.PROGRESS),
    completed: z.boolean().optional().describe(MESSAGES.READ_ENTRY.COMPLETED),
    chapter: FlexibleNumberSchema.optional().describe(
        MESSAGES.READ_ENTRY.CHAPTER,
    ),
}).meta({ id: "ReadStatus" });
