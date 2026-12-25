<script setup lang="ts">
    import type { Alias } from "@animelist/packages-schema";
    import { LucidePlus, LucideX } from "@lucide/vue";
    import { aliasName } from "~/lib/schema";

    const { fields, push, update, remove } = useFieldArray<Alias>("aliases");
    const errors = useFormErrors();

    function langOf(alias: Alias) {
        if (typeof alias === "string") {
            return "";
        }

        return alias.lang;
    }

    function setName(index: number, current: Alias, name: string) {
        if (typeof current === "string") {
            update(index, name);
            return;
        }

        update(index, { ...current, name });
    }

    function setLang(index: number, current: Alias, lang: string) {
        const name = aliasName(current);
        if (!lang) {
            update(index, name);
            return;
        }

        update(index, { name, lang });
    }

    function hasError(index: number) {
        const prefix = `aliases[${index}]`;

        return Object.keys(errors.value).some((key) => key.startsWith(prefix));
    }
</script>

<template>
    <EntryFormGroup :title="$t('views.entry.id.form.sections.aliases')">
        <div class="flex flex-col gap-2 p-3">
            <div
                v-for="(field, index) in fields"
                :key="field.key"
                class="flex items-center gap-2"
            >
                <Input
                    class="min-w-0 flex-1"
                    :placeholder="$t('views.entry.id.form.fields.alias')"
                    :model-value="aliasName(field.value)"
                    :aria-invalid="hasError(index)"
                    @update:model-value="
                        (next) => setName(index, field.value, String(next))
                    "
                />
                <Input
                    class="w-20"
                    :placeholder="$t('views.entry.id.form.fields.alias_lang')"
                    :model-value="langOf(field.value)"
                    @update:model-value="
                        (next) => setLang(index, field.value, String(next))
                    "
                />
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-xs"
                    @click="remove(index)"
                >
                    <LucideX />
                </Button>
            </div>

            <Button
                type="button"
                variant="ghost"
                size="sm"
                class="w-full justify-start text-muted-foreground"
                @click="push('')"
            >
                <LucidePlus />
                {{ $t("views.entry.id.form.fields.add_alias") }}
            </Button>
        </div>
    </EntryFormGroup>
</template>
