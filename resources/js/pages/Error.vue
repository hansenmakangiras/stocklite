<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

defineProps<Props>();
</script>

<template>
    <div class="flex min-h-screen items-center justify-center bg-slate-50 px-6 text-slate-900">
        <main class="w-full max-w-md rounded-xl border border-slate-200 bg-white p-8 text-center shadow-xs">
            <p class="text-xs font-semibold tracking-wider text-slate-400 uppercase">Error</p>
            <h1 class="mt-2 text-4xl font-bold tracking-tight text-slate-900">{{ error.status }}</h1>
            <p class="mt-2 text-sm text-slate-600">{{ error.message }}</p>
            <div class="mt-6">
                <Link
                    href="/"
                    class="inline-flex items-center rounded-lg bg-slate-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-slate-800"
                >
                    Back to Dashboard
                </Link>
            </div>
        </main>
    </div>
</template>
