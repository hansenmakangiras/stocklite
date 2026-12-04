<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { AlertTriangle, ArrowDownToLine, ArrowRight, ArrowUpFromLine, Boxes, FolderTree, Layers } from '@lucide/vue';
import { computed } from 'vue';
import StatCard from '@/components/StatCard.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { AppPageProps, DashboardStats, LowStockProductItem, RecentMovementItem } from '@/types';

interface Props {
    stats: DashboardStats;
    recent_stock_in: RecentMovementItem[];
    recent_stock_out: RecentMovementItem[];
    low_stock_products: LowStockProductItem[];
}

const props = defineProps<Props>();

const page = usePage<AppPageProps>();
const authUser = computed(() => page.props.auth.user);

function formatDateTime(value: string): string {
    const parsed = new Date(value);
    if (Number.isNaN(parsed.getTime())) return value;
    return parsed.toLocaleString('en-US', {
        month: 'short',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
    });
}
</script>

<template>
    <AppLayout title="Dashboard" :subtitle="`Live inventory overview for ${authUser?.name ?? 'User'}`">
        <template #actions>
            <div class="flex items-center gap-2">
                <Link
                    href="/stock-in"
                    class="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-emerald-700"
                >
                    <ArrowDownToLine class="size-3.5" />
                    <span>Stock In</span>
                </Link>
                <Link
                    href="/stock-out"
                    class="inline-flex items-center gap-1.5 rounded-lg bg-rose-600 px-3 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-rose-700"
                >
                    <ArrowUpFromLine class="size-3.5" />
                    <span>Stock Out</span>
                </Link>
            </div>
        </template>

        <div class="space-y-6">
            <section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <StatCard
                    title="Total Products"
                    :value="props.stats.total_products"
                    :hint="`${props.stats.active_products} active SKUs in catalog`"
                    tone="blue"
                >
                    <template #icon>
                        <Boxes class="size-5" />
                    </template>
                </StatCard>

                <StatCard
                    title="Categories"
                    :value="props.stats.total_categories"
                    hint="Organized product groups"
                    tone="neutral"
                >
                    <template #icon>
                        <FolderTree class="size-5" />
                    </template>
                </StatCard>

                <StatCard
                    title="Total Stock Units"
                    :value="props.stats.total_stock_units"
                    hint="Combined current inventory units"
                    tone="emerald"
                >
                    <template #icon>
                        <Layers class="size-5" />
                    </template>
                </StatCard>

                <StatCard
                    title="Low Stock Items"
                    :value="props.stats.low_stock_count"
                    hint="current_stock <= minimum_stock"
                    tone="amber"
                >
                    <template #icon>
                        <AlertTriangle class="size-5" />
                    </template>
                </StatCard>
            </section>

            <section
                v-if="props.low_stock_products.length > 0"
                class="rounded-xl border border-amber-200 bg-white shadow-2xs"
            >
                <div
                    class="flex flex-col gap-2 border-b border-amber-100 bg-amber-50/60 px-5 py-3.5 sm:flex-row sm:items-center sm:justify-between"
                >
                    <div class="flex items-center gap-2">
                        <AlertTriangle class="size-4 text-amber-600" />
                        <h2 class="text-sm font-semibold text-slate-900">Low Stock Watchlist</h2>
                        <StatusBadge :label="`${props.stats.low_stock_count} attention needed`" tone="warning" />
                    </div>
                    <Link
                        href="/reports?report=low_stock"
                        class="inline-flex items-center gap-1 text-xs font-semibold text-amber-800 hover:text-amber-950"
                    >
                        <span>View Low Stock Report</span>
                        <ArrowRight class="size-3.5" />
                    </Link>
                </div>

                <div class="divide-y divide-slate-100">
                    <div
                        v-for="item in props.low_stock_products"
                        :key="item.id"
                        class="flex flex-col gap-2 px-5 py-3 sm:flex-row sm:items-center sm:justify-between"
                    >
                        <div class="min-w-0">
                            <p class="truncate text-sm font-medium text-slate-900">{{ item.name }}</p>
                            <p class="text-xs text-slate-500">
                                <span class="font-mono font-semibold text-slate-700">{{ item.sku }}</span>
                                · {{ item.category_name }}
                            </p>
                        </div>
                        <div class="flex items-center gap-3 text-xs tabular-nums">
                            <span class="font-semibold text-amber-700">
                                {{ item.current_stock }} / {{ item.minimum_stock }} {{ item.unit }}
                            </span>
                            <Link
                                href="/stock-in"
                                class="rounded-md border border-slate-200 bg-white px-2.5 py-1 font-medium text-slate-700 transition hover:bg-slate-50"
                            >
                                Restock
                            </Link>
                        </div>
                    </div>
                </div>
            </section>

            <section class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                <div class="rounded-xl border border-slate-200 bg-white shadow-2xs">
                    <div class="flex items-center justify-between border-b border-slate-100 px-5 py-3.5">
                        <div class="flex items-center gap-2">
                            <ArrowDownToLine class="size-4 text-emerald-600" />
                            <h3 class="text-sm font-semibold text-slate-900">Recent Stock In</h3>
                        </div>
                        <Link
                            href="/stock-history?movement_type=in"
                            class="inline-flex items-center gap-1 text-xs font-medium text-blue-600 hover:text-blue-700"
                        >
                            <span>View all</span>
                            <ArrowRight class="size-3.5" />
                        </Link>
                    </div>

                    <div v-if="props.recent_stock_in.length === 0" class="px-5 py-10 text-center">
                        <p class="text-sm font-medium text-slate-600">No incoming stock records yet</p>
                        <p class="mt-1 text-xs text-slate-400">
                            Record incoming inventory from the Stock In menu to populate this feed.
                        </p>
                    </div>

                    <div v-else class="divide-y divide-slate-100">
                        <div
                            v-for="movement in props.recent_stock_in"
                            :key="movement.id"
                            class="flex items-center justify-between gap-3 px-5 py-3"
                        >
                            <div class="min-w-0">
                                <p class="truncate text-sm font-medium text-slate-900">{{ movement.product_name }}</p>
                                <p class="truncate text-xs text-slate-500">
                                    <span class="font-mono">{{ movement.product_sku }}</span>
                                    · {{ movement.created_by_name }} · {{ formatDateTime(movement.created_at) }}
                                </p>
                            </div>
                            <div class="shrink-0 text-right">
                                <StatusBadge :label="`+${movement.quantity} ${movement.product_unit}`" tone="success" />
                                <p class="mt-1 font-mono text-[11px] text-slate-500 tabular-nums">
                                    {{ movement.stock_before }} → {{ movement.stock_after }}
                                </p>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="rounded-xl border border-slate-200 bg-white shadow-2xs">
                    <div class="flex items-center justify-between border-b border-slate-100 px-5 py-3.5">
                        <div class="flex items-center gap-2">
                            <ArrowUpFromLine class="size-4 text-rose-600" />
                            <h3 class="text-sm font-semibold text-slate-900">Recent Stock Out</h3>
                        </div>
                        <Link
                            href="/stock-history?movement_type=out"
                            class="inline-flex items-center gap-1 text-xs font-medium text-blue-600 hover:text-blue-700"
                        >
                            <span>View all</span>
                            <ArrowRight class="size-3.5" />
                        </Link>
                    </div>

                    <div v-if="props.recent_stock_out.length === 0" class="px-5 py-10 text-center">
                        <p class="text-sm font-medium text-slate-600">No outgoing stock records yet</p>
                        <p class="mt-1 text-xs text-slate-400">
                            Record outgoing inventory from the Stock Out menu to populate this feed.
                        </p>
                    </div>

                    <div v-else class="divide-y divide-slate-100">
                        <div
                            v-for="movement in props.recent_stock_out"
                            :key="movement.id"
                            class="flex items-center justify-between gap-3 px-5 py-3"
                        >
                            <div class="min-w-0">
                                <p class="truncate text-sm font-medium text-slate-900">{{ movement.product_name }}</p>
                                <p class="truncate text-xs text-slate-500">
                                    <span class="font-mono">{{ movement.product_sku }}</span>
                                    · {{ movement.created_by_name }} · {{ formatDateTime(movement.created_at) }}
                                </p>
                            </div>
                            <div class="shrink-0 text-right">
                                <StatusBadge :label="`-${movement.quantity} ${movement.product_unit}`" tone="danger" />
                                <p class="mt-1 font-mono text-[11px] text-slate-500 tabular-nums">
                                    {{ movement.stock_before }} → {{ movement.stock_after }}
                                </p>
                            </div>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    </AppLayout>
</template>
