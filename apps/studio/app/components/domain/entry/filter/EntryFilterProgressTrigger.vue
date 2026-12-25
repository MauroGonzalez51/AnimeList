<script setup lang="ts">
    import type { HTMLAttributes } from "vue";
    import type { EntryProgress } from "@/lib/store";
    import { PROGRESS_LABELS } from "@/lib/store";
    import { cn } from "@/lib/utils";

    interface Props {
        progress: EntryProgress[] | undefined;
        class?: HTMLAttributes["class"];
    }

    const props = defineProps<Props>();
</script>

<template>
    <Button
        variant="outline"
        :class="
            cn(
                'cursor-pointer',
                !progress?.length && 'text-muted-foreground',
                props.class,
            )
        "
    >
        <LucideListChecks />
        <VLet
            v-slot="{ label }"
            :vars="{
                label: PROGRESS_LABELS[progress?.[0] ?? 'completed'],
            }"
        >
            <i18n-t
                keypath="domain.entry.progress.placeholder"
                :plural="progress?.length ?? 0"
                tag="span"
            >
                <template #progress>
                    {{ $t(label) }}
                </template>
                <template #count>
                    <span class="text-muted-foreground">
                        {{ progress?.length }}
                    </span>
                </template>
            </i18n-t>
        </VLet>
    </Button>
</template>
