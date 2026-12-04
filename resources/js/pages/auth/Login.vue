<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { Loader2, Lock } from '@lucide/vue';
import { computed } from 'vue';
import FormInput from '@/components/FormInput.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import type { AppPageProps } from '@/types';

const page = usePage<AppPageProps>();
const status = computed(() => page.props.status);

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

function submit() {
    form.post('/login', {
        onFinish: () => {
            form.reset('password');
        },
    });
}
</script>

<template>
    <AuthLayout title="Sign in to StockLite" subtitle="Enter your credentials to access your inventory workspace">
        <div
            v-if="status"
            class="mb-5 rounded-lg border border-emerald-200 bg-emerald-50 px-3.5 py-2.5 text-sm text-emerald-800"
        >
            {{ status }}
        </div>

        <form class="space-y-5" @submit.prevent="submit">
            <FormInput
                id="email"
                v-model="form.email"
                label="Email address"
                type="email"
                placeholder="you@example.com"
                autocomplete="email"
                :error="form.errors.email"
                :disabled="form.processing"
                required
            />

            <FormInput
                id="password"
                v-model="form.password"
                label="Password"
                type="password"
                placeholder="••••••••"
                autocomplete="current-password"
                :error="form.errors.password"
                :disabled="form.processing"
                required
            />

            <div class="flex items-center justify-between">
                <label class="inline-flex cursor-pointer items-center gap-2 text-sm text-slate-600">
                    <input
                        v-model="form.remember"
                        type="checkbox"
                        name="remember"
                        :disabled="form.processing"
                        class="size-4 rounded border-slate-300 text-blue-600 focus:ring-blue-500"
                    />
                    <span>Remember me</span>
                </label>
            </div>

            <button
                type="submit"
                :disabled="form.processing"
                class="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-blue-600 px-4 py-2.5 text-sm font-semibold text-white shadow-2xs transition hover:bg-blue-700 focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 focus:outline-none disabled:cursor-not-allowed disabled:opacity-60"
            >
                <Loader2 v-if="form.processing" class="size-4 animate-spin" />
                <Lock v-else class="size-4" />
                <span>{{ form.processing ? 'Signing in...' : 'Sign in' }}</span>
            </button>
        </form>

        <div class="mt-6 rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-3 text-xs text-slate-600">
            <p class="font-semibold text-slate-700">Seeded Learning Account</p>
            <p class="mt-1">
                Email: <code class="rounded bg-white px-1.5 py-0.5 font-mono text-slate-800">test@example.com</code> ·
                Password: <code class="rounded bg-white px-1.5 py-0.5 font-mono text-slate-800">password</code>
            </p>
        </div>
    </AuthLayout>
</template>
