<script setup lang="ts">
    import type { StatusFilter } from "@/components/domain/entry/filter/status";
    import type { Layout } from "@/components/domain/entry/layout";
    import { z } from "zod";
    import { matchesName } from "@/components/domain/entry/filter/name";
    import { matchesProgress } from "@/components/domain/entry/filter/progress";
    import {
        getStatusChips,
        matchesStatus,
        StatusFilterSchema,
    } from "@/components/domain/entry/filter/status";
    import { LayoutSchema } from "@/components/domain/entry/layout";
    import { KINDS_SCHEMA, PROGRESS_SCHEMA } from "@/lib/store";
    import { flatToArray } from "~/lib/schema";

    definePageMeta({
        layout: "sidebar",
    });

    const page = useRouteQuery("page", "1", { transform: Number });
    const manager = useStoreManager();
    const { entries } = storeToRefs(manager);

    const byId = computed(
        () => new Map((entries.value ?? []).map((entry) => [entry.id, entry])),
    );

    function advancedCount(model: { progress?: unknown[]; status?: StatusFilter }) {
        return (
            (model.progress?.length ?? 0) +
            getStatusChips(model.status ?? {}).length
        );
    }

    const config = useConfig();
</script>

<template>
    <FiltersController
        v-slot="{ model, dispatch, debounced, filtered, loading }"
        class="flex flex-col gap-4"
        :fields="{
            name: {
                schema: z.string().optional(),
                sync: true,
                predicate: ({ item, value }) => matchesName(item, value, byId),
            },
            kind: {
                schema: flatToArray(z.array(KINDS_SCHEMA).optional()),
                sync: true,
                predicate: ({ item, value }) => value?.includes(item.kind),
            },
            progress: {
                schema: flatToArray(z.array(PROGRESS_SCHEMA).optional()),
                sync: true,
                predicate: ({ item, value }) => matchesProgress(item, value),
            },
            status: {
                schema: StatusFilterSchema,
                sync: true,
                initialValue: {},
                predicate: ({ item, value }) => matchesStatus(item, value),
            },
            allEntries: {
                schema: z.stringbool(),
                sync: true,
                initialValue: false,
                predicate: ({ item, value }) => value || !item._parentId,
            },
            layout: {
                schema: LayoutSchema,
                sync: true,
                initialValue: 'grid',
            },
        }"
        :items="entries"
    >
        <section class="flex min-h-0 min-w-0 flex-1 flex-col">
            <div
                class="mx-auto flex min-h-0 w-full max-w-6xl flex-1 flex-col space-y-4"
            >
                <div class="max-w-xl space-y-2">
                    <p
                        class="text-xs font-semibold tracking-[0.2em] text-muted-foreground uppercase"
                    >
                        {{ $t("views.home.banner.your_library") }}
                    </p>
                    <p
                        v-if="(filtered?.length ?? 0) > 0"
                        class="text-sm leading-relaxed text-muted-foreground"
                    >
                        {{
                            $t("views.home.banner.n_entries", {
                                count: filtered?.length ?? 0,
                            })
                        }}
                    </p>
                </div>
                <DebugBlock :content="{ model, debounced }" />
                <Collapsible
                    v-slot="{ open }"
                    :default-open="advancedCount(model) > 0"
                    class="space-y-2"
                >
                    <div class="flex flex-wrap items-end gap-2">
                        <FiltersGroup
                            class="min-w-0 flex-1 items-end md:grid md:grid-cols-[minmax(0,1fr)_16rem_auto]"
                            :keys="['name', 'kind', 'allEntries']"
                        >
                            <template #name>
                                <Field class="w-full min-w-0">
                                    <FieldLabel>
                                        {{ $t("domain.entry.label.name") }}
                                    </FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput
                                            :default-value="model.name"
                                            @update:model-value="
                                                (value: unknown) => {
                                                    if (!value) {
                                                        dispatch.reset('name');
                                                        return;
                                                    }

                                                    dispatch.set('name', String(value));
                                                }
                                            "
                                        />

                                        <InputGroupAddon align="inline-start">
                                            <LucideBook />
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                            </template>
                            <template #kind>
                                <Popover>
                                    <PopoverTrigger as-child>
                                        <EntryFilterKindTrigger :kind="model.kind" />
                                    </PopoverTrigger>
                                    <PopoverContent align="start" class="w-auto p-3">
                                        <EntryFilterKindCheckboxGrid
                                            :model-value="model.kind"
                                            @update:model-value="
                                                (value) => dispatch.set('kind', value)
                                            "
                                        />
                                    </PopoverContent>
                                </Popover>
                            </template>
                            <template #allEntries>
                                <EntryFilterShowAll
                                    :model-value="model.allEntries"
                                    @update:model-value="
                                        (value) => dispatch.set('allEntries', value)
                                    "
                                />
                            </template>
                        </FiltersGroup>
                        <CollapsibleTrigger as-child>
                            <EntryFilterAdvancedTrigger
                                :count="advancedCount(model)"
                                :open="open"
                            />
                        </CollapsibleTrigger>
                        <EntryLayoutToggle
                            :default-value="model.layout"
                            @update:model-value="
                                (layout) => {
                                    $logger.warn(layout);
                                    dispatch.set('layout', layout as Layout);
                                }
                            "
                        />
                    </div>
                    <CollapsibleContent>
                        <FiltersGroup
                            class="items-end pt-2"
                            :keys="['progress', 'status']"
                        >
                            <template #progress>
                                <Popover>
                                    <PopoverTrigger as-child>
                                        <EntryFilterProgressTrigger
                                            :progress="model.progress"
                                        />
                                    </PopoverTrigger>
                                    <PopoverContent align="start" class="w-auto p-3">
                                        <EntryFilterProgressCheckboxGrid
                                            :model-value="model.progress"
                                            @update:model-value="
                                                (value) =>
                                                    dispatch.set('progress', value)
                                            "
                                        />
                                    </PopoverContent>
                                </Popover>
                            </template>
                            <template #status>
                                <Popover>
                                    <PopoverTrigger as-child>
                                        <EntryFilterStatusTrigger
                                            :count="
                                                getStatusChips(model.status ?? {})
                                                    .length
                                            "
                                        />
                                    </PopoverTrigger>
                                    <PopoverContent align="start" class="w-80 p-3">
                                        <EntryFilterStatusContent
                                            :model-value="model.status ?? {}"
                                            @update:model-value="
                                                (value) => dispatch.set('status', value)
                                            "
                                        />
                                    </PopoverContent>
                                </Popover>
                            </template>
                        </FiltersGroup>
                    </CollapsibleContent>
                </Collapsible>

                <EntryFilterStatusChips
                    :model-value="model.status ?? {}"
                    @update:model-value="
                        (value) => dispatch.set('status', value)
                    "
                />

                <PaginationClientSide
                    v-model:page="page"
                    :items="filtered"
                    :loading="loading"
                    index="id"
                    :page-size="15"
                    loading-method="multiple"
                    class="grid w-full min-w-0 grid-cols-3 gap-4"
                >
                    <template #empty>
                        <StoreEmptySelected
                            v-if="config.state.value?.store_path"
                        />
                        <StoreNoSelected v-else />
                    </template>

                    <template
                        v-if="model.layout === 'bento'"
                        #items="{ items: pageItems }"
                    >
                        <EntryBento :entries="pageItems" />
                    </template>

                    <template v-if="model.layout === 'grid'" #item="{ $item }">
                        <EntryTile :entry="$item" />
                    </template>

                    <template #loading>
                        <SkeletonsEntryTile class="min-w-0" />
                    </template>
                </PaginationClientSide>
            </div>
        </section>
    </FiltersController>
</template>
