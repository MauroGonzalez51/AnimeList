import { z } from "zod";
import { MESSAGES } from "@/messages";

export const UserProgressSchema = z
    .union([
        z.literal("completed").describe(MESSAGES.USER_PROGRESS.COMPLETED),
        z.literal("on-hold").describe(MESSAGES.USER_PROGRESS.ON_HOLD),
        z.literal("dropped").describe(MESSAGES.USER_PROGRESS.DROPPED),
    ])
    .meta({ id: "UserProgress" });

export const MediaProgressSchema = z
    .union([z.literal("finished").describe(MESSAGES.MEDIA_PROGRESS.FINISHED)])
    .meta({ id: "MediaProgress" });

export const WatchProgressSchema = z
    .union([
        z.literal("watching").describe(MESSAGES.WATCH_PROGRESS.WATCHING),
        z
            .literal("plan-to-watch")
            .describe(MESSAGES.WATCH_PROGRESS.PLAN_TO_WATCH),
        ...UserProgressSchema.options,
        z.literal("airing").describe(MESSAGES.WATCH_PROGRESS.AIRING),
        z.literal("upcoming").describe(MESSAGES.WATCH_PROGRESS.UPCOMING),
        z.literal("cancelled").describe(MESSAGES.WATCH_PROGRESS.CANCELLED),
        ...MediaProgressSchema.options,
    ])
    .meta({ id: "WatchProgress" });

export const ReadProgressSchema = z
    .union([
        z.literal("reading").describe(MESSAGES.READ_PROGRESS.READING),
        z.literal("plan-to-read").describe(MESSAGES.READ_PROGRESS.PLAN_TO_READ),
        ...UserProgressSchema.options,
        z.literal("publishing").describe(MESSAGES.READ_PROGRESS.PUBLISHING),
        z.literal("discontinued").describe(MESSAGES.READ_PROGRESS.DISCONTINUED),
        z.literal("on-hiatus").describe(MESSAGES.READ_PROGRESS.ON_HIATUS),
        ...MediaProgressSchema.options,
    ])
    .meta({ id: "ReadProgress" });
