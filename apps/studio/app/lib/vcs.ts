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
