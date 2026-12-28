<script setup lang="ts">
import { Check, ChevronRight } from 'lucide-vue-next'

defineProps<{
  title: string
  subtitle?: string | null
  showStepper: boolean
  steps: { n: number; label: string; enabled: boolean }[]
  workflowStep: number
  verifyStepWarning: boolean
  toastMsg: string | null
}>()

const emit = defineEmits<{
  'select-step': [step: number]
}>()
</script>

<template>
  <header class="flex h-14 shrink-0 items-center justify-between gap-4 border-b bg-card px-6">
    <div class="flex min-w-0 items-center gap-4">
      <div class="flex min-w-0 items-baseline gap-2.5">
        <h1 class="shrink-0 text-base font-semibold text-foreground">
          {{ title }}
        </h1>
        <span v-if="subtitle" class="hidden truncate text-xs text-muted-foreground lg:inline">
          {{ subtitle }}
        </span>
      </div>
      <nav
        v-if="showStepper"
        class="hidden items-center gap-1 text-xs md:flex"
        aria-label="Workflow steps"
      >
        <template v-for="(step, idx) in steps" :key="step.n">
          <button
            type="button"
            :disabled="!step.enabled"
            @click="emit('select-step', step.n)"
            :class="[
              'flex items-center gap-1.5 rounded-md px-2 py-1 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
              step.enabled ? 'cursor-pointer hover:bg-accent' : 'cursor-default opacity-60',
            ]"
          >
            <span
              class="flex h-5 w-5 items-center justify-center rounded-full font-mono text-xs font-medium tabular-nums transition-colors"
              :class="
                step.n < workflowStep
                  ? 'bg-success/12 text-success ring-1 ring-success/30'
                  : step.n === 4 && verifyStepWarning
                    ? 'bg-warning/12 text-warning ring-1 ring-warning/35'
                    : step.n === workflowStep
                      ? 'bg-brand text-brand-foreground'
                      : 'bg-muted text-muted-foreground'
              "
            >
              <Check v-if="step.n < workflowStep" class="step-dot-done h-3 w-3 stroke-[2.25]" />
              <span v-else-if="step.n === 4 && verifyStepWarning">!</span>
              <span v-else>{{ step.n }}</span>
            </span>
            <span
              :class="
                step.n === 4 && verifyStepWarning
                  ? 'font-medium text-warning'
                  : step.n === workflowStep
                    ? 'font-medium text-foreground'
                    : step.n < workflowStep
                      ? 'text-secondary-foreground'
                      : 'text-muted-foreground'
              "
            >{{ step.label }}</span>
          </button>
          <ChevronRight v-if="idx < steps.length - 1" class="h-3.5 w-3.5 shrink-0 stroke-[1.5] text-muted-foreground" />
        </template>
      </nav>
    </div>
    <div class="flex shrink-0 items-center gap-2">
      <Transition name="badge-pop">
        <div
          v-if="toastMsg"
          :key="toastMsg"
          class="flex max-w-md items-center gap-2 rounded-lg border bg-secondary px-3 py-1 text-xs font-medium text-secondary-foreground"
        >
          <span class="h-1.5 w-1.5 shrink-0 rounded-full bg-success" aria-hidden="true" />
          <span class="truncate">{{ toastMsg }}</span>
        </div>
      </Transition>
    </div>
  </header>
</template>
