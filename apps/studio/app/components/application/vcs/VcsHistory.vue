<script setup lang="ts">
    import { LucideGitCommitHorizontal } from "@lucide/vue";

    const vcs = useVcsManager();

    const container = useTemplateRef<HTMLElement>("container");
    const sentinel = useTemplateRef<HTMLElement>("sentinel");

    useIntersectionObserver(
        sentinel,
        ([entry]) => {
            if (entry?.isIntersecting) {
                vcs.dispatch.loadMore();
            }
        },
        { root: container },
    );

    onMounted(() => {
        vcs.dispatch.reloadHistory();
    });

    function formatDate(value: string) {
        return new Date(value).toLocaleString();
    }
</script>

<template>
    <div class="grid min-h-0 flex-1 gap-4 md:grid-cols-[24rem_1fr]">
        <div ref="container" class="min-h-0 overflow-y-auto rounded-md border">
            <p
                v-if="!vcs.commits.length && !vcs.historyLoading"
                class="p-4 text-sm text-muted-foreground"
            >
                {{ $t("views.vcs.history.empty") }}
            </p>

            <div
                v-for="commit in vcs.commits"
                :key="commit.hash"
                class="flex cursor-pointer gap-2 border-b px-3 py-2 text-sm last:border-b-0 hover:bg-accent"
                :class="{
                    'bg-accent': vcs.selectedCommit?.hash === commit.hash,
                }"
                @click="vcs.dispatch.selectCommit(commit)"
            >
                <LucideGitCommitHorizontal
                    class="mt-0.5 size-4 shrink-0 text-muted-foreground"
                />
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <span class="truncate font-medium">
                        {{ commit.subject }}
                    </span>
                    <div class="flex flex-wrap gap-1">
                        <Badge
                            v-for="ref in commit.refs"
                            :key="`${ref.kind}-${ref.name}`"
                            :variant="ref.current ? 'default' : 'secondary'"
                        >
                            {{ ref.name }}
                        </Badge>
                    </div>
                    <span class="truncate text-xs text-muted-foreground">
                        {{ commit.short_hash }} · {{ commit.author }} ·
                        {{ formatDate(commit.date) }}
                    </span>
                </div>
            </div>

            <div ref="sentinel" class="flex h-8 items-center justify-center">
                <Spinner v-if="vcs.historyLoading" />
            </div>
        </div>

        <div class="flex min-h-0 min-w-0 flex-col gap-2">
            <p
                v-if="!vcs.selectedCommit"
                class="rounded-md border p-4 text-sm text-muted-foreground"
            >
                {{ $t("views.vcs.history.select_commit") }}
            </p>
            <template v-else>
                <div class="max-h-40 overflow-y-auto rounded-md border">
                    <div
                        v-for="file in vcs.commitFiles"
                        :key="file.path"
                        class="cursor-pointer truncate px-3 py-1 text-sm hover:bg-accent"
                        :class="{
                            'bg-accent': vcs.commitFilePath === file.path,
                        }"
                        :title="file.path"
                        @click="vcs.dispatch.selectCommitFile(file.path)"
                    >
                        {{ file.path }}
                    </div>
                </div>
                <div class="min-h-0 flex-1 overflow-auto rounded-md border">
                    <VcsDiff :text="vcs.commitDiff" />
                </div>
            </template>
        </div>
    </div>
</template>
