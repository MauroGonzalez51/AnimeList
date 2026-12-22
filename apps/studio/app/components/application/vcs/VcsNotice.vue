<script setup lang="ts">
    import type { VcsErrorValue } from "@/lib/tauri/vcs";
    import { LucideGitBranch, LucideTriangleAlert } from "@lucide/vue";

    const props = defineProps<{ error: VcsErrorValue }>();
    const vcs = useVcsManager();

    const known = computed(
        () =>
            props.error.kind === "git_missing" ||
            props.error.kind === "not_a_repository" ||
            props.error.kind === "disabled",
    );
</script>

<template>
    <Empty class="border">
        <EmptyHeader>
            <EmptyMedia variant="icon">
                <LucideGitBranch v-if="known" />
                <LucideTriangleAlert v-else />
            </EmptyMedia>
            <EmptyTitle>
                <template v-if="known">
                    {{ $t(`views.vcs.notices.${error.kind}.title`) }}
                </template>
                <template v-else>
                    {{ $t("views.vcs.notices.failed.title") }}
                </template>
            </EmptyTitle>
            <EmptyDescription>
                <template v-if="known">
                    {{ $t(`views.vcs.notices.${error.kind}.description`) }}
                </template>
                <template v-else-if="error.kind === 'failed'">
                    {{ error.message }}
                </template>
            </EmptyDescription>
        </EmptyHeader>
        <Button variant="outline" @click="vcs.dispatch.refresh">
            {{ $t("views.vcs.toolbar.refresh") }}
        </Button>
    </Empty>
</template>
