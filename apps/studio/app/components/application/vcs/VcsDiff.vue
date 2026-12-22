<script setup lang="ts">
    import { parseDiff } from "@/lib/vcs";

    const props = defineProps<{ text: string }>();

    const lines = computed(() => parseDiff(props.text));
</script>

<template>
    <p v-if="!lines.length" class="p-4 text-sm text-muted-foreground">
        {{ $t("views.vcs.diff.empty") }}
    </p>
    <CodeBlock v-else size="sm" class="rounded-none border-0">
        <CodeBlockContent>
            <CodeBlockLine
                v-for="(line, index) in lines"
                :key="index"
                :variant="line.variant"
            >
                <span v-text="line.text" />
            </CodeBlockLine>
        </CodeBlockContent>
    </CodeBlock>
</template>
