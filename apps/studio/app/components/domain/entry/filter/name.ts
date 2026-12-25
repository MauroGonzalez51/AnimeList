import type { FlatEntry } from "@/lib/schema";
import { aliasName, effectiveAliases } from "@/lib/schema/alias";

export function matchesName(
    item: FlatEntry,
    value: string | undefined,
    byId: ReadonlyMap<string, FlatEntry>,
) {
    if (!value) {
        return undefined;
    }

    const query = value.toLowerCase();
    if (item.name.toLowerCase().includes(query)) {
        return true;
    }

    return effectiveAliases(item, byId).some((alias) =>
        aliasName(alias).toLowerCase().includes(query),
    );
}
