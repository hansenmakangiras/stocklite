<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { Package } from '@lucide/vue';
import { computed } from 'vue';
import type { AppPageProps } from '@/types';

interface Props {
    title: string;
    subtitle?: string;
}

defineProps<Props>();

const page = usePage<AppPageProps>();
const appName = computed(() => page.props.name || 'StockLite');
</script>

<template>
    <div class="flex min-h-screen flex-col justify-center bg-slate-50 px-4 py-12 sm:px-6 lg:px-8">
        <div class="mx-auto w-full max-w-md">
            <div class="flex flex-col items-center text-center">
                <div class="flex size-11 items-center justify-center rounded-xl bg-blue-600 text-white shadow-xs">
                    <Package class="size-5" />
                </div>
                <p class="mt-3 text-xs font-semibold tracking-wider text-blue-600 uppercase">{{ appName }}</p>
                <h1 class="mt-1 text-2xl font-bold tracking-tight text-slate-900">{{ title }}</h1>
                <p v-if="subtitle" class="mt-1 text-sm text-slate-500">{{ subtitle }}</p>
            </div>

            <div class="mt-8 rounded-2xl border border-slate-200 bg-white p-6 shadow-xs sm:p-8">
                <slot />
            </div>
        </div>
    </div>
</template>
