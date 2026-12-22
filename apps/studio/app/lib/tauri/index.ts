import { z } from "zod";
import { defineCommands } from "@/lib/tauri/commands";
import { vcsCommands } from "@/lib/tauri/vcs";

export const Config = z.object({
    store_path: z.string().nullable(),
    store_schema_path: z.string().nullable(),
    vcs: z.object({
        enabled: z.boolean(),
        provider: z.enum(["git"]),
    }),
});

export const tauri = defineCommands({
    get_config: {
        result: Config,
    },
    save_config: {
        input: z.object({ config: Config }),
        result: Config,
    },
    ...vcsCommands,
});
