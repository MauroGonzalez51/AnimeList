<script setup lang="ts">
    interface Props {
        count: number;
        open: boolean;
    }

    defineProps<Props>();
</script>

<template>
    <Button variant="outline" class="cursor-pointer">
        <LucideSlidersHorizontal />
        {{ $t("domain.entry.filter.advanced") }}
        <Badge v-if="count" variant="secondary">
            {{ count }}
        </Badge>
        <LucideChevronDown
            class="transition-transform" :class="[open && 'rotate-180']"
        />
    </Button>
</template>
