<script setup lang="ts">
import { Loader2 } from '@lucide/vue';

interface Props {
    label?: string;
}

withDefaults(defineProps<Props>(), {
    label: 'Loading data...',
});
</script>

<template>
    <div class="flex items-center justify-center gap-2.5 px-6 py-10 text-sm text-slate-500">
        <Loader2 class="size-4 animate-spin text-blue-600" />
        <span>{{ label }}</span>
    </div>
</template>
