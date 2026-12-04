<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { AlertTriangle, ArrowDownToLine, ArrowUpFromLine, BarChart3, Download, Layers } from '@lucide/vue';
import { computed, ref, watch } from 'vue';
import DataTable from '@/components/DataTable.vue';
import EmptyState from '@/components/EmptyState.vue';
import Pagination from '@/components/Pagination.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type {
    CategoryOption,
    MovementReportRow,
    Paginated,
    ProductReportRow,
    ReportKind,
    ReportSummaryTotals,
} from '@/types';

interface Props {
    categories: CategoryOption[];
    filters: {
        report: ReportKind;
        category_id: number | null;
        date_from: string | null;
        date_to: string | null;
        page: number;
    };
    product_rows: Paginated<ProductReportRow> | null;
    movement_rows: Paginated<MovementReportRow> | null;
    totals: ReportSummaryTotals;
}

const props = defineProps<Props>();

const activeReport = ref<ReportKind>(props.filters.report ?? 'summary');
const selectedCategory = ref(props.filters.category_id ? String(props.filters.category_id) : '');
const dateFrom = ref(props.filters.date_from ?? '');
const dateTo = ref(props.filters.date_to ?? '');
const isNavigating = ref(false);

watch(
    () => props.filters,
    (next) => {
        activeReport.value = next.report ?? 'summary';
        selectedCategory.value = next.category_id ? String(next.category_id) : '';
        dateFrom.value = next.date_from ?? '';
        dateTo.value = next.date_to ?? '';
    },
    { deep: true },
);

const reportTabs: { key: ReportKind; label: string }[] = [
    { key: 'summary', label: 'Stock Summary' },
    { key: 'low_stock', label: 'Low Stock' },
    { key: 'stock_in', label: 'Stock In History' },
    { key: 'stock_out', label: 'Stock Out History' },
];

const isMovementReport = computed(() => activeReport.value === 'stock_in' || activeReport.value === 'stock_out');

const hasActiveFilters = computed(() =>
    Boolean(selectedCategory.value || (isMovementReport.value && (dateFrom.value || dateTo.value))),
);

const currentQuery = computed(() => {
    const query: Record<string, string> = { report: activeReport.value };
    if (selectedCategory.value) query.category_id = selectedCategory.value;
    if (isMovementReport.value && dateFrom.value) query.date_from = dateFrom.value;
    if (isMovementReport.value && dateTo.value) query.date_to = dateTo.value;
    return query;
});

const exportUrl = computed(() => {
    const params = new URLSearchParams(currentQuery.value);
    return `/reports/export?${params.toString()}`;
});

const isEmpty = computed(() => {
    if (isMovementReport.value) {
        return !props.movement_rows || props.movement_rows.data.length === 0;
    }
    return !props.product_rows || props.product_rows.data.length === 0;
});

function visitReport(nextReport?: ReportKind) {
    if (nextReport) {
        activeReport.value = nextReport;
    }

    isNavigating.value = true;
    router.get('/reports', currentQuery.value, {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        onFinish: () => {
            isNavigating.value = false;
        },
    });
}

function clearFilters() {
    selectedCategory.value = '';
    dateFrom.value = '';
    dateTo.value = '';
    visitReport();
}

function formatDateTime(value: string): string {
    const parsed = new Date(value);
    if (Number.isNaN(parsed.getTime())) return value;
    return parsed.toLocaleString('en-US', {
        year: 'numeric',
        month: 'short',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
    });
}
</script>

<template>
    <AppLayout
        title="Reports"
        subtitle="Analyze stock summaries, low-stock alerts, and movement reports with CSV export"
    >
        <template #actions>
            <a
                :href="exportUrl"
                class="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-slate-800"
            >
                <Download class="size-3.5" />
                <span>Export CSV</span>
            </a>
        </template>

        <div class="space-y-5">
            <div class="flex flex-wrap gap-2 rounded-xl border border-slate-200 bg-white p-1.5 shadow-2xs">
                <button
                    v-for="tab in reportTabs"
                    :key="tab.key"
                    type="button"
                    :class="[
                        'cursor-pointer rounded-lg px-3.5 py-2 text-xs font-semibold transition',
                        activeReport === tab.key
                            ? 'bg-blue-600 text-white shadow-2xs'
                            : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900',
                    ]"
                    @click="visitReport(tab.key)"
                >
                    {{ tab.label }}
                </button>
            </div>

            <div v-if="!isMovementReport" class="grid grid-cols-1 gap-4 sm:grid-cols-3">
                <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <p class="text-xs font-medium text-slate-500">Matching SKUs</p>
                        <BarChart3 class="size-4 text-blue-600" />
                    </div>
                    <p class="mt-2 text-2xl font-bold text-slate-900 tabular-nums">{{ totals.total_skus }}</p>
                </div>

                <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <p class="text-xs font-medium text-slate-500">Total Units</p>
                        <Layers class="size-4 text-emerald-600" />
                    </div>
                    <p class="mt-2 text-2xl font-bold text-slate-900 tabular-nums">{{ totals.total_units }}</p>
                </div>

                <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <p class="text-xs font-medium text-slate-500">Low Stock SKUs</p>
                        <AlertTriangle class="size-4 text-amber-600" />
                    </div>
                    <p class="mt-2 text-2xl font-bold text-amber-700 tabular-nums">{{ totals.low_stock_skus }}</p>
                </div>
            </div>

            <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <p class="text-xs font-medium text-slate-500">Matching Transactions</p>
                        <ArrowDownToLine v-if="activeReport === 'stock_in'" class="size-4 text-emerald-600" />
                        <ArrowUpFromLine v-else class="size-4 text-rose-600" />
                    </div>
                    <p class="mt-2 text-2xl font-bold text-slate-900 tabular-nums">{{ totals.movement_count }}</p>
                </div>

                <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                    <div class="flex items-center justify-between">
                        <p class="text-xs font-medium text-slate-500">Total Units Moved</p>
                        <Layers class="size-4 text-blue-600" />
                    </div>
                    <p class="mt-2 text-2xl font-bold text-slate-900 tabular-nums">{{ totals.movement_units }}</p>
                </div>
            </div>

            <DataTable :loading="isNavigating" :empty="isEmpty">
                <template #toolbar>
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-2.5">
                            <select
                                v-model="selectedCategory"
                                aria-label="Filter report by category"
                                class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                                @change="visitReport()"
                            >
                                <option value="">All Categories</option>
                                <option v-for="category in categories" :key="category.id" :value="String(category.id)">
                                    {{ category.name }}
                                </option>
                            </select>

                            <template v-if="isMovementReport">
                                <div class="flex items-center gap-1.5">
                                    <label for="report-date-from" class="text-xs font-medium text-slate-500"
                                        >From</label
                                    >
                                    <input
                                        id="report-date-from"
                                        v-model="dateFrom"
                                        type="date"
                                        class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                                        @change="visitReport()"
                                    />
                                </div>

                                <div class="flex items-center gap-1.5">
                                    <label for="report-date-to" class="text-xs font-medium text-slate-500">To</label>
                                    <input
                                        id="report-date-to"
                                        v-model="dateTo"
                                        type="date"
                                        class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                                        @change="visitReport()"
                                    />
                                </div>
                            </template>

                            <button
                                v-if="hasActiveFilters"
                                type="button"
                                class="cursor-pointer rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium text-slate-600 transition hover:bg-slate-50 hover:text-slate-900"
                                @click="clearFilters"
                            >
                                Reset
                            </button>
                        </div>

                        <p class="text-xs text-slate-500">Showing current filter selection for CSV export</p>
                    </div>
                </template>

                <template #empty>
                    <EmptyState
                        title="No records match this report"
                        description="Adjust the selected category or date range to view report data."
                    >
                        <template #icon>
                            <BarChart3 class="size-5" />
                        </template>
                    </EmptyState>
                </template>

                <template #head>
                    <tr v-if="!isMovementReport">
                        <th scope="col" class="px-4 py-3 sm:px-5">SKU</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Product</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Category</th>
                        <th scope="col" class="px-4 py-3 text-right sm:px-5">Current Stock</th>
                        <th scope="col" class="px-4 py-3 text-right sm:px-5">Min. Stock</th>
                        <th v-if="activeReport === 'low_stock'" scope="col" class="px-4 py-3 text-right sm:px-5">
                            Deficit
                        </th>
                        <th scope="col" class="px-4 py-3 text-center sm:px-5">Health</th>
                        <th scope="col" class="px-4 py-3 text-center sm:px-5">Status</th>
                    </tr>
                    <tr v-else>
                        <th scope="col" class="px-4 py-3 sm:px-5">Date</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Product / SKU</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Category</th>
                        <th scope="col" class="px-4 py-3 text-right sm:px-5">Quantity</th>
                        <th scope="col" class="px-4 py-3 text-right sm:px-5">Before → After</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Reference</th>
                        <th scope="col" class="px-4 py-3 sm:px-5">Recorded By</th>
                    </tr>
                </template>

                <template #body>
                    <template v-if="!isMovementReport && product_rows">
                        <tr v-for="row in product_rows.data" :key="row.id" class="hover:bg-slate-50/70">
                            <td class="px-4 py-3.5 font-mono text-xs font-semibold text-slate-700 sm:px-5">
                                {{ row.sku }}
                            </td>
                            <td class="px-4 py-3.5 font-medium text-slate-900 sm:px-5">
                                {{ row.name }}
                            </td>
                            <td class="px-4 py-3.5 text-slate-600 sm:px-5">
                                {{ row.category_name }}
                            </td>
                            <td class="px-4 py-3.5 text-right font-semibold tabular-nums sm:px-5">
                                {{ row.current_stock }}
                                <span class="text-xs font-normal text-slate-500">{{ row.unit }}</span>
                            </td>
                            <td class="px-4 py-3.5 text-right text-slate-600 tabular-nums sm:px-5">
                                {{ row.minimum_stock }}
                                <span class="text-xs text-slate-400">{{ row.unit }}</span>
                            </td>
                            <td
                                v-if="activeReport === 'low_stock'"
                                class="px-4 py-3.5 text-right font-semibold text-rose-700 tabular-nums sm:px-5"
                            >
                                {{ row.deficit }}
                                <span class="text-xs font-normal text-slate-500">{{ row.unit }}</span>
                            </td>
                            <td class="px-4 py-3.5 text-center sm:px-5">
                                <StatusBadge
                                    :label="row.is_low_stock ? 'Low Stock' : 'Healthy'"
                                    :tone="row.is_low_stock ? 'warning' : 'success'"
                                />
                            </td>
                            <td class="px-4 py-3.5 text-center sm:px-5">
                                <StatusBadge
                                    :label="row.status === 'active' ? 'Active' : 'Inactive'"
                                    :tone="row.status === 'active' ? 'info' : 'neutral'"
                                />
                            </td>
                        </tr>
                    </template>

                    <template v-else-if="movement_rows">
                        <tr v-for="row in movement_rows.data" :key="row.id" class="hover:bg-slate-50/70">
                            <td class="px-4 py-3.5 text-xs whitespace-nowrap text-slate-600 sm:px-5">
                                {{ formatDateTime(row.created_at) }}
                            </td>
                            <td class="px-4 py-3.5 sm:px-5">
                                <div class="font-medium text-slate-900">{{ row.product_name }}</div>
                                <div class="font-mono text-xs text-slate-500">{{ row.product_sku }}</div>
                            </td>
                            <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                                {{ row.category_name }}
                            </td>
                            <td class="px-4 py-3.5 text-right sm:px-5">
                                <StatusBadge
                                    :label="`${row.kind === 'in' ? '+' : '-'}${row.quantity} ${row.product_unit}`"
                                    :tone="row.kind === 'in' ? 'success' : 'danger'"
                                />
                            </td>
                            <td class="px-4 py-3.5 text-right font-mono text-xs text-slate-700 tabular-nums sm:px-5">
                                {{ row.stock_before }} →
                                <span class="font-semibold text-slate-900">{{ row.stock_after }}</span>
                                <span class="ml-1 font-sans text-slate-500">{{ row.product_unit }}</span>
                            </td>
                            <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                                <div v-if="row.reference_number" class="font-mono font-medium text-slate-800">
                                    {{ row.reference_number }}
                                </div>
                                <div v-if="row.notes" class="line-clamp-1 max-w-xs text-slate-500">
                                    {{ row.notes }}
                                </div>
                                <span v-if="!row.reference_number && !row.notes" class="text-slate-400 italic">
                                    —
                                </span>
                            </td>
                            <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                                {{ row.created_by_name }}
                            </td>
                        </tr>
                    </template>
                </template>

                <template #footer>
                    <Pagination
                        v-if="!isMovementReport && product_rows"
                        :links="product_rows.links"
                        :from="product_rows.from"
                        :to="product_rows.to"
                        :total="product_rows.total"
                    />
                    <Pagination
                        v-else-if="movement_rows"
                        :links="movement_rows.links"
                        :from="movement_rows.from"
                        :to="movement_rows.to"
                        :total="movement_rows.total"
                    />
                </template>
            </DataTable>
        </div>
    </AppLayout>
</template>
