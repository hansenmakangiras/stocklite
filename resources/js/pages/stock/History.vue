<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { History, Lock } from '@lucide/vue';
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import DataTable from '@/components/DataTable.vue';
import EmptyState from '@/components/EmptyState.vue';
import Pagination from '@/components/Pagination.vue';
import SearchInput from '@/components/SearchInput.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { HistoryProductOption, Paginated, StockHistoryRow, StockMovementType } from '@/types';

interface Props {
    movements: Paginated<StockHistoryRow>;
    products: HistoryProductOption[];
    filters: {
        search: string;
        product_id: number | null;
        movement_type: StockMovementType | null;
        date_from: string | null;
        date_to: string | null;
        page: number;
    };
}

const props = defineProps<Props>();

const search = ref(props.filters.search ?? '');
const selectedProduct = ref(props.filters.product_id ? String(props.filters.product_id) : '');
const selectedType = ref(props.filters.movement_type ?? '');
const dateFrom = ref(props.filters.date_from ?? '');
const dateTo = ref(props.filters.date_to ?? '');
const isNavigating = ref(false);
let searchTimer: ReturnType<typeof setTimeout> | null = null;

watch(
    () => props.filters,
    (next) => {
        search.value = next.search ?? '';
        selectedProduct.value = next.product_id ? String(next.product_id) : '';
        selectedType.value = next.movement_type ?? '';
        dateFrom.value = next.date_from ?? '';
        dateTo.value = next.date_to ?? '';
    },
    { deep: true },
);

const hasActiveFilters = computed(() =>
    Boolean(search.value.trim() || selectedProduct.value || selectedType.value || dateFrom.value || dateTo.value),
);

function visitWithFilters() {
    const query: Record<string, string> = {};
    if (search.value.trim()) query.search = search.value.trim();
    if (selectedProduct.value) query.product_id = selectedProduct.value;
    if (selectedType.value) query.movement_type = selectedType.value;
    if (dateFrom.value) query.date_from = dateFrom.value;
    if (dateTo.value) query.date_to = dateTo.value;

    isNavigating.value = true;
    router.get('/stock-history', query, {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        onFinish: () => {
            isNavigating.value = false;
        },
    });
}

watch(search, (value) => {
    if (value === (props.filters.search ?? '')) return;
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
        visitWithFilters();
    }, 300);
});

function clearFilters() {
    if (searchTimer) clearTimeout(searchTimer);
    search.value = '';
    selectedProduct.value = '';
    selectedType.value = '';
    dateFrom.value = '';
    dateTo.value = '';
    visitWithFilters();
}

onBeforeUnmount(() => {
    if (searchTimer) clearTimeout(searchTimer);
});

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
    <AppLayout title="Stock History" subtitle="Immutable audit ledger of every inventory receipt and issuance">
        <template #actions>
            <span
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-600"
            >
                <Lock class="size-3.5 text-slate-500" />
                <span>Immutable Audit Trail</span>
            </span>
        </template>

        <DataTable :loading="isNavigating" :empty="movements.data.length === 0">
            <template #toolbar>
                <div class="space-y-3">
                    <div class="flex flex-col gap-2.5 lg:flex-row lg:items-center lg:justify-between">
                        <div class="w-full lg:max-w-xs">
                            <SearchInput
                                v-model="search"
                                placeholder="Search SKU, product, reference, notes..."
                                aria-label="Search stock history"
                                @clear="visitWithFilters"
                            />
                        </div>

                        <p class="text-xs text-slate-500">
                            Total entries:
                            <span class="font-semibold text-slate-800">{{ movements.total }}</span>
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2.5">
                        <select
                            v-model="selectedProduct"
                            aria-label="Filter by product"
                            class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                            @change="visitWithFilters"
                        >
                            <option value="">All Products</option>
                            <option v-for="product in products" :key="product.id" :value="String(product.id)">
                                {{ product.sku }} — {{ product.name }}
                            </option>
                        </select>

                        <select
                            v-model="selectedType"
                            aria-label="Filter by movement type"
                            class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                            @change="visitWithFilters"
                        >
                            <option value="">All Types</option>
                            <option value="in">Stock In</option>
                            <option value="out">Stock Out</option>
                        </select>

                        <div class="flex items-center gap-1.5">
                            <label for="history-date-from" class="text-xs font-medium text-slate-500">From</label>
                            <input
                                id="history-date-from"
                                v-model="dateFrom"
                                type="date"
                                class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                                @change="visitWithFilters"
                            />
                        </div>

                        <div class="flex items-center gap-1.5">
                            <label for="history-date-to" class="text-xs font-medium text-slate-500">To</label>
                            <input
                                id="history-date-to"
                                v-model="dateTo"
                                type="date"
                                class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                                @change="visitWithFilters"
                            />
                        </div>

                        <button
                            v-if="hasActiveFilters"
                            type="button"
                            class="cursor-pointer rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium text-slate-600 transition hover:bg-slate-50 hover:text-slate-900"
                            @click="clearFilters"
                        >
                            Reset
                        </button>
                    </div>
                </div>
            </template>

            <template #empty>
                <EmptyState
                    :title="hasActiveFilters ? 'No matching movements' : 'No stock movements yet'"
                    :description="
                        hasActiveFilters
                            ? 'Try adjusting your search keyword, product, type, or date range.'
                            : 'Stock In and Stock Out transactions will appear in this immutable ledger once recorded.'
                    "
                >
                    <template #icon>
                        <History class="size-5" />
                    </template>
                </EmptyState>
            </template>

            <template #head>
                <tr>
                    <th scope="col" class="px-4 py-3 sm:px-5">Date</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Product / SKU</th>
                    <th scope="col" class="px-4 py-3 text-center sm:px-5">Type</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Quantity</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Before → After</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Recorded By</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Details</th>
                </tr>
            </template>

            <template #body>
                <tr v-for="movement in movements.data" :key="movement.id" class="hover:bg-slate-50/70">
                    <td class="px-4 py-3.5 text-xs whitespace-nowrap text-slate-600 sm:px-5">
                        {{ formatDateTime(movement.created_at) }}
                    </td>
                    <td class="px-4 py-3.5 sm:px-5">
                        <div class="font-medium text-slate-900">{{ movement.product_name }}</div>
                        <div class="font-mono text-xs text-slate-500">{{ movement.product_sku }}</div>
                    </td>
                    <td class="px-4 py-3.5 text-center sm:px-5">
                        <StatusBadge
                            :label="movement.kind === 'in' ? 'Stock In' : 'Stock Out'"
                            :tone="movement.kind === 'in' ? 'success' : 'danger'"
                        />
                    </td>
                    <td class="px-4 py-3.5 text-right font-semibold tabular-nums sm:px-5">
                        <span :class="movement.kind === 'in' ? 'text-emerald-700' : 'text-rose-700'">
                            {{ movement.kind === 'in' ? '+' : '-' }}{{ movement.quantity }}
                        </span>
                        <span class="ml-1 text-xs font-normal text-slate-500">{{ movement.product_unit }}</span>
                    </td>
                    <td class="px-4 py-3.5 text-right font-mono text-xs text-slate-700 tabular-nums sm:px-5">
                        {{ movement.stock_before }} →
                        <span class="font-semibold text-slate-900">{{ movement.stock_after }}</span>
                        <span class="ml-1 font-sans text-slate-500">{{ movement.product_unit }}</span>
                    </td>
                    <td class="px-4 py-3.5 text-xs text-slate-700 sm:px-5">
                        {{ movement.created_by_name }}
                    </td>
                    <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                        <div v-if="movement.reference_number" class="font-mono font-medium text-slate-800">
                            {{ movement.reference_number }}
                        </div>
                        <div v-if="movement.notes" class="line-clamp-2 max-w-xs text-slate-500">
                            {{ movement.notes }}
                        </div>
                        <span v-if="!movement.reference_number && !movement.notes" class="text-slate-400 italic">
                            —
                        </span>
                    </td>
                </tr>
            </template>

            <template #footer>
                <Pagination
                    :links="movements.links"
                    :from="movements.from"
                    :to="movements.to"
                    :total="movements.total"
                />
            </template>
        </DataTable>
    </AppLayout>
</template>
