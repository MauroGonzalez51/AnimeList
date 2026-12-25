import type { z } from "zod";
import { StoreSchema } from "@/schema/store";

export function generateSchema(): z.core.JSONSchema.BaseSchema {
    return StoreSchema.toJSONSchema();
}
