<script setup lang="ts">
import { Check, ChevronRight } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'

defineProps<{
  title: string
  showStepper: boolean
  steps: { n: number; label: string }[]
  workflowStep: number
  verifyStepWarning: boolean
  toastMsg: string | null
}>()
</script>

<template>
  <header class="flex h-14 shrink-0 items-center justify-between border-b bg-card/80 px-6 backdrop-blur">
    <div class="flex items-center gap-4">
      <h1 class="text-base font-semibold tracking-tight">
        {{ title }}
      </h1>
      <div
        v-if="showStepper"
        class="hidden items-center gap-1.5 text-xs md:flex"
      >
        <template v-for="(step, idx) in steps" :key="step.n">
          <div class="flex items-center gap-1.5">
            <span
              class="flex h-4.5 w-4.5 items-center justify-center rounded-full text-[10px] font-semibold transition-colors"
              :class="
                step.n < workflowStep
                  ? 'bg-emerald-500/15 text-emerald-700 ring-1 ring-emerald-500/30 dark:text-emerald-400'
                  : step.n === 4 && verifyStepWarning
                    ? 'bg-amber-500/15 text-amber-700 ring-1 ring-amber-500/35 dark:text-amber-400'
                    : step.n === workflowStep
                      ? 'bg-primary text-primary-foreground'
                      : 'bg-muted text-muted-foreground'
              "
            >
              <Check v-if="step.n < workflowStep" class="step-dot-done h-2.5 w-2.5 stroke-[3]" />
              <span v-else-if="step.n === 4 && verifyStepWarning">!</span>
              <span v-else>{{ step.n }}</span>
            </span>
            <span
              :class="
                step.n === 4 && verifyStepWarning
                  ? 'font-medium text-amber-700 dark:text-amber-400'
                  : step.n === workflowStep
                    ? 'font-medium text-foreground'
                    : step.n < workflowStep
                      ? 'text-foreground/75'
                      : 'text-muted-foreground'
              "
            >{{ step.label }}</span>
          </div>
          <ChevronRight v-if="idx < steps.length - 1" class="h-3 w-3 text-muted-foreground/45" />
        </template>
      </div>
    </div>
    <div class="flex items-center gap-2">
      <Transition name="badge-pop">
        <Badge v-if="toastMsg" :key="toastMsg" variant="success">{{ toastMsg }}</Badge>
      </Transition>
    </div>
  </header>
</template>
