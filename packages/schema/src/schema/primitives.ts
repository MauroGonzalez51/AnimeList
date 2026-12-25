import { z } from "zod";

export const FlexibleValueSchema = z
    .union([
        z.string(),
        z.record(z.string(), z.unknown()),
        z.array(z.union([z.string(), z.record(z.string(), z.unknown())])),
    ])
    .meta({ id: "FlexibleValue" });

export const FlexibleNumberSchema = z
    .union([z.string(), z.number().positive()])
    .meta({ id: "FlexibleNumber" });
