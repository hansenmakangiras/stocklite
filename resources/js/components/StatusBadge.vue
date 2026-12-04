<script setup lang="ts">
import { computed } from 'vue';

interface Props {
    label: string;
    tone?: 'success' | 'danger' | 'warning' | 'info' | 'neutral';
}

const props = withDefaults(defineProps<Props>(), {
    tone: 'neutral',
});

const toneClasses = computed(() => {
    switch (props.tone) {
        case 'success':
            return 'border-emerald-200 bg-emerald-50 text-emerald-700';
        case 'danger':
            return 'border-rose-200 bg-rose-50 text-rose-700';
        case 'warning':
            return 'border-amber-200 bg-amber-50 text-amber-700';
        case 'info':
            return 'border-blue-200 bg-blue-50 text-blue-700';
        default:
            return 'border-slate-200 bg-slate-100 text-slate-700';
    }
});
</script>

<template>
    <span :class="['inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-medium', toneClasses]">
        {{ label }}
    </span>
</template>
