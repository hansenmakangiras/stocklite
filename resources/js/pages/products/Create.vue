<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { ArrowLeft, Info, Loader2, Save } from '@lucide/vue';
import { computed } from 'vue';
import FormInput from '@/components/FormInput.vue';
import FormSelect from '@/components/FormSelect.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { CategoryOption, ProductStatus } from '@/types';

interface Props {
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
    category_id: props.categories[0] ? String(props.categories[0].id) : '',
    sku: '',
    name: '',
    unit: 'pcs',
    minimum_stock: '5',
    description: '',
    status: 'active' as ProductStatus,
});

function submit() {
    form.post('/products');
}
</script>

<template>
    <AppLayout title="Create Product" subtitle="Register a new SKU in the inventory catalog">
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
            <div
                v-if="categories.length === 0"
                class="rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-800"
            >
                You need at least one category before creating a product.
                <Link href="/categories" class="font-semibold underline hover:text-amber-900">
                    Create a category first
                </Link>
                .
            </div>

            <div class="rounded-xl border border-blue-200 bg-blue-50/70 p-4 text-xs text-blue-900">
                <div class="flex items-start gap-2.5">
                    <Info class="mt-0.5 size-4 shrink-0 text-blue-600" />
                    <p>
                        New products start with <span class="font-semibold">0 current stock</span>. Initial and
                        subsequent stock quantities are recorded exclusively through
                        <Link href="/stock-in" class="font-semibold underline hover:text-blue-950">Stock In</Link>
                        transactions so every unit has an immutable audit trail.
                    </p>
                </div>
            </div>

            <form class="space-y-5 rounded-xl border border-slate-200 bg-white p-6 shadow-2xs" @submit.prevent="submit">
                <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                    <FormInput
                        id="sku"
                        v-model="form.sku"
                        label="SKU"
                        placeholder="e.g. ELEC-001"
                        :error="form.errors.sku"
                        :disabled="form.processing"
                        required
                    />

                    <FormSelect
                        id="category_id"
                        v-model="form.category_id"
                        label="Category"
                        placeholder="Select a category"
                        :options="categoryOptions"
                        :error="form.errors.category_id"
                        :disabled="form.processing || categories.length === 0"
                        required
                    />
                </div>

                <FormInput
                    id="name"
                    v-model="form.name"
                    label="Product Name"
                    placeholder="e.g. Wireless Barcode Scanner"
                    :error="form.errors.name"
                    :disabled="form.processing"
                    required
                />

                <div class="grid grid-cols-1 gap-5 sm:grid-cols-3">
                    <FormInput
                        id="unit"
                        v-model="form.unit"
                        label="Unit"
                        placeholder="pcs, box, kg"
                        :error="form.errors.unit"
                        :disabled="form.processing"
                        required
                    />

                    <FormInput
                        id="minimum_stock"
                        v-model="form.minimum_stock"
                        label="Minimum Stock"
                        type="number"
                        placeholder="0"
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
                        placeholder="Optional specifications or storage notes"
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
                        :disabled="form.processing || categories.length === 0"
                        class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        <Loader2 v-if="form.processing" class="size-4 animate-spin" />
                        <Save v-else class="size-4" />
                        <span>{{ form.processing ? 'Saving...' : 'Save Product' }}</span>
                    </button>
                </div>
            </form>
        </div>
    </AppLayout>
</template>
