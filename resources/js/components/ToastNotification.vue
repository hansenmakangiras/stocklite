<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { AlertCircle, CheckCircle2, Info, X } from '@lucide/vue';
import { onBeforeUnmount, ref, watch } from 'vue';
import type { ToastMessage } from '@/types';

const page = usePage();
const visibleToast = ref<ToastMessage | null>(null);
let dismissTimer: ReturnType<typeof setTimeout> | null = null;

function isToastMessage(value: unknown): value is ToastMessage {
    if (!value || typeof value !== 'object') return false;
    const candidate = value as Record<string, unknown>;
    return (
        (candidate.type === 'success' || candidate.type === 'error' || candidate.type === 'info') &&
        typeof candidate.message === 'string'
    );
}

function clearTimer() {
    if (dismissTimer) {
        clearTimeout(dismissTimer);
        dismissTimer = null;
    }
}

function showToast(toast: ToastMessage) {
    clearTimer();
    visibleToast.value = toast;
    dismissTimer = setTimeout(() => {
        visibleToast.value = null;
    }, 4500);
}

function dismiss() {
    clearTimer();
    visibleToast.value = null;
}

watch(
    () => page.flash?.toast,
    (incoming) => {
        if (isToastMessage(incoming)) {
            showToast(incoming);
        } else if (typeof incoming === 'string' && incoming.length > 0) {
            showToast({ type: 'info', message: incoming });
        }
    },
    { immediate: true },
);

onBeforeUnmount(() => {
    clearTimer();
});
</script>

<template>
    <div v-if="visibleToast" role="status" aria-live="polite" class="fixed right-4 bottom-4 z-50 w-full max-w-sm">
        <div
            :class="[
                'flex items-start gap-3 rounded-xl border px-4 py-3 shadow-lg',
                visibleToast.type === 'success'
                    ? 'border-emerald-200 bg-emerald-50 text-emerald-900'
                    : visibleToast.type === 'error'
                      ? 'border-rose-200 bg-rose-50 text-rose-900'
                      : 'border-blue-200 bg-blue-50 text-blue-900',
            ]"
        >
            <CheckCircle2 v-if="visibleToast.type === 'success'" class="mt-0.5 size-4 shrink-0 text-emerald-600" />
            <AlertCircle v-else-if="visibleToast.type === 'error'" class="mt-0.5 size-4 shrink-0 text-rose-600" />
            <Info v-else class="mt-0.5 size-4 shrink-0 text-blue-600" />

            <p class="flex-1 text-sm font-medium">{{ visibleToast.message }}</p>

            <button
                type="button"
                aria-label="Dismiss notification"
                class="shrink-0 rounded p-0.5 opacity-60 transition hover:bg-black/5 hover:opacity-100"
                @click="dismiss"
            >
                <X class="size-4" />
            </button>
        </div>
    </div>
</template>
