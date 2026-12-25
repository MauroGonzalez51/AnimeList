import { z } from "zod";
import { MESSAGES } from "@/messages";

export const UniverseKindSchema = z
    .literal("universe")
    .meta({ id: "UniverseKind" });

export const WatchKindSchema = z
    .union([
        z.literal("anime").describe(MESSAGES.KIND.JP),
        z.literal("donghua").describe(MESSAGES.KIND.CH),
        z.literal("aeni").describe(MESSAGES.KIND.KR),
        z.literal("ova"),
        z.literal("movie"),
        z.literal("jdrama").describe(MESSAGES.KIND.JP),
        z.literal("cdrama").describe(MESSAGES.KIND.CH),
        z.literal("kdrama").describe(MESSAGES.KIND.KR),
    ])
    .meta({ id: "WatchKind" });

export const ReadKindSchema = z
    .union([
        z.literal("manga").describe(MESSAGES.KIND.JP),
        z.literal("manhua").describe(MESSAGES.KIND.CH),
        z.literal("manhwa").describe(MESSAGES.KIND.KR),
        z.literal("light-novel"),
        z.literal("web-novel"),
        z.literal("other"),
    ])
    .meta({ id: "ReadKind" });
