import type { z } from "zod";
import type { AdaptedUntilSchema } from "@/schema/adaptation";
import type { AliasSchema } from "@/schema/alias";
import type { EntryBaseSchema } from "@/schema/entry";
import type {
    ReadKindSchema,
    UniverseKindSchema,
    WatchKindSchema,
} from "@/schema/kind";
import type {
    ReadStatusSchema,
    StatusBaseSchema,
    WatchStatusSchema,
} from "@/schema/status";
import type { MetaSchema, StoreSchema } from "@/schema/store";

export type Meta = z.infer<typeof MetaSchema>;
export type Store = z.infer<typeof StoreSchema>;

export type EntryBase = z.infer<typeof EntryBaseSchema>;
export type StatusBase = z.infer<typeof StatusBaseSchema>;

export type Alias = z.infer<typeof AliasSchema>;
export type AdaptedUntil = z.infer<typeof AdaptedUntilSchema>;

export type WatchStatus = z.infer<typeof WatchStatusSchema>;
export type ReadStatus = z.infer<typeof ReadStatusSchema>;

export type Entry = UniverseEntry | WatchEntry | ReadEntry;

export type UniverseKind = z.infer<typeof UniverseKindSchema>;
export type UniverseEntry = EntryBase & {
    kind: UniverseKind;
    children?: Entry[] | undefined;
    related?: Entry[] | undefined;
};

export type WatchKind = z.infer<typeof WatchKindSchema>;
export type WatchEntry = EntryBase & {
    kind: WatchKind;
    status?: WatchStatus | undefined;
    adaptedUntil?: AdaptedUntil | undefined;
    children?: Entry[] | undefined;
    related?: Entry[] | undefined;
};

export type ReadKind = z.infer<typeof ReadKindSchema>;
export type ReadEntry = EntryBase & {
    kind: ReadKind;
    status?: ReadStatus | undefined;
    adaptedUntil?: AdaptedUntil | undefined;
    children?: Entry[] | undefined;
    related?: Entry[] | undefined;
};
