<script setup lang="ts">
    import {
        LucideArrowDown,
        LucideArrowUp,
        LucideGitBranch,
        LucideRefreshCw,
    } from "@lucide/vue";

    const vcs = useVcsManager();
</script>

<template>
    <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex min-w-0 items-center gap-2 text-sm">
            <LucideGitBranch class="size-4 shrink-0" />
            <span class="truncate font-medium">
                {{ vcs.status?.branch ?? $t("views.vcs.branch.detached") }}
            </span>
            <span
                v-if="vcs.status?.upstream"
                class="truncate text-xs text-muted-foreground"
            >
                {{ vcs.status.upstream }}
                <template v-if="vcs.status.ahead">
                    ↑{{ vcs.status.ahead }}
                </template>
                <template v-if="vcs.status.behind">
                    ↓{{ vcs.status.behind }}
                </template>
            </span>
        </div>

        <div class="flex items-center gap-2">
            <Button
                variant="outline"
                size="sm"
                :disabled="vcs.busy"
                @click="vcs.dispatch.pull"
            >
                <Spinner v-if="vcs.busy" />
                <LucideArrowDown v-else />
                {{ $t("views.vcs.toolbar.pull") }}
            </Button>
            <Button
                variant="outline"
                size="sm"
                :disabled="vcs.busy"
                @click="vcs.dispatch.push"
            >
                <Spinner v-if="vcs.busy" />
                <LucideArrowUp v-else />
                {{ $t("views.vcs.toolbar.push") }}
            </Button>
            <Tooltip>
                <TooltipTrigger as-child>
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        @click="vcs.dispatch.refresh"
                    >
                        <LucideRefreshCw />
                    </Button>
                </TooltipTrigger>

                <TooltipContent>
                    {{
                        $t("views.vcs.toolbar.refresh")
                    }}
                </TooltipContent>
            </Tooltip>
        </div>
    </div>
</template>
