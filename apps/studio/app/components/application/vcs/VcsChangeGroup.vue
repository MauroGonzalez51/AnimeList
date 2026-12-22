<script setup lang="ts">
    import type { VcsChangeValue } from "@/lib/tauri/vcs";
    import { LucideMinus, LucidePlus, LucideUndo2 } from "@lucide/vue";
    import { KIND_COLOR, KIND_LETTER } from "@/lib/vcs";

    const props = defineProps<{
        title: string;
        changes: VcsChangeValue[];
        staged: boolean;
    }>();

    const emit = defineEmits<{
        discard: [change: VcsChangeValue];
    }>();

    const vcs = useVcsManager();

    const toggleAllKey = computed(() => {
        if (props.staged) {
            return "views.vcs.changes.unstage_all";
        }

        return "views.vcs.changes.stage_all";
    });

    const toggleOneKey = computed(() => {
        if (props.staged) {
            return "views.vcs.changes.unstage";
        }

        return "views.vcs.changes.stage";
    });

    function isSelected(change: VcsChangeValue) {
        const current = vcs.selection;
        if (!current || current.path !== change.path) {
            return false;
        }

        return (current.scope === "staged") === props.staged;
    }

    function toggleAll() {
        if (props.staged) {
            vcs.dispatch.unstage(props.changes);
            return;
        }

        vcs.dispatch.stage(props.changes);
    }

    function toggleOne(change: VcsChangeValue) {
        if (props.staged) {
            vcs.dispatch.unstage([change]);
            return;
        }

        vcs.dispatch.stage([change]);
    }
</script>

<template>
    <div v-if="changes.length" class="flex flex-col">
        <div class="flex items-center justify-between px-2 py-1">
            <span class="text-xs font-semibold uppercase text-muted-foreground">
                {{ title }} ({{ changes.length }})
            </span>
            <Tooltip>
                <TooltipTrigger as-child>
                    <Button variant="ghost" size="icon-xs" @click="toggleAll">
                        <LucideMinus v-if="staged" />
                        <LucidePlus v-else />
                    </Button>
                </TooltipTrigger>

                <TooltipContent>{{ $t(toggleAllKey) }}</TooltipContent>
            </Tooltip>
        </div>

        <div
            v-for="change in changes"
            :key="`${staged}-${change.path}`"
            class="group flex cursor-pointer items-baseline gap-2 rounded-md px-2 py-1 text-sm hover:bg-accent"
            :class="{ 'bg-accent': isSelected(change) }"
            :title="change.path"
            @click="vcs.dispatch.select(change, staged)"
        >
            <span
                class="w-4 shrink-0 text-center font-mono text-xs font-semibold"
                :class="KIND_COLOR[change.kind]"
            >
                {{ KIND_LETTER[change.kind] }}
            </span>
            <span class="min-w-0 flex-1 truncate leading-5">
                {{ change.path }}
            </span>

            <div
                class="-my-0.5 flex shrink-0 gap-1 self-center opacity-0 group-hover:opacity-100"
            >
                <Tooltip v-if="!staged">
                    <TooltipTrigger as-child>
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            @click.stop="emit('discard', change)"
                        >
                            <LucideUndo2 />
                        </Button>
                    </TooltipTrigger>

                    <TooltipContent>
                        {{
                            $t("views.vcs.changes.discard")
                        }}
                    </TooltipContent>
                </Tooltip>
                <Tooltip>
                    <TooltipTrigger as-child>
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            @click.stop="toggleOne(change)"
                        >
                            <LucideMinus v-if="staged" />
                            <LucidePlus v-else />
                        </Button>
                    </TooltipTrigger>

                    <TooltipContent>{{ $t(toggleOneKey) }}</TooltipContent>
                </Tooltip>
            </div>
        </div>
    </div>
</template>
