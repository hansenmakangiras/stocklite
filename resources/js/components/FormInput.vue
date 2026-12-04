<script setup lang="ts">
interface Props {
    id: string;
    label: string;
    modelValue: string;
    type?: string;
    name?: string;
    placeholder?: string;
    autocomplete?: string;
    error?: string;
    required?: boolean;
    disabled?: boolean;
}

withDefaults(defineProps<Props>(), {
    type: 'text',
    required: false,
    disabled: false,
});

const emit = defineEmits<{
    'update:modelValue': [value: string];
}>();

function onInput(event: Event) {
    const target = event.target as HTMLInputElement;
    emit('update:modelValue', target.value);
}
</script>

<template>
    <div class="space-y-1.5">
        <label :for="id" class="block text-sm font-medium text-slate-700">
            {{ label }}
            <span v-if="required" class="text-rose-500">*</span>
        </label>
        <input
            :id="id"
            :name="name ?? id"
            :type="type"
            :value="modelValue"
            :placeholder="placeholder"
            :autocomplete="autocomplete"
            :required="required"
            :disabled="disabled"
            :aria-invalid="Boolean(error)"
            :class="[
                'block w-full rounded-lg border bg-white px-3.5 py-2 text-sm text-slate-900 shadow-2xs transition placeholder:text-slate-400 focus:outline-none disabled:cursor-not-allowed disabled:bg-slate-50 disabled:text-slate-500',
                error
                    ? 'border-rose-300 focus:border-rose-500 focus:ring-2 focus:ring-rose-500/15'
                    : 'border-slate-300 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/15',
            ]"
            @input="onInput"
        />
        <p v-if="error" class="text-xs font-medium text-rose-600">{{ error }}</p>
    </div>
</template>
