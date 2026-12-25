<script setup lang="ts">
    import type { EntryProgress } from "@/lib/store";
    import { PROGRESS_LABELS, PROGRESSES } from "@/lib/store";

    const model = defineModel<EntryProgress[]>({
        default: () => [],
    });

    function toggle(progress: EntryProgress, checked: boolean) {
        const others = model.value.filter((item) => item !== progress);

        if (checked) {
            model.value = [...others, progress];
            return;
        }

        model.value = others;
    }
</script>

<template>
    <div class="grid grid-cols-2 sm:grid-cols-3">
        <template v-for="option in PROGRESSES" :key="option">
            <Label
                class="flex items-center space-x-1 rounded-md px-2 py-1 text-sm font-medium transition-colors hover:bg-accent hover:text-accent-foreground cursor-pointer select-none"
            >
                <Checkbox
                    :default-value="model.includes(option)"
                    @update:model-value="
                        (checked) => toggle(option, checked === true)
                    "
                />
                <TranslatedMessage :keypath="PROGRESS_LABELS[option]" />
            </Label>
        </template>
    </div>
</template>
