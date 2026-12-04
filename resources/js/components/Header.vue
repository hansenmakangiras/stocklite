<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Menu, User } from '@lucide/vue';
import { computed } from 'vue';
import type { AppPageProps } from '@/types';

interface Props {
    title: string;
    subtitle?: string;
}

defineProps<Props>();

const emit = defineEmits<{
    'toggle-sidebar': [];
}>();

const page = usePage<AppPageProps>();
const authUser = computed(() => page.props.auth.user);
</script>

<template>
    <header
        class="sticky top-0 z-20 flex h-16 items-center justify-between border-b border-slate-200 bg-white/95 px-4 backdrop-blur-xs sm:px-6"
    >
        <div class="flex items-center gap-3">
            <button
                type="button"
                class="rounded-lg border border-slate-200 p-2 text-slate-600 hover:bg-slate-50 hover:text-slate-900 lg:hidden"
                aria-label="Open navigation"
                @click="emit('toggle-sidebar')"
            >
                <Menu class="size-4" />
            </button>

            <div>
                <h1 class="text-base font-semibold tracking-tight text-slate-900 sm:text-lg">{{ title }}</h1>
                <p v-if="subtitle" class="text-xs text-slate-500">{{ subtitle }}</p>
            </div>
        </div>

        <div class="flex items-center gap-3">
            <slot name="actions" />
            <Link
                v-if="authUser"
                href="/profile"
                class="inline-flex items-center gap-2 rounded-full border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 transition hover:border-slate-300 hover:bg-slate-100"
            >
                <User class="size-3.5 text-blue-600" />
                <span class="hidden sm:inline">{{ authUser.name }}</span>
                <span class="sm:hidden">Profile</span>
            </Link>
        </div>
    </header>
</template>
