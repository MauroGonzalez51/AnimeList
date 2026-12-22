import type { VcsChangeValue } from "@/lib/tauri/vcs";

export const KIND_LETTER: Record<VcsChangeValue["kind"], string> = {
    modified: "M",
    added: "A",
    deleted: "D",
    renamed: "R",
    copied: "C",
    type_changed: "T",
    untracked: "U",
    conflicted: "!",
};

export const KIND_COLOR: Record<VcsChangeValue["kind"], string> = {
    modified: "text-amber-600 dark:text-amber-400",
    added: "text-emerald-600 dark:text-emerald-400",
    deleted: "text-rose-600 dark:text-rose-400",
    renamed: "text-sky-600 dark:text-sky-400",
    copied: "text-sky-600 dark:text-sky-400",
    type_changed: "text-violet-600 dark:text-violet-400",
    untracked: "text-teal-600 dark:text-teal-400",
    conflicted: "text-red-600 dark:text-red-400",
};

export interface DiffLine {
    variant: "default" | "added" | "removed" | "highlighted";
    text: string;
}

/**
 * Turns unified diff output into display lines. Drops the file header and
 * the first hunk header, turns later hunk headers into a `⋯` separator, and
 * strips the `+`/`-`/space prefix that `CodeBlockLine` renders as a marker.
 */
export function parseDiff(text: string): DiffLine[] {
    const lines = text.replace(/\n$/, "").split("\n");
    const start = lines.findIndex((line) => line.startsWith("@@"));
    if (start === -1) {
        return [];
    }

    return lines.slice(start + 1).map(toDiffLine);
}

function toDiffLine(line: string): DiffLine {
    if (line.startsWith("@@")) {
        return { variant: "highlighted", text: "⋯" };
    }

    if (line.startsWith("+")) {
        return { variant: "added", text: line.slice(1) };
    }

    if (line.startsWith("-")) {
        return { variant: "removed", text: line.slice(1) };
    }

    return { variant: "default", text: line.slice(1) };
}
