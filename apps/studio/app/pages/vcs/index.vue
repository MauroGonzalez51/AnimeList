<script setup lang="ts">
    definePageMeta({
        layout: "sidebar",
    });

    const vcs = useVcsManager();
    const view = ref<"changes" | "history">("changes");

    function variantFor(tab: typeof view.value) {
        if (view.value === tab) {
            return "default";
        }

        return "outline";
    }

    onMounted(() => {
        vcs.dispatch.refresh();
    });
</script>

<template>
    <TooltipProvider>
        <section
            class="mx-auto flex h-full w-full max-w-6xl flex-col gap-4 p-4"
        >
            <VcsNotice v-if="vcs.error" :error="vcs.error" />

            <template v-else>
                <VcsToolbar />

                <div class="flex gap-2">
                    <Button
                        size="sm"
                        :variant="variantFor('changes')"
                        @click="view = 'changes'"
                    >
                        {{ $t("views.vcs.tabs.changes") }}
                    </Button>
                    <Button
                        size="sm"
                        :variant="variantFor('history')"
                        @click="view = 'history'"
                    >
                        {{ $t("views.vcs.tabs.history") }}
                    </Button>
                </div>

                <VcsChanges v-if="view === 'changes'" />
                <VcsHistory v-else />
            </template>
        </section>
    </TooltipProvider>
</template>
