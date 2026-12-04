<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { FolderTree, Loader2, Pencil, Plus, Trash2 } from '@lucide/vue';
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import DataTable from '@/components/DataTable.vue';
import EmptyState from '@/components/EmptyState.vue';
import FormInput from '@/components/FormInput.vue';
import Modal from '@/components/Modal.vue';
import Pagination from '@/components/Pagination.vue';
import SearchInput from '@/components/SearchInput.vue';
import StatusBadge from '@/components/StatusBadge.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { CategoryRow, Paginated } from '@/types';

interface Props {
    categories: Paginated<CategoryRow>;
    filters: {
        search: string;
        page: number;
    };
}

const props = defineProps<Props>();

const search = ref(props.filters.search ?? '');
const isNavigating = ref(false);
let searchTimer: ReturnType<typeof setTimeout> | null = null;

watch(
    () => props.filters.search,
    (value) => {
        if (value !== search.value) {
            search.value = value ?? '';
        }
    },
);

function applySearch(term: string) {
    isNavigating.value = true;
    router.get('/categories', term.trim() ? { search: term.trim() } : {}, {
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
        applySearch(value);
    }, 300);
});

onBeforeUnmount(() => {
    if (searchTimer) clearTimeout(searchTimer);
});

const showFormModal = ref(false);
const editingCategory = ref<CategoryRow | null>(null);

const form = useForm({
    name: '',
    description: '',
});

const modalTitle = computed(() => (editingCategory.value ? 'Edit Category' : 'New Category'));

function openCreateModal() {
    editingCategory.value = null;
    form.reset();
    form.clearErrors();
    showFormModal.value = true;
}

function openEditModal(category: CategoryRow) {
    editingCategory.value = category;
    form.name = category.name;
    form.description = category.description ?? '';
    form.clearErrors();
    showFormModal.value = true;
}

function closeFormModal() {
    showFormModal.value = false;
    form.clearErrors();
}

function submitForm() {
    if (editingCategory.value) {
        form.put(`/categories/${editingCategory.value.id}`, {
            preserveScroll: true,
            onSuccess: () => {
                closeFormModal();
            },
        });
    } else {
        form.post('/categories', {
            preserveScroll: true,
            onSuccess: () => {
                closeFormModal();
                form.reset();
            },
        });
    }
}

const deletingCategory = ref<CategoryRow | null>(null);
const isDeleting = ref(false);

function confirmDelete(category: CategoryRow) {
    deletingCategory.value = category;
}

function executeDelete() {
    if (!deletingCategory.value) return;
    isDeleting.value = true;
    router.delete(`/categories/${deletingCategory.value.id}`, {
        preserveScroll: true,
        onFinish: () => {
            isDeleting.value = false;
            deletingCategory.value = null;
        },
    });
}
</script>

<template>
    <AppLayout title="Categories" subtitle="Organize inventory items into logical product groups">
        <template #actions>
            <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white shadow-2xs transition hover:bg-blue-700"
                @click="openCreateModal"
            >
                <Plus class="size-4" />
                <span>Add Category</span>
            </button>
        </template>

        <DataTable :loading="isNavigating" :empty="categories.data.length === 0">
            <template #toolbar>
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div class="w-full sm:max-w-xs">
                        <SearchInput
                            v-model="search"
                            placeholder="Search category name or description..."
                            aria-label="Search categories"
                            @clear="applySearch('')"
                        />
                    </div>
                    <p class="text-xs text-slate-500">
                        Total categories:
                        <span class="font-semibold text-slate-800">{{ categories.total }}</span>
                    </p>
                </div>
            </template>

            <template #empty>
                <EmptyState
                    :title="filters.search ? 'No matching categories' : 'No categories yet'"
                    :description="
                        filters.search
                            ? 'Try adjusting your search query or clearing the filter.'
                            : 'Create your first category before adding products to your inventory.'
                    "
                >
                    <template #icon>
                        <FolderTree class="size-5" />
                    </template>
                    <template #action>
                        <button
                            v-if="!filters.search"
                            type="button"
                            class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-blue-700"
                            @click="openCreateModal"
                        >
                            <Plus class="size-4" />
                            <span>Create Category</span>
                        </button>
                    </template>
                </EmptyState>
            </template>

            <template #head>
                <tr>
                    <th scope="col" class="px-4 py-3 sm:px-5">Category</th>
                    <th scope="col" class="px-4 py-3 sm:px-5">Description</th>
                    <th scope="col" class="px-4 py-3 text-center sm:px-5">Products</th>
                    <th scope="col" class="px-4 py-3 text-right sm:px-5">Actions</th>
                </tr>
            </template>

            <template #body>
                <tr v-for="category in categories.data" :key="category.id" class="hover:bg-slate-50/70">
                    <td class="px-4 py-3.5 font-medium text-slate-900 sm:px-5">
                        {{ category.name }}
                    </td>
                    <td class="px-4 py-3.5 text-slate-600 sm:px-5">
                        <span v-if="category.description" class="line-clamp-2 max-w-md">{{
                            category.description
                        }}</span>
                        <span v-else class="text-slate-400 italic">No description</span>
                    </td>
                    <td class="px-4 py-3.5 text-center sm:px-5">
                        <StatusBadge
                            :label="`${category.products_count} ${category.products_count === 1 ? 'product' : 'products'}`"
                            :tone="category.products_count > 0 ? 'info' : 'neutral'"
                        />
                    </td>
                    <td class="px-4 py-3.5 text-right sm:px-5">
                        <div class="inline-flex items-center justify-end gap-1.5">
                            <button
                                type="button"
                                class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-50"
                                @click="openEditModal(category)"
                            >
                                <Pencil class="size-3.5" />
                                <span>Edit</span>
                            </button>
                            <button
                                type="button"
                                class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-rose-200 bg-rose-50 px-2.5 py-1.5 text-xs font-medium text-rose-700 transition hover:bg-rose-100"
                                @click="confirmDelete(category)"
                            >
                                <Trash2 class="size-3.5" />
                                <span>Delete</span>
                            </button>
                        </div>
                    </td>
                </tr>
            </template>

            <template #footer>
                <Pagination
                    :links="categories.links"
                    :from="categories.from"
                    :to="categories.to"
                    :total="categories.total"
                />
            </template>
        </DataTable>

        <Modal
            :open="showFormModal"
            :title="modalTitle"
            description="Category names must be unique across the catalog."
            @close="closeFormModal"
        >
            <form id="category-form" class="space-y-4" @submit.prevent="submitForm">
                <FormInput
                    id="category-name"
                    v-model="form.name"
                    name="name"
                    label="Category name"
                    placeholder="e.g. Electronics, Office Supplies"
                    :error="form.errors.name"
                    :disabled="form.processing"
                    required
                />

                <div class="space-y-1.5">
                    <label for="category-description" class="block text-sm font-medium text-slate-700">
                        Description
                    </label>
                    <textarea
                        id="category-description"
                        v-model="form.description"
                        name="description"
                        rows="3"
                        :disabled="form.processing"
                        placeholder="Optional summary of items in this category"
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
            </form>

            <template #footer>
                <button
                    type="button"
                    class="cursor-pointer rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
                    :disabled="form.processing"
                    @click="closeFormModal"
                >
                    Cancel
                </button>
                <button
                    type="submit"
                    form="category-form"
                    :disabled="form.processing"
                    class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-xs font-semibold text-white transition hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-60"
                >
                    <Loader2 v-if="form.processing" class="size-3.5 animate-spin" />
                    <span>{{ editingCategory ? 'Save Changes' : 'Create Category' }}</span>
                </button>
            </template>
        </Modal>

        <Modal
            :open="Boolean(deletingCategory)"
            title="Delete Category"
            max-width="sm"
            @close="deletingCategory = null"
        >
            <div class="space-y-3 text-sm text-slate-600">
                <p>
                    Are you sure you want to delete
                    <span class="font-semibold text-slate-900">{{ deletingCategory?.name }}</span>?
                </p>
                <div
                    v-if="deletingCategory && deletingCategory.products_count > 0"
                    class="rounded-lg border border-amber-200 bg-amber-50 p-3 text-xs text-amber-800"
                >
                    This category currently has
                    <strong>{{ deletingCategory.products_count }}</strong>
                    assigned product(s) and cannot be removed until those products are reassigned or deleted.
                </div>
            </div>

            <template #footer>
                <button
                    type="button"
                    class="cursor-pointer rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-50"
                    :disabled="isDeleting"
                    @click="deletingCategory = null"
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
                    <span>Delete Category</span>
                </button>
            </template>
        </Modal>
    </AppLayout>
</template>
