import { z } from "zod";
import { MESSAGES } from "@/messages";

export const AliasSchema = z
    .union([
        z.string().min(1),
        z.object({
            name: z.string().min(1).describe(MESSAGES.ALIAS.NAME),
            lang: z.string().min(1).describe(MESSAGES.ALIAS.LANG),
        }),
    ])
    .meta({ id: "Alias" });
