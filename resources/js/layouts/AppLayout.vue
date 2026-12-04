<script setup lang="ts">
import { ref } from 'vue';
import Header from '@/components/Header.vue';
import Sidebar from '@/components/Sidebar.vue';
import ToastNotification from '@/components/ToastNotification.vue';

interface Props {
    title: string;
    subtitle?: string;
}

defineProps<Props>();

const sidebarOpen = ref(false);
</script>

<template>
    <div class="flex min-h-screen bg-slate-50 text-slate-900">
        <Sidebar :open="sidebarOpen" @close="sidebarOpen = false" />

        <div class="flex min-w-0 flex-1 flex-col">
            <Header :title="title" :subtitle="subtitle" @toggle-sidebar="sidebarOpen = !sidebarOpen">
                <template v-if="$slots.actions" #actions>
                    <slot name="actions" />
                </template>
            </Header>

            <main class="flex-1 px-4 py-6 sm:px-6 lg:px-8">
                <div class="mx-auto max-w-7xl">
                    <slot />
                </div>
            </main>
        </div>

        <ToastNotification />
    </div>
</template>
