<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { AlertTriangle, Boxes, Loader2, Pencil, Plus, Trash2 } from '@lucide/vue';
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import DataTable from '@/components/DataTable.vue';
import EmptyState from '@/components/EmptyState.vue';
import Modal from '@/components/Modal.vue';
import Pagination from '@/components/Pagination.vue';
import SearchInput from '@/components/SearchInput.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { CategoryOption, Paginated, ProductRow, ProductStatus } from '@/types';

interface Props {
    products: Paginated<ProductRow>;
    categories: CategoryOption[];
    filters: {
        search: string;
        category_id: number | null;
        status: ProductStatus | null;
        page: number;
    };
}

const props = defineProps<Props>();

const search = ref(props.filters.search ?? '');
const selectedCategory = ref(props.filters.category_id ? String(props.filters.category_id) : '');
const selectedStatus = ref(props.filters.status ?? '');
const isNavigating = ref(false);
let searchTimer: ReturnType<typeof setTimeout> | null = null;

watch(
    () => props.filters,
    (next) => {
        search.value = next.search ?? '';
        selectedCategory.value = next.category_id ? String(next.category_id) : '';
        selectedStatus.value = next.status ?? '';
    },
    { deep: true },
);

const hasActiveFilters = computed(() => Boolean(search.value.trim() || selectedCategory.value || selectedStatus.value));

function visitWithFilters() {
    const query: Record<string, string> = {};
    if (search.value.trim()) query.search = search.value.trim();
    if (selectedCategory.value) query.category_id = selectedCategory.value;
    if (selectedStatus.value) query.status = selectedStatus.value;

    isNavigating.value = true;
    router.get('/products', query, {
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
    selectedCategory.value = '';
    selectedStatus.value = '';
    visitWithFilters();
}

onBeforeUnmount(() => {
    if (searchTimer) clearTimeout(searchTimer);
});

const deletingProduct = ref<ProductRow | null>(null);
const isDeleting = ref(false);

function confirmDelete(product: ProductRow) {
    deletingProduct.value = product;
}

function executeDelete() {
    if (!deletingProduct.value) return;
    isDeleting.value = true;
    router.delete(`/products/${deletingProduct.value.id}`, {
        preserveScroll: true,
        onFinish: () => {
            isDeleting.value = false;
            deletingProduct.value = null;
        },
    });
}
</script>

<template>
    <AppLayout title="Products" subtitle="Manage SKUs, units, stock thresholds, and product status">
        <template #actions>
            <Link
                href="/products/create"
                class="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-blue-700"
            >
                <Plus class="size-4" />
                <span>Add Product</span>
            </Link>
        </template>

        <DataTable :loading="isNavigating" :empty="products.data.length === 0">
            <template #toolbar>
                <div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
                    <div class="flex flex-1 flex-col gap-2.5 sm:flex-row sm:items-center">
                        <div class="w-full sm:max-w-xs">
                            <SearchInput
                                v-model="search"
                                placeholder="Search by SKU or product name..."
                                aria-label="Search products"
                                @clear="visitWithFilters"
                            />
                        </div>

                        <select
                            v-model="selectedCategory"
                            aria-label="Filter by category"
                            class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                            @change="visitWithFilters"
                        >
                            <option value="">All Categories</option>
                            <option v-for="category in categories" :key="category.id" :value="String(category.id)">
                                {{ category.name }}
                            </option>
                        </select>

                        <select
                            v-model="selectedStatus"
                            aria-label="Filter by status"
                            class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 shadow-2xs focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
                            @change="visitWithFilters"
                        >
                            <option value="">All Statuses</option>
                            <option value="active">Active</option>
                            <option value="inactive">Inactive</option>
                        </select>

                        <button
                            v-if="hasActiveFilters"
                            type="button"
                            class="cursor-pointer rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium text-slate-600 transition hover:bg-slate-50 hover:text-slate-900"
                            @click="clearFilters"
                        >
                            Reset
                        </button>
                    </div>

                    <p class="text-xs text-slate-500">
                        Total products:
                        <span class="font-semibold text-slate-800">{{ products.total }}</span>
                    </p>
                </div>
            </template>

            <template #empty>
                <EmptyState
                    :title="hasActiveFilters ? 'No matching products' : 'No products yet'"
                    :description="
                        hasActiveFilters
                            ? 'Try changing your search term or selected filters.'
                            : 'Add your first product to start tracking inventory.'
                    "
                >
                    <template #icon>
                        <Boxes class="size-5" />
                    </template>
                    <template #action>
                        <Link
                            v-if="!hasActiveFilters"
                            href="/products/create"
                            class="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-blue-700"
                        >
                            <Plus class="size-4" />
                            <span>Create Product</span>
                        </Link>
                    </template>
                </EmptyState>
            </template>

            <template #head>
                <tr>
                    <th scope="col" class="px-4 py-3 sm:px-5">SKU</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Product</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Category</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Current Stock</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Min. Stock</th>
                    <th scope="col" class="px-4 py-3 text-center sm:px-5">Status</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Actions</th>
                </tr>
            </template>

            <template #body>
                <tr v-for="product in products.data" :key="product.id" class="hover:bg-slate-50/70">
                    <td class="px-4 py-3.5 font-mono text-xs font-semibold text-slate-700 sm:px-5">
                        {{ product.sku }}
                    </td>
                    <td class="px-4 py-3.5 sm:px-5">
                        <div class="font-medium text-slate-900">{{ product.name }}</div>
                        <div v-if="product.description" class="line-clamp-1 max-w-xs text-xs text-slate-500">
                            {{ product.description }}
                        </div>
                    </td>
                    <td class="px-4 py-3.5 text-slate-600 sm:px-5">
                        {{ product.category_name }}
                    </td>
                    <td class="px-4 py-3.5 text-right tabular-nums sm:px-5">
                        <span
                            :class="[
                                'inline-flex items-center gap-1 font-semibold',
                                product.is_low_stock ? 'text-amber-700' : 'text-slate-900',
                            ]"
                        >
                            <AlertTriangle v-if="product.is_low_stock" class="size-3.5 text-amber-500" />
                            <span>{{ product.current_stock }}</span>
                            <span class="text-xs font-normal text-slate-500">{{ product.unit }}</span>
                        </span>
                    </td>
                    <td class="px-4 py-3.5 text-right text-slate-600 tabular-nums sm:px-5">
                        {{ product.minimum_stock }}
                        <span class="text-xs text-slate-400">{{ product.unit }}</span>
                    </td>
                    <td class="px-4 py-3.5 text-center sm:px-5">
                        <StatusBadge
                            :label="product.status === 'active' ? 'Active' : 'Inactive'"
                            :tone="product.status === 'active' ? 'success' : 'neutral'"
                        />
                    </td>
                    <td class="px-4 py-3.5 text-right sm:px-5">
                        <div class="inline-flex items-center justify-end gap-1.5">
                            <Link
                                :href="`/products/${product.id}/edit`"
                                class="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-50"
                            >
                                <Pencil class="size-3.5" />
                                <span>Edit</span>
                            </Link>
                            <button
                                type="button"
                                class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-rose-200 bg-rose-50 px-2.5 py-1.5 text-xs font-medium text-rose-700 transition hover:bg-rose-100"
                                @click="confirmDelete(product)"
                            >
                                <Trash2 class="size-3.5" />
                                <span>Delete</span>
                            </button>
                        </div>
                    </td>
                </tr>
            </template>

            <template #footer>
                <Pagination :links="products.links" :from="products.from" :to="products.to" :total="products.total" />
            </template>
        </DataTable>

        <Modal :open="Boolean(deletingProduct)" title="Delete Product" max-width="sm" @close="deletingProduct = null">
            <div class="space-y-3 text-sm text-slate-600">
                <p>
                    Are you sure you want to delete
                    <span class="font-semibold text-slate-900">{{ deletingProduct?.name }}</span>
                    (<span class="font-mono text-xs">{{ deletingProduct?.sku }}</span>)?
                </p>
                <div
                    v-if="deletingProduct?.has_movements"
                    class="rounded-lg border border-amber-200 bg-amber-50 p-3 text-xs text-amber-800"
                >
                    This product already has stock movement history and cannot be permanently deleted. Deactivate its
                    status instead to prevent new transactions.
                </div>
            </div>

            <template #footer>
                <button
                    type="button"
                    class="cursor-pointer rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
                    :disabled="isDeleting"
                    @click="deletingProduct = null"
                >
                    Cancel
                </button>
                <button
                    type="button"
                    :disabled="isDeleting"
                    class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-rose-600 px-4 py-2 text-xs font-semibold text-white transition hover:bg-rose-700 disabled:cursor-not-allowed disabled:opacity-60"
                    @click="executeDelete"
                >
                    <Loader2 v-if="isDeleting" class="size-3.5 animate-spin" />
                    <span>Delete Product</span>
                </button>
            </template>
        </Modal>
    </AppLayout>
</template>
