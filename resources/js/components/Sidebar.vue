<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import {
    ArrowDownToLine,
    ArrowUpFromLine,
    BarChart3,
    Boxes,
    FolderTree,
    History,
    LayoutDashboard,
    LogOut,
    Package,
    User,
    X,
} from '@lucide/vue';
import type { Component } from 'vue';
import { computed } from 'vue';
import type { AppPageProps } from '@/types';

interface Props {
    open?: boolean;
}

interface NavItem {
    label: string;
    href: string | null;
    icon: Component;
    badge?: string;
}

defineProps<Props>();

const emit = defineEmits<{
    close: [];
}>();

const page = usePage<AppPageProps>();
const appName = computed(() => page.props.name || 'StockLite');
const authUser = computed(() => page.props.auth.user);
const currentUrl = computed(() => page.url);

const navItems: NavItem[] = [
    { label: 'Dashboard', href: '/', icon: LayoutDashboard },
    { label: 'Categories', href: '/categories', icon: FolderTree },
    { label: 'Products', href: '/products', icon: Boxes },
    { label: 'Stock In', href: '/stock-in', icon: ArrowDownToLine },
    { label: 'Stock Out', href: '/stock-out', icon: ArrowUpFromLine },
    { label: 'Stock History', href: '/stock-history', icon: History },
    { label: 'Reports', href: '/reports', icon: BarChart3 },
    { label: 'Profile', href: '/profile', icon: User },
];

function isActive(href: string | null): boolean {
    if (!href) return false;
    if (href === '/') return currentUrl.value === '/';
    return currentUrl.value.startsWith(href);
}
</script>

<template>
    <div v-if="open" class="fixed inset-0 z-30 bg-slate-900/30 backdrop-blur-[1px] lg:hidden" @click="emit('close')" />

    <aside
        :class="[
            'fixed inset-y-0 left-0 z-40 flex w-64 flex-col border-r border-slate-200 bg-white transition-transform duration-200 lg:static lg:translate-x-0',
            open ? 'translate-x-0' : '-translate-x-full',
        ]"
    >
        <div class="flex h-16 items-center justify-between border-b border-slate-200 px-5">
            <Link href="/" class="flex items-center gap-2.5 text-slate-900">
                <div class="flex size-8 items-center justify-center rounded-lg bg-blue-600 text-white shadow-xs">
                    <Package class="size-4" />
                </div>
                <div class="leading-tight">
                    <span class="block text-sm font-semibold tracking-tight">{{ appName }}</span>
                    <span class="block text-[11px] font-medium text-slate-500">Inventory System</span>
                </div>
            </Link>

            <button
                type="button"
                class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-700 lg:hidden"
                aria-label="Close navigation"
                @click="emit('close')"
            >
                <X class="size-4" />
            </button>
        </div>

        <nav class="flex-1 space-y-1 overflow-y-auto px-3 py-4" aria-label="Primary navigation">
            <template v-for="item in navItems" :key="item.label">
                <Link
                    v-if="item.href"
                    :href="item.href"
                    :class="[
                        'flex items-center justify-between rounded-lg px-3 py-2 text-sm font-medium transition',
                        isActive(item.href)
                            ? 'bg-blue-50 text-blue-700'
                            : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900',
                    ]"
                    @click="emit('close')"
                >
                    <span class="flex items-center gap-3">
                        <component :is="item.icon" class="size-4 shrink-0" />
                        <span>{{ item.label }}</span>
                    </span>
                </Link>

                <div
                    v-else
                    class="flex cursor-not-allowed items-center justify-between rounded-lg px-3 py-2 text-sm font-medium text-slate-400"
                    title="Available in upcoming phase"
                >
                    <span class="flex items-center gap-3">
                        <component :is="item.icon" class="size-4 shrink-0" />
                        <span>{{ item.label }}</span>
                    </span>
                    <span
                        v-if="item.badge"
                        class="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-medium text-slate-500"
                    >
                        {{ item.badge }}
                    </span>
                </div>
            </template>
        </nav>

        <div class="border-t border-slate-200 p-3">
            <div v-if="authUser" class="flex items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-2.5">
                <div class="min-w-0">
                    <p class="truncate text-xs font-semibold text-slate-800">{{ authUser.name }}</p>
                    <p class="truncate text-[11px] text-slate-500">{{ authUser.email }}</p>
                </div>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    title="Sign out"
                    aria-label="Sign out"
                    class="shrink-0 cursor-pointer rounded-md p-1.5 text-slate-500 transition hover:bg-rose-50 hover:text-rose-600"
                >
                    <LogOut class="size-4" />
                </Link>
            </div>
        </div>
    </aside>
</template>
