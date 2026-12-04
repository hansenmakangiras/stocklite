<script setup lang="ts">
interface Props {
    title: string;
    value: string | number;
    hint?: string;
    tone?: 'neutral' | 'blue' | 'emerald' | 'amber';
}

const props = withDefaults(defineProps<Props>(), {
    tone: 'neutral',
});

const toneClasses: Record<NonNullable<Props['tone']>, string> = {
    neutral: 'bg-slate-100 text-slate-700',
    blue: 'bg-blue-50 text-blue-600',
    emerald: 'bg-emerald-50 text-emerald-600',
    amber: 'bg-amber-50 text-amber-600',
};
</script>

<template>
    <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-2xs">
        <div class="flex items-start justify-between gap-3">
            <div>
                <p class="text-xs font-medium tracking-wide text-slate-500 uppercase">{{ title }}</p>
                <p class="mt-2 text-2xl font-semibold tracking-tight text-slate-900">{{ value }}</p>
            </div>
            <div
                v-if="$slots.icon"
                :class="['flex size-10 shrink-0 items-center justify-center rounded-lg', toneClasses[props.tone]]"
            >
                <slot name="icon" />
            </div>
        </div>
        <p v-if="hint" class="mt-3 text-xs text-slate-500">{{ hint }}</p>
    </div>
</template>
