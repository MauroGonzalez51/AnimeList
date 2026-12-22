import type {
    VcsChangeValue,
    VcsCommitValue,
    VcsDiffScopeValue,
    VcsErrorValue,
    VcsStatusValue,
} from "@/lib/tauri/vcs";
import { toast } from "vue-sonner";
import { tauri } from "@/lib/tauri";
import { VcsError } from "@/lib/tauri/vcs";

const PAGE_SIZE = 50;

interface Selection {
    scope: VcsDiffScopeValue;
    path: string;
}

function parseError(value: unknown): VcsErrorValue {
    const parsed = VcsError.safeParse(value);
    if (parsed.success) {
        return parsed.data;
    }

    return { kind: "failed", message: String(value) };
}

function scopeOf(change: VcsChangeValue, staged: boolean): VcsDiffScopeValue {
    if (staged) {
        return "staged";
    }
    if (change.kind === "untracked") {
        return "untracked";
    }

    return "unstaged";
}

function groupFor(next: VcsStatusValue, scope: VcsDiffScopeValue) {
    if (scope === "staged") {
        return next.staged;
    }

    return next.unstaged;
}

function pathsOf(changes: VcsChangeValue[]) {
    return changes.flatMap((change) => {
        if (change.original_path) {
            return [change.path, change.original_path];
        }

        return [change.path];
    });
}

export const useVcsManager = defineStore(NuxtKeys.Stores.VcsManager, () => {
    const {
        $logger,
        $i18n: { t },
    } = useNuxtApp();

    const config = useConfig();

    const available = ref(false);
    const status = shallowRef<VcsStatusValue | null>(null);
    const error = ref<VcsErrorValue | null>(null);
    const busy = ref(false);
    const message = ref("");

    const selection = ref<Selection | null>(null);
    const diff = ref("");

    const commits = shallowRef<VcsCommitValue[]>([]);
    const hasMore = ref(true);
    const historyLoading = ref(false);
    const selectedCommit = ref<VcsCommitValue | null>(null);
    const commitFiles = shallowRef<VcsChangeValue[]>([]);
    const commitFilePath = ref<string | null>(null);
    const commitDiff = ref("");

    let availableToken = 0;
    let diffToken = 0;
    let historyToken = 0;
    let commitToken = 0;

    async function checkAvailable() {
        const token = ++availableToken;
        if (!config.state.value?.vcs.enabled) {
            available.value = false;
            return;
        }

        try {
            const next = await tauri.call("vcs_available");
            if (token === availableToken) {
                available.value = next;
            }
        } catch (failure: unknown) {
            $logger.error(failure);
            if (token === availableToken) {
                available.value = false;
            }
        }
    }

    watch(
        () => [
            config.state.value?.store_path,
            config.state.value?.vcs.enabled,
            config.state.value?.vcs.provider,
        ],
        checkAvailable,
        { immediate: true },
    );

    function errorMessage(value: VcsErrorValue) {
        if (value.kind === "failed") {
            return value.message;
        }

        return t(`views.vcs.errors.${value.kind}`);
    }

    function report(title: string, value: unknown) {
        $logger.error(value);
        toast.error(title, { description: errorMessage(parseError(value)) });
    }

    async function run<T>(action: () => Promise<T>, title: string) {
        busy.value = true;
        try {
            return await action();
        } catch (failure: unknown) {
            report(title, failure);
            return undefined;
        } finally {
            busy.value = false;
        }
    }

    async function loadDiff() {
        const current = selection.value;
        const token = ++diffToken;
        if (!current) {
            diff.value = "";
            return;
        }

        try {
            const text = await tauri.call("vcs_diff", current);
            if (token === diffToken) {
                diff.value = text;
            }
        } catch (failure: unknown) {
            if (token === diffToken) {
                diff.value = "";
            }
            report(t("views.vcs.errors.diff"), failure);
        }
    }

    function selectionStillValid(next: VcsStatusValue) {
        const current = selection.value;
        if (!current) {
            return false;
        }

        return groupFor(next, current.scope).some(
            (change) =>
                change.path === current.path &&
                scopeOf(change, current.scope === "staged") === current.scope,
        );
    }

    async function refresh() {
        try {
            const next = await tauri.call("vcs_status");
            status.value = next;
            error.value = null;

            if (!selectionStillValid(next)) {
                selection.value = null;
            }
            await loadDiff();
        } catch (failure: unknown) {
            $logger.error(failure);
            status.value = null;
            selection.value = null;
            diff.value = "";
            error.value = parseError(failure);
        }
    }

    async function select(change: VcsChangeValue, staged: boolean) {
        selection.value = { scope: scopeOf(change, staged), path: change.path };
        await loadDiff();
    }

    async function stage(changes: VcsChangeValue[]) {
        const paths = pathsOf(changes);
        if (!paths.length) {
            return;
        }

        await run(
            () => tauri.call("vcs_stage", { paths }),
            t("views.vcs.errors.stage"),
        );
        await refresh();
    }

    async function unstage(changes: VcsChangeValue[]) {
        const paths = pathsOf(changes);
        if (!paths.length) {
            return;
        }

        await run(
            () => tauri.call("vcs_unstage", { paths }),
            t("views.vcs.errors.unstage"),
        );
        await refresh();
    }

    async function discard(change: VcsChangeValue) {
        await run(
            () => tauri.call("vcs_discard", { change }),
            t("views.vcs.errors.discard"),
        );
        await refresh();
    }

    async function loadMore() {
        if (historyLoading.value || !hasMore.value) {
            return;
        }

        const token = historyToken;
        historyLoading.value = true;
        try {
            const page = await tauri.call("vcs_log", {
                skip: commits.value.length,
                limit: PAGE_SIZE,
            });
            if (token !== historyToken) {
                return;
            }

            commits.value = [...commits.value, ...page];
            hasMore.value = page.length === PAGE_SIZE;
        } catch (failure: unknown) {
            if (token === historyToken) {
                hasMore.value = false;
            }
            report(t("views.vcs.errors.history"), failure);
        } finally {
            if (token === historyToken) {
                historyLoading.value = false;
            }
        }
    }

    async function reloadHistory() {
        historyToken++;
        commitToken++;
        commits.value = [];
        hasMore.value = true;
        historyLoading.value = false;
        selectedCommit.value = null;
        commitFiles.value = [];
        commitFilePath.value = null;
        commitDiff.value = "";

        await loadMore();
    }

    async function selectCommitFile(path: string) {
        const commit = selectedCommit.value;
        if (!commit) {
            return;
        }

        const token = ++commitToken;
        commitFilePath.value = path;
        try {
            const text = await tauri.call("vcs_commit_diff", {
                hash: commit.hash,
                path,
            });
            if (token === commitToken) {
                commitDiff.value = text;
            }
        } catch (failure: unknown) {
            if (token === commitToken) {
                commitDiff.value = "";
            }
            report(t("views.vcs.errors.diff"), failure);
        }
    }

    async function selectCommit(commit: VcsCommitValue) {
        const token = ++commitToken;
        selectedCommit.value = commit;
        commitFiles.value = [];
        commitFilePath.value = null;
        commitDiff.value = "";

        try {
            const files = await tauri.call("vcs_commit_changes", {
                hash: commit.hash,
            });
            if (token !== commitToken) {
                return;
            }

            commitFiles.value = files;
            const first = files[0];
            if (first) {
                await selectCommitFile(first.path);
            }
        } catch (failure: unknown) {
            report(t("views.vcs.errors.history"), failure);
        }
    }

    async function commit() {
        const text = message.value.trim();
        const done = await run(
            () => tauri.call("vcs_commit", { message: text }),
            t("views.vcs.errors.commit"),
        );
        if (done === undefined) {
            return;
        }

        message.value = "";
        toast.success(t("views.vcs.success.commit"));
        await refresh();
        await reloadHistory();
    }

    async function push() {
        const done = await run(
            () => tauri.call("vcs_push"),
            t("views.vcs.errors.push"),
        );
        if (done === undefined) {
            return;
        }

        toast.success(t("views.vcs.success.push"));
        await refresh();
        await reloadHistory();
    }

    async function pull() {
        const done = await run(
            () => tauri.call("vcs_pull"),
            t("views.vcs.errors.pull"),
        );
        if (done === undefined) {
            return;
        }

        toast.success(t("views.vcs.success.pull"));
        await refresh();
        await reloadHistory();
    }

    return {
        available,
        status,
        error,
        busy,
        message,
        selection,
        diff,
        commits,
        hasMore,
        historyLoading,
        selectedCommit,
        commitFiles,
        commitFilePath,
        commitDiff,
        dispatch: {
            refresh,
            select,
            stage,
            unstage,
            discard,
            commit,
            push,
            pull,
            loadMore,
            reloadHistory,
            selectCommit,
            selectCommitFile,
        },
    };
});
