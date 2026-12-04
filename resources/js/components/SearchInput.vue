<script setup lang="ts">
import { Search, X } from '@lucide/vue';

interface Props {
    modelValue: string;
    placeholder?: string;
    ariaLabel?: string;
}

withDefaults(defineProps<Props>(), {
    placeholder: 'Search...',
    ariaLabel: 'Search',
});

const emit = defineEmits<{
    'update:modelValue': [value: string];
    clear: [];
}>();

function onInput(event: Event) {
    const target = event.target as HTMLInputElement;
    emit('update:modelValue', target.value);
}

function clearSearch() {
    emit('update:modelValue', '');
    emit('clear');
}
</script>

<template>
    <div class="relative w-full">
        <Search class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" />
        <input
            type="search"
            :value="modelValue"
            :placeholder="placeholder"
            :aria-label="ariaLabel"
            class="block w-full rounded-lg border border-slate-300 bg-white py-2 pr-9 pl-9 text-sm text-slate-900 shadow-2xs transition placeholder:text-slate-400 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15 focus:outline-none"
            @input="onInput"
        />
        <button
            v-if="modelValue"
            type="button"
            aria-label="Clear search"
            class="absolute top-1/2 right-2.5 -translate-y-1/2 rounded p-0.5 text-slate-400 transition hover:bg-slate-100 hover:text-slate-600"
            @click="clearSearch"
        >
            <X class="size-3.5" />
        </button>
    </div>
</template>
