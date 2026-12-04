<script setup lang="ts">
import { X } from '@lucide/vue';
import { onBeforeUnmount, onMounted, watch } from 'vue';

interface Props {
    open: boolean;
    title: string;
    description?: string;
    maxWidth?: 'sm' | 'md' | 'lg';
}

const props = withDefaults(defineProps<Props>(), {
    maxWidth: 'md',
});

const emit = defineEmits<{
    close: [];
}>();

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && props.open) {
        emit('close');
    }
}

watch(
    () => props.open,
    (isOpen) => {
        if (typeof document === 'undefined') return;
        document.body.style.overflow = isOpen ? 'hidden' : '';
    },
);

onMounted(() => {
    window.addEventListener('keydown', onKeydown);
});

onBeforeUnmount(() => {
    window.removeEventListener('keydown', onKeydown);
    if (typeof document !== 'undefined') {
        document.body.style.overflow = '';
    }
});

const widthClass = {
    sm: 'max-w-md',
    md: 'max-w-lg',
    lg: 'max-w-2xl',
};
</script>

<template>
    <Teleport to="body">
        <div
            v-if="open"
            class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4 backdrop-blur-[1px]"
            role="dialog"
            aria-modal="true"
            :aria-label="title"
            @click.self="emit('close')"
        >
            <div :class="['w-full rounded-xl border border-slate-200 bg-white shadow-xl', widthClass[maxWidth]]">
                <div class="flex items-start justify-between border-b border-slate-200 px-5 py-4">
                    <div>
                        <h2 class="text-base font-semibold text-slate-900">{{ title }}</h2>
                        <p v-if="description" class="mt-0.5 text-xs text-slate-500">{{ description }}</p>
                    </div>
                    <button
                        type="button"
                        aria-label="Close modal"
                        class="rounded-md p-1 text-slate-400 transition hover:bg-slate-100 hover:text-slate-600"
                        @click="emit('close')"
                    >
                        <X class="size-4" />
                    </button>
                </div>

                <div class="px-5 py-4">
                    <slot />
                </div>

                <div
                    v-if="$slots.footer"
                    class="flex items-center justify-end gap-2.5 border-t border-slate-100 px-5 py-3.5"
                >
                    <slot name="footer" />
                </div>
            </div>
        </div>
    </Teleport>
</template>
