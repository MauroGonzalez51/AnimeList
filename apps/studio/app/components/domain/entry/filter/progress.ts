import type { FlatEntry } from "@/lib/schema";
import type { EntryProgress } from "@/lib/store";
import { _isUniverse } from "@/lib/store";

export function matchesProgress(
    item: FlatEntry,
    selected: EntryProgress[] | undefined,
) {
    if (!selected?.length) {
        return undefined;
    }

    if (_isUniverse(item)) {
        return false;
    }

    const progress = item.status?.progress;
    if (!progress) {
        return false;
    }

    const list = Array.isArray(progress) ? progress : [progress];

    return list.some((value) => selected.includes(value));
}
