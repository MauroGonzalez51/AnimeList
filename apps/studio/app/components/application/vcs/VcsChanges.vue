<script setup lang="ts">
    import type { VcsChangeValue } from "@/lib/tauri/vcs";

    const vcs = useVcsManager();

    const pendingDiscard = ref<VcsChangeValue | null>(null);
    const dialogOpen = computed(() => pendingDiscard.value !== null);

    const canCommit = computed(
        () =>
            !vcs.busy &&
            Boolean(vcs.status?.staged.length) &&
            vcs.message.trim().length > 0,
    );
    const isClean = computed(
        () => !vcs.status?.staged.length && !vcs.status?.unstaged.length,
    );

    function onDialogChange(open: boolean) {
        if (!open) {
            pendingDiscard.value = null;
        }
    }

    function confirmDiscard() {
        const change = pendingDiscard.value;
        pendingDiscard.value = null;
        if (change) {
            vcs.dispatch.discard(change);
        }
    }
</script>

<template>
    <div class="grid min-h-0 flex-1 gap-4 md:grid-cols-[20rem_1fr]">
        <div class="flex min-h-0 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <Textarea
                    v-model="vcs.message"
                    :placeholder="$t('views.vcs.changes.commit_placeholder')"
                    class="min-h-20"
                />
                <Button :disabled="!canCommit" @click="vcs.dispatch.commit">
                    {{ $t("views.vcs.changes.commit") }}
                </Button>
            </div>

            <ScrollArea class="min-h-0 flex-1 rounded-md border">
                <p v-if="isClean" class="p-4 text-sm text-muted-foreground">
                    {{ $t("views.vcs.changes.empty") }}
                </p>
                <VcsChangeGroup
                    :title="$t('views.vcs.changes.staged')"
                    :changes="vcs.status?.staged ?? []"
                    :staged="true"
                    @discard="pendingDiscard = $event"
                />
                <VcsChangeGroup
                    :title="$t('views.vcs.changes.unstaged')"
                    :changes="vcs.status?.unstaged ?? []"
                    :staged="false"
                    @discard="pendingDiscard = $event"
                />
            </ScrollArea>
        </div>

        <div class="min-h-0 min-w-0 overflow-auto rounded-md border">
            <p v-if="!vcs.selection" class="p-4 text-sm text-muted-foreground">
                {{ $t("views.vcs.changes.select_file") }}
            </p>
            <VcsDiff v-else :text="vcs.diff" />
        </div>
    </div>

    <AlertDialog :open="dialogOpen" @update:open="onDialogChange">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>
                    {{ $t("views.vcs.discard.title") }}
                </AlertDialogTitle>
                <AlertDialogDescription>
                    {{
                        $t("views.vcs.discard.description", {
                            path: pendingDiscard?.path ?? "",
                        })
                    }}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>
                    {{ $t("views.vcs.discard.cancel") }}
                </AlertDialogCancel>
                <AlertDialogAction @click="confirmDiscard">
                    {{ $t("views.vcs.discard.confirm") }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
