<script setup lang="ts">
    const props = defineProps<{ text: string }>();

    function lineClass(line: string) {
        if (line.startsWith("+++") || line.startsWith("---")) {
            return "text-muted-foreground";
        }

        if (line.startsWith("+")) {
            return "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300";
        }

        if (line.startsWith("-")) {
            return "bg-rose-500/15 text-rose-700 dark:text-rose-300";
        }

        if (line.startsWith("@@")) {
            return "text-sky-600 dark:text-sky-300";
        }

        return "";
    }

    const lines = computed(() => props.text.split("\n"));
</script>

<template>
    <p v-if="!text" class="p-4 text-sm text-muted-foreground">
        {{ $t("views.vcs.diff.empty") }}
    </p>
    <pre v-else class="min-w-max p-2 font-mono text-xs leading-5">
        <template
            v-for="(line, index) in lines"
            :key="index"
        >
            <span class="block px-2" :class="lineClass(line)">
                {{ line || " " }}
            </span>
        </template>
    </pre>
</template>
