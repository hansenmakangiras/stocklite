<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Calendar, LogOut, Mail, ShieldCheck, User as UserIcon } from '@lucide/vue';
import { computed } from 'vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { AppPageProps } from '@/types';

interface Props {
    joinedAt: string;
}

const props = defineProps<Props>();

const page = usePage<AppPageProps>();
const user = computed(() => page.props.auth.user);

const formattedJoinedAt = computed(() => {
    const parsed = new Date(props.joinedAt);
    if (Number.isNaN(parsed.getTime())) return props.joinedAt;
    return parsed.toLocaleDateString('en-US', {
        year: 'numeric',
        month: 'long',
        day: 'numeric',
    });
});
</script>

<template>
    <AppLayout title="Profile" subtitle="Authenticated account details and session controls">
        <div class="max-w-2xl space-y-6">
            <section class="rounded-xl border border-slate-200 bg-white p-6 shadow-2xs">
                <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                    <div class="flex items-center gap-4">
                        <div
                            class="flex size-14 items-center justify-center rounded-full bg-blue-50 text-blue-600 ring-1 ring-blue-200"
                        >
                            <UserIcon class="size-6" />
                        </div>
                        <div>
                            <h2 class="text-lg font-semibold text-slate-900">{{ user?.name }}</h2>
                            <p class="text-sm text-slate-500">{{ user?.email }}</p>
                        </div>
                    </div>

                    <span
                        class="inline-flex w-fit items-center gap-1.5 rounded-full border border-emerald-200 bg-emerald-50 px-3 py-1 text-xs font-medium text-emerald-700"
                    >
                        <ShieldCheck class="size-3.5" />
                        Authenticated Session
                    </span>
                </div>

                <dl class="mt-6 grid grid-cols-1 gap-4 border-t border-slate-100 pt-6 sm:grid-cols-2">
                    <div class="rounded-lg bg-slate-50 p-3.5">
                        <dt class="flex items-center gap-1.5 text-xs font-medium text-slate-500">
                            <Mail class="size-3.5" />
                            <span>Email Address</span>
                        </dt>
                        <dd class="mt-1 text-sm font-medium text-slate-900">{{ user?.email }}</dd>
                    </div>

                    <div class="rounded-lg bg-slate-50 p-3.5">
                        <dt class="flex items-center gap-1.5 text-xs font-medium text-slate-500">
                            <Calendar class="size-3.5" />
                            <span>Member Since</span>
                        </dt>
                        <dd class="mt-1 text-sm font-medium text-slate-900">{{ formattedJoinedAt }}</dd>
                    </div>
                </dl>
            </section>

            <section
                class="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-6 shadow-2xs sm:flex-row sm:items-center sm:justify-between"
            >
                <div>
                    <h3 class="text-sm font-semibold text-slate-900">Session Management</h3>
                    <p class="mt-0.5 text-xs text-slate-500">
                        Signing out clears your session, regenerates CSRF tokens, and wipes Inertia history cache.
                    </p>
                </div>

                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    class="inline-flex w-fit cursor-pointer items-center gap-2 rounded-lg border border-rose-200 bg-rose-50 px-4 py-2 text-sm font-medium text-rose-700 transition hover:bg-rose-100"
                >
                    <LogOut class="size-4" />
                    <span>Sign out</span>
                </Link>
            </section>
        </div>
    </AppLayout>
</template>
