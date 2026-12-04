<script setup lang="ts">
import { Inbox } from '@lucide/vue';

interface Props {
    title: string;
    description?: string;
}

defineProps<Props>();
</script>

<template>
    <div class="flex flex-col items-center justify-center px-6 py-12 text-center">
        <div class="flex size-12 items-center justify-center rounded-full bg-slate-100 text-slate-500">
            <slot name="icon">
                <Inbox class="size-5" />
            </slot>
        </div>
        <h3 class="mt-3 text-sm font-semibold text-slate-900">{{ title }}</h3>
        <p v-if="description" class="mt-1 max-w-sm text-xs text-slate-500">{{ description }}</p>
        <div v-if="$slots.action" class="mt-4">
            <slot name="action" />
        </div>
    </div>
</template>
