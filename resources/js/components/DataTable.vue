<script setup lang="ts">
import LoadingState from '@/components/LoadingState.vue';

interface Props {
    loading?: boolean;
    empty?: boolean;
}

withDefaults(defineProps<Props>(), {
    loading: false,
    empty: false,
});
</script>

<template>
    <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-2xs">
        <div v-if="$slots.toolbar" class="border-b border-slate-200 bg-white px-4 py-3.5 sm:px-5">
            <slot name="toolbar" />
        </div>

        <div class="relative overflow-x-auto">
            <div
                v-if="loading"
                class="absolute inset-0 z-10 flex items-center justify-center bg-white/75 backdrop-blur-[1px]"
            >
                <LoadingState label="Updating results..." />
            </div>

            <div v-if="empty">
                <slot name="empty" />
            </div>

            <table v-else class="min-w-full divide-y divide-slate-200 text-left text-sm">
                <thead class="bg-slate-50/80 text-xs font-semibold tracking-wide text-slate-500 uppercase">
                    <slot name="head" />
                </thead>
                <tbody class="divide-y divide-slate-100 bg-white text-slate-700">
                    <slot name="body" />
                </tbody>
            </table>
        </div>

        <slot name="footer" />
    </div>
</template>
