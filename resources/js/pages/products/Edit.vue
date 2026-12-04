<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { ArrowLeft, Layers, Loader2, Save } from '@lucide/vue';
import { computed } from 'vue';
import FormInput from '@/components/FormInput.vue';
import FormSelect from '@/components/FormSelect.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { CategoryOption, ProductRecord } from '@/types';

interface Props {
    product: ProductRecord;
    categories: CategoryOption[];
}

const props = defineProps<Props>();

const categoryOptions = computed(() =>
    props.categories.map((category) => ({
        value: category.id,
        label: category.name,
    })),
);

const statusOptions = [
    { value: 'active', label: 'Active' },
    { value: 'inactive', label: 'Inactive' },
];

const form = useForm({
    category_id: String(props.product.category_id),
    sku: props.product.sku,
    name: props.product.name,
    unit: props.product.unit,
    minimum_stock: String(props.product.minimum_stock),
    description: props.product.description ?? '',
    status: props.product.status,
});

const isLowStock = computed(() => props.product.current_stock <= props.product.minimum_stock);

function submit() {
    form.put(`/products/${props.product.id}`);
}
</script>

<template>
    <AppLayout title="Edit Product" :subtitle="`Updating SKU ${product.sku}`">
        <template #actions>
            <Link
                href="/products"
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
            >
                <ArrowLeft class="size-4" />
                <span>Back to Products</span>
            </Link>
        </template>

        <div class="max-w-2xl space-y-5">
            <div class="flex items-center justify-between rounded-xl border border-slate-200 bg-white p-4 shadow-2xs">
                <div class="flex items-center gap-3">
                    <div class="flex size-10 items-center justify-center rounded-lg bg-slate-100 text-slate-700">
                        <Layers class="size-5" />
                    </div>
                    <div>
                        <p class="text-xs font-medium text-slate-500">Current Stock (Read-only)</p>
                        <p class="text-lg font-semibold text-slate-900 tabular-nums">
                            {{ product.current_stock }}
                            <span class="text-xs font-normal text-slate-500">{{ product.unit }}</span>
                        </p>
                    </div>
                </div>
                <StatusBadge
                    :label="isLowStock ? 'Low Stock' : 'Stock Healthy'"
                    :tone="isLowStock ? 'warning' : 'success'"
                />
            </div>

            <form class="space-y-5 rounded-xl border border-slate-200 bg-white p-6 shadow-2xs" @submit.prevent="submit">
                <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                    <FormInput
                        id="sku"
                        v-model="form.sku"
                        label="SKU"
                        :error="form.errors.sku"
                        :disabled="form.processing"
                        required
                    />

                    <FormSelect
                        id="category_id"
                        v-model="form.category_id"
                        label="Category"
                        :options="categoryOptions"
                        :error="form.errors.category_id"
                        :disabled="form.processing"
                        required
                    />
                </div>

                <FormInput
                    id="name"
                    v-model="form.name"
                    label="Product Name"
                    :error="form.errors.name"
                    :disabled="form.processing"
                    required
                />

                <div class="grid grid-cols-1 gap-5 sm:grid-cols-3">
                    <FormInput
                        id="unit"
                        v-model="form.unit"
                        label="Unit"
                        :error="form.errors.unit"
                        :disabled="form.processing"
                        required
                    />

                    <FormInput
                        id="minimum_stock"
                        v-model="form.minimum_stock"
                        label="Minimum Stock"
                        type="number"
                        :error="form.errors.minimum_stock"
                        :disabled="form.processing"
                        required
                    />

                    <FormSelect
                        id="status"
                        v-model="form.status"
                        label="Status"
                        :options="statusOptions"
                        :error="form.errors.status"
                        :disabled="form.processing"
                        required
                    />
                </div>

                <div class="space-y-1.5">
                    <label for="description" class="block text-sm font-medium text-slate-700">Description</label>
                    <textarea
                        id="description"
                        v-model="form.description"
                        name="description"
                        rows="3"
                        :disabled="form.processing"
                        :class="[
                            'block w-full rounded-lg border bg-white px-3.5 py-2 text-sm text-slate-900 shadow-2xs transition placeholder:text-slate-400 focus:outline-none disabled:cursor-not-allowed disabled:bg-slate-50',
                            form.errors.description
                                ? 'border-rose-300 focus:border-rose-500 focus:ring-2 focus:ring-rose-500/15'
                                : 'border-slate-300 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15',
                        ]"
                    />
                    <p v-if="form.errors.description" class="text-xs font-medium text-rose-600">
                        {{ form.errors.description }}
                    </p>
                </div>

                <div class="flex items-center justify-end gap-3 border-t border-slate-100 pt-4">
                    <Link
                        href="/products"
                        class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
                    >
                        Cancel
                    </Link>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        <Loader2 v-if="form.processing" class="size-4 animate-spin" />
                        <Save v-else class="size-4" />
                        <span>{{ form.processing ? 'Saving...' : 'Update Product' }}</span>
                    </button>
                </div>
            </form>
        </div>
    </AppLayout>
</template>
