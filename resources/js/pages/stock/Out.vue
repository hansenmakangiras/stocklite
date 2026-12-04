<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { AlertTriangle, ArrowRight, ArrowUpFromLine, Boxes, Loader2, PackageMinus, ShieldCheck } from '@lucide/vue';
import { computed, watch } from 'vue';
import DataTable from '@/components/DataTable.vue';
import EmptyState from '@/components/EmptyState.vue';
import FormInput from '@/components/FormInput.vue';
import FormSelect from '@/components/FormSelect.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { StockMovementRow, StockProductOption } from '@/types';

interface Props {
    products: StockProductOption[];
    recent_movements: StockMovementRow[];
    default_date: string;
}

const props = defineProps<Props>();

const productOptions = computed(() =>
    props.products.map((product) => ({
        value: product.id,
        label: `${product.sku} — ${product.name} (Available: ${product.current_stock} ${product.unit})`,
    })),
);

const form = useForm({
    product_id: props.products[0] ? String(props.products[0].id) : '',
    quantity: '',
    transaction_date: props.default_date,
    reference_number: '',
    notes: '',
});

watch(
    () => props.products,
    (next) => {
        if (!next.length) {
            form.product_id = '';
            return;
        }
        const stillExists = next.some((product) => String(product.id) === String(form.product_id));
        if (!stillExists) {
            form.product_id = String(next[0].id);
        }
    },
);

const selectedProduct = computed(
    () => props.products.find((product) => String(product.id) === String(form.product_id)) ?? null,
);

const parsedQuantity = computed(() => {
    const num = Number(form.quantity);
    if (!Number.isInteger(num) || num <= 0) return 0;
    return num;
});

const projectedStock = computed(() => {
    if (!selectedProduct.value) return null;
    return selectedProduct.value.current_stock - parsedQuantity.value;
});

const isInsufficientStock = computed(() => projectedStock.value !== null && projectedStock.value < 0);

const dropsBelowMinimum = computed(
    () =>
        selectedProduct.value !== null &&
        projectedStock.value !== null &&
        projectedStock.value >= 0 &&
        projectedStock.value <= selectedProduct.value.minimum_stock,
);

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

function submit() {
    form.post('/stock-out', {
        preserveScroll: true,
        onSuccess: () => {
            form.reset('quantity', 'reference_number', 'notes');
        },
    });
}
</script>

<template>
    <AppLayout title="Stock Out" subtitle="Record outgoing inventory issuances with real-time availability checks">
        <template #actions>
            <Link
                href="/products"
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
            >
                <Boxes class="size-4" />
                <span>View Products</span>
            </Link>
        </template>

        <div class="space-y-6">
            <div
                v-if="products.length === 0"
                class="rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-900"
            >
                <div class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
                    <p>
                        No active products are available for stock issuance. Create or activate a product and record
                        Stock In first.
                    </p>
                    <Link
                        href="/stock-in"
                        class="inline-flex w-fit items-center gap-1.5 rounded-lg bg-amber-900 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-amber-950"
                    >
                        <span>Go to Stock In</span>
                        <ArrowRight class="size-3.5" />
                    </Link>
                </div>
            </div>

            <div class="grid grid-cols-1 gap-6 lg:grid-cols-3">
                <form
                    class="space-y-5 rounded-xl border border-slate-200 bg-white p-6 shadow-2xs lg:col-span-2"
                    @submit.prevent="submit"
                >
                    <div class="flex items-center gap-2.5 border-b border-slate-100 pb-4">
                        <div class="flex size-9 items-center justify-center rounded-lg bg-rose-50 text-rose-600">
                            <ArrowUpFromLine class="size-4" />
                        </div>
                        <div>
                            <h2 class="text-sm font-semibold text-slate-900">New Stock Out Entry</h2>
                            <p class="text-xs text-slate-500">
                                Only active products with sufficient stock can be issued. Balances can never go
                                negative.
                            </p>
                        </div>
                    </div>

                    <FormSelect
                        id="product_id"
                        v-model="form.product_id"
                        label="Product"
                        placeholder="Select an active product"
                        :options="productOptions"
                        :error="form.errors.product_id"
                        :disabled="form.processing || products.length === 0"
                        required
                    />

                    <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                        <FormInput
                            id="quantity"
                            v-model="form.quantity"
                            label="Quantity"
                            type="number"
                            placeholder="Enter outgoing units (min 1)"
                            :error="form.errors.quantity"
                            :disabled="form.processing || products.length === 0"
                            required
                        />

                        <FormInput
                            id="transaction_date"
                            v-model="form.transaction_date"
                            label="Transaction Date"
                            type="date"
                            :error="form.errors.transaction_date"
                            :disabled="form.processing || products.length === 0"
                        />
                    </div>

                    <FormInput
                        id="reference_number"
                        v-model="form.reference_number"
                        label="Reference Number"
                        placeholder="Optional e.g. SO-2026-001 or REQ-104"
                        :error="form.errors.reference_number"
                        :disabled="form.processing || products.length === 0"
                    />

                    <div class="space-y-1.5">
                        <label for="notes" class="block text-sm font-medium text-slate-700">Notes</label>
                        <textarea
                            id="notes"
                            v-model="form.notes"
                            name="notes"
                            rows="3"
                            :disabled="form.processing || products.length === 0"
                            placeholder="Optional recipient, department, or issuance remarks"
                            :class="[
                                'block w-full rounded-lg border bg-white px-3.5 py-2 text-sm text-slate-900 shadow-2xs transition placeholder:text-slate-400 focus:outline-none disabled:cursor-not-allowed disabled:bg-slate-50',
                                form.errors.notes
                                    ? 'border-rose-300 focus:border-rose-500 focus:ring-2 focus:ring-rose-500/15'
                                    : 'border-slate-300 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15',
                            ]"
                        />
                        <p v-if="form.errors.notes" class="text-xs font-medium text-rose-600">
                            {{ form.errors.notes }}
                        </p>
                    </div>

                    <div class="flex items-center justify-end gap-3 border-t border-slate-100 pt-4">
                        <button
                            type="submit"
                            :disabled="form.processing || products.length === 0"
                            class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-rose-600 px-4 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-rose-700 disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            <Loader2 v-if="form.processing" class="size-4 animate-spin" />
                            <PackageMinus v-else class="size-4" />
                            <span>{{ form.processing ? 'Recording...' : 'Record Stock Out' }}</span>
                        </button>
                    </div>
                </form>

                <aside class="space-y-4">
                    <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-2xs">
                        <h3 class="text-xs font-semibold tracking-wider text-slate-500 uppercase">
                            Stock Impact Preview
                        </h3>

                        <div v-if="selectedProduct" class="mt-4 space-y-4">
                            <div class="rounded-lg border border-slate-100 bg-slate-50 p-3">
                                <p class="font-mono text-xs font-semibold text-slate-600">{{ selectedProduct.sku }}</p>
                                <p class="mt-0.5 text-sm font-semibold text-slate-900">{{ selectedProduct.name }}</p>
                            </div>

                            <dl class="space-y-2.5 text-sm">
                                <div class="flex items-center justify-between">
                                    <dt class="text-slate-500">Available Stock</dt>
                                    <dd class="font-medium text-slate-900 tabular-nums">
                                        {{ selectedProduct.current_stock }}
                                        <span class="text-xs text-slate-500">{{ selectedProduct.unit }}</span>
                                    </dd>
                                </div>
                                <div class="flex items-center justify-between">
                                    <dt class="text-slate-500">Minimum Stock</dt>
                                    <dd class="text-slate-600 tabular-nums">
                                        {{ selectedProduct.minimum_stock }}
                                        <span class="text-xs text-slate-400">{{ selectedProduct.unit }}</span>
                                    </dd>
                                </div>
                                <div class="flex items-center justify-between">
                                    <dt class="text-slate-500">Outgoing Qty</dt>
                                    <dd class="font-semibold text-rose-600 tabular-nums">
                                        -{{ parsedQuantity }}
                                        <span class="text-xs font-normal">{{ selectedProduct.unit }}</span>
                                    </dd>
                                </div>
                                <div class="flex items-center justify-between border-t border-slate-100 pt-2.5">
                                    <dt class="font-medium text-slate-700">Projected Stock</dt>
                                    <dd
                                        :class="[
                                            'text-base font-bold tabular-nums',
                                            isInsufficientStock ? 'text-rose-600' : 'text-slate-900',
                                        ]"
                                    >
                                        {{ projectedStock }}
                                        <span class="text-xs font-normal text-slate-500">{{
                                            selectedProduct.unit
                                        }}</span>
                                    </dd>
                                </div>
                            </dl>

                            <div
                                v-if="isInsufficientStock"
                                class="flex items-start gap-2 rounded-lg border border-rose-200 bg-rose-50 p-3 text-xs text-rose-800"
                            >
                                <AlertTriangle class="mt-0.5 size-4 shrink-0 text-rose-600" />
                                <p>
                                    Insufficient stock. Available balance is
                                    <span class="font-semibold"
                                        >{{ selectedProduct.current_stock }} {{ selectedProduct.unit }}</span
                                    >.
                                </p>
                            </div>

                            <div
                                v-else-if="dropsBelowMinimum && parsedQuantity > 0"
                                class="flex items-start gap-2 rounded-lg border border-amber-200 bg-amber-50 p-3 text-xs text-amber-800"
                            >
                                <AlertTriangle class="mt-0.5 size-4 shrink-0 text-amber-600" />
                                <p>
                                    Remaining stock will reach or drop below the minimum threshold ({{
                                        selectedProduct.minimum_stock
                                    }}
                                    {{ selectedProduct.unit }}).
                                </p>
                            </div>
                        </div>

                        <p v-else class="mt-3 text-xs text-slate-500">
                            Select an active product to preview stock availability before issuing.
                        </p>
                    </div>

                    <div class="rounded-xl border border-slate-200 bg-slate-50/70 p-4 text-xs text-slate-600">
                        <div class="flex items-start gap-2.5">
                            <ShieldCheck class="mt-0.5 size-4 shrink-0 text-blue-600" />
                            <p class="leading-relaxed">
                                Availability is validated inside an atomic database transaction with row locking so
                                concurrent Stock Out requests can never produce negative stock.
                            </p>
                        </div>
                    </div>
                </aside>
            </div>

            <div class="space-y-3">
                <div>
                    <h2 class="text-sm font-semibold text-slate-900">Recent Stock Out Transactions</h2>
                    <p class="text-xs text-slate-500">Latest 10 outgoing inventory movements recorded in the ledger</p>
                </div>

                <DataTable :loading="form.processing" :empty="recent_movements.length === 0">
                    <template #empty>
                        <EmptyState
                            title="No stock out entries yet"
                            description="Submit the form above to record your first outgoing stock transaction."
                        >
                            <template #icon>
                                <ArrowUpFromLine class="size-5" />
                            </template>
                        </EmptyState>
                    </template>

                    <template #head>
                        <tr>
                            <th scope="col" class="px-4 py-3 sm:px-5">Date</th>
                            <th scope="col" class="px-4 py-3 sm:px-5">Product</th>
                            <th scope="col" class="px-4 py-3 text-right sm:px-5">Quantity</th>
                            <th scope="col" class="px-4 py-3 text-right sm:px-5">Stock Before → After</th>
                            <th scope="col" class="px-4 py-3 sm:px-5">Reference</th>
                            <th scope="col" class="px-4 py-3 sm:px-5">Recorded By</th>
                        </tr>
                    </template>

                    <template #body>
                        <tr v-for="movement in recent_movements" :key="movement.id" class="hover:bg-slate-50/70">
                            <td class="px-4 py-3.5 text-xs whitespace-nowrap text-slate-600 sm:px-5">
                                {{ formatDateTime(movement.created_at) }}
                            </td>
                            <td class="px-4 py-3.5 sm:px-5">
                                <div class="font-medium text-slate-900">{{ movement.product_name }}</div>
                                <div class="font-mono text-xs text-slate-500">{{ movement.product_sku }}</div>
                            </td>
                            <td class="px-4 py-3.5 text-right sm:px-5">
                                <StatusBadge :label="`-${movement.quantity} ${movement.product_unit}`" tone="danger" />
                            </td>
                            <td class="px-4 py-3.5 text-right font-mono text-xs text-slate-700 tabular-nums sm:px-5">
                                {{ movement.stock_before }} →
                                <span class="font-semibold text-slate-900">{{ movement.stock_after }}</span>
                                <span class="ml-1 font-sans text-slate-500">{{ movement.product_unit }}</span>
                            </td>
                            <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                                <div v-if="movement.reference_number" class="font-mono font-medium text-slate-800">
                                    {{ movement.reference_number }}
                                </div>
                                <div v-if="movement.notes" class="line-clamp-1 max-w-xs text-slate-500">
                                    {{ movement.notes }}
                                </div>
                                <span
                                    v-if="!movement.reference_number && !movement.notes"
                                    class="text-slate-400 italic"
                                >
                                    —
                                </span>
                            </td>
                            <td class="px-4 py-3.5 text-xs text-slate-600 sm:px-5">
                                {{ movement.created_by_name }}
                            </td>
                        </tr>
                    </template>
                </DataTable>
            </div>
        </div>
    </AppLayout>
</template>
