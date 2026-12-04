<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ChevronLeft, ChevronRight } from '@lucide/vue';
import type { PaginationLink } from '@/types';

interface Props {
    links: PaginationLink[];
    from: number | null;
    to: number | null;
    total: number;
}

defineProps<Props>();

function isPrevious(label: string): boolean {
    return label.toLowerCase().includes('previous');
}

function isNext(label: string): boolean {
    return label.toLowerCase().includes('next');
}
</script>

<template>
    <div
        v-if="total > 0"
        class="flex flex-col items-center justify-between gap-3 border-t border-slate-200 bg-white px-4 py-3 sm:flex-row sm:px-5"
    >
        <p class="text-xs text-slate-500">
            Showing
            <span class="font-medium text-slate-700">{{ from ?? 0 }}</span>
            to
            <span class="font-medium text-slate-700">{{ to ?? 0 }}</span>
            of
            <span class="font-medium text-slate-700">{{ total }}</span>
            results
        </p>

        <nav v-if="links.length > 3" class="flex flex-wrap items-center gap-1" aria-label="Pagination">
            <template v-for="(link, index) in links" :key="`${index}-${link.label}`">
                <Link
                    v-if="link.url"
                    :href="link.url"
                    preserve-scroll
                    preserve-state
                    :aria-current="link.active ? 'page' : undefined"
                    :class="[
                        'inline-flex h-8 min-w-8 items-center justify-center rounded-md px-2.5 text-xs font-medium transition',
                        link.active
                            ? 'bg-blue-600 text-white shadow-2xs'
                            : 'border border-slate-200 bg-white text-slate-600 hover:bg-slate-50 hover:text-slate-900',
                    ]"
                >
                    <template v-if="isPrevious(link.label)">
                        <ChevronLeft class="size-3.5" />
                        <span class="sr-only sm:not-sr-only sm:ml-1">Prev</span>
                    </template>
                    <template v-else-if="isNext(link.label)">
                        <span class="sr-only sm:not-sr-only sm:mr-1">Next</span>
                        <ChevronRight class="size-3.5" />
                    </template>
                    <span v-else>{{ link.label }}</span>
                </Link>

                <span
                    v-else
                    class="inline-flex h-8 min-w-8 items-center justify-center rounded-md px-2 text-xs text-slate-400"
                >
                    <ChevronLeft v-if="isPrevious(link.label)" class="size-3.5" />
                    <ChevronRight v-else-if="isNext(link.label)" class="size-3.5" />
                    <span v-else>{{ link.label }}</span>
                </span>
            </template>
        </nav>
    </div>
</template>
