import {
    LucideArrowRightLeft,
    LucideBug,
    LucideFlaskConical,
    LucideFolderOpen,
    LucideGitBranch,
    LucideHouse,
    LucidePlus,
    LucideRefreshCw,
    LucideUnplug,
} from "@lucide/vue";
import { toast } from "vue-sonner";

export default function () {
    const { $localeRoute } = useNuxtApp();
    const { t } = useI18n();

    const config = useConfig();
    const manager = useStoreManager();
    const entryForm = useEntryForm();
    const vcs = useVcsManager();

    const hasStore = () => Boolean(config.state.value?.store_path);

    const SIDEBAR_CONFIG: Components.Sidebar.Group[] = [
        {
            items: [
                {
                    kind: "item",
                    actionKind: "navigation",
                    label: "layout.sidebar.home.label",
                    icon: LucideHouse,
                    to: () => $localeRoute({ name: "index" }),
                },
                {
                    kind: "item",
                    actionKind: "function",
                    label: "layout.sidebar.entry.create",
                    icon: LucidePlus,
                    action: () => entryForm.create(),
                    hidden: () => !hasStore(),
                },
                {
                    kind: "item",
                    actionKind: "navigation",
                    label: "layout.sidebar.migrate.label",
                    icon: LucideArrowRightLeft,
                    hidden: () => !hasStore(),
                    to: () => $localeRoute({ name: "migrate" }),
                },
                {
                    kind: "item",
                    actionKind: "navigation",
                    label: "layout.sidebar.vcs.label",
                    icon: LucideGitBranch,
                    hidden: () => !vcs.available,
                    to: () => $localeRoute({ name: "vcs" }),
                },
            ],
        },
        {
            items: [
                {
                    kind: "collapsible",
                    label: "layout.sidebar.debug.label",
                    icon: LucideBug,
                    hidden: () => !import.meta.dev,
                    collapsibleItems: [
                        {
                            label: "layout.sidebar.debug.items.test_page",
                            icon: LucideFlaskConical,
                            to: () => $localeRoute({ name: "test" }),
                        },
                    ],
                },
            ],
        },
    ];

    const SIDEBAR_FOOTER_CONFIG: Components.Sidebar.Group[] = [
        {
            items: [
                {
                    kind: "item",
                    actionKind: "function",
                    label: "layout.sidebar.store.select",
                    icon: LucideFolderOpen,
                    action: manager.dispatch.pick,
                },
                {
                    kind: "item",
                    actionKind: "function",
                    label: "layout.sidebar.store.remove",
                    icon: LucideUnplug,
                    action: manager.dispatch.clear,
                    hidden: () => !hasStore(),
                },
                {
                    kind: "item",
                    actionKind: "function",
                    label: "layout.sidebar.store.reload",
                    icon: LucideRefreshCw,
                    action: () => {
                        manager.dispatch
                            .reload()
                            .then(() =>
                                toast.success(t("actions.config.reload.title")),
                            );
                    },
                    hidden: () => !hasStore(),
                },
            ],
        },
    ];

    const sidebarContent = computed(() => SIDEBAR_CONFIG);
    const sidebarFooter = computed(() => SIDEBAR_FOOTER_CONFIG);

    return { sidebarContent, sidebarFooter };
}
