import { z } from "zod";

export const VcsChangeKind = z.enum([
    "modified",
    "added",
    "deleted",
    "renamed",
    "copied",
    "type_changed",
    "untracked",
    "conflicted",
]);

export const VcsChange = z.object({
    path: z.string(),
    original_path: z.string().nullable(),
    kind: VcsChangeKind,
});

export const VcsDiffScope = z.enum(["staged", "unstaged", "untracked"]);

export const VcsStatus = z.object({
    branch: z.string().nullable(),
    upstream: z.string().nullable(),
    ahead: z.number(),
    behind: z.number(),
    staged: z.array(VcsChange),
    unstaged: z.array(VcsChange),
});

export const VcsRef = z.object({
    name: z.string(),
    kind: z.enum(["branch", "tag"]),
    current: z.boolean(),
});

export const VcsCommit = z.object({
    hash: z.string(),
    short_hash: z.string(),
    parents: z.array(z.string()),
    author: z.string(),
    date: z.string(),
    subject: z.string(),
    refs: z.array(VcsRef),
});

export const VcsError = z.discriminatedUnion("kind", [
    z.object({ kind: z.literal("disabled") }),
    z.object({ kind: z.literal("git_missing") }),
    z.object({ kind: z.literal("not_a_repository") }),
    z.object({ kind: z.literal("empty_message") }),
    z.object({ kind: z.literal("nothing_staged") }),
    z.object({ kind: z.literal("failed"), message: z.string() }),
]);

export type VcsChangeValue = z.infer<typeof VcsChange>;
export type VcsDiffScopeValue = z.infer<typeof VcsDiffScope>;
export type VcsStatusValue = z.infer<typeof VcsStatus>;
export type VcsCommitValue = z.infer<typeof VcsCommit>;
export type VcsErrorValue = z.infer<typeof VcsError>;

export const vcsCommands = {
    vcs_available: { result: z.boolean() },
    vcs_status: { result: VcsStatus },
    vcs_diff: {
        input: z.object({ path: z.string(), scope: VcsDiffScope }),
        result: z.string(),
    },
    vcs_stage: {
        input: z.object({ paths: z.array(z.string()) }),
        result: z.null(),
    },
    vcs_unstage: {
        input: z.object({ paths: z.array(z.string()) }),
        result: z.null(),
    },
    vcs_discard: {
        input: z.object({ change: VcsChange }),
        result: z.null(),
    },
    vcs_commit: {
        input: z.object({ message: z.string() }),
        result: z.null(),
    },
    vcs_push: { result: z.null() },
    vcs_pull: { result: z.null() },
    vcs_log: {
        input: z.object({ skip: z.number(), limit: z.number() }),
        result: z.array(VcsCommit),
    },
    vcs_commit_changes: {
        input: z.object({ hash: z.string() }),
        result: z.array(VcsChange),
    },
    vcs_commit_diff: {
        input: z.object({ hash: z.string(), path: z.string() }),
        result: z.string(),
    },
} as const;
