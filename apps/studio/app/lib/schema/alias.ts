import type { Alias } from "@animelist/packages-schema";
import type { FlatEntry } from "@/lib/schema/types";

export function aliasName(alias: Alias) {
    if (typeof alias === "string") {
        return alias;
    }

    return alias.name;
}

export function aliasKey(alias: Alias) {
    if (typeof alias === "string") {
        return alias.toLowerCase();
    }

    return `${alias.name.toLowerCase()}|${alias.lang.toLowerCase()}`;
}

// own aliases first, then those inherited from every ancestor, without duplicates
export function effectiveAliases(
    entry: FlatEntry,
    byId: ReadonlyMap<string, FlatEntry>,
) {
    const seen = new Set<string>();
    const visited = new Set<string>();
    const result: Alias[] = [];

    let current: FlatEntry | undefined = entry;
    while (current && !visited.has(current.id)) {
        visited.add(current.id);

        for (const alias of current.aliases ?? []) {
            const key = aliasKey(alias);
            if (seen.has(key)) {
                continue;
            }

            seen.add(key);
            result.push(alias);
        }

        current = byId.get(current._parentId ?? "");
    }

    return result;
}
