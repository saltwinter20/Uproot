<script setup lang="ts">
import { LayoutGroup, Motion } from 'motion-v'
import { Check, ChevronRight } from 'lucide-vue-next'
import Tooltip from '@/components/ui/Tooltip.vue'
import { t } from '@/lib/i18n'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'

defineProps<{
  title: string
  showStepper: boolean
  steps: { n: number; label: string; enabled: boolean }[]
  workflowStep: number
  verifyStepWarning: boolean
}>()

const emit = defineEmits<{
  'select-step': [step: number]
}>()
</script>

<template>
  <div :class="showStepper && 'flex h-12 shrink-0 items-center justify-center border-b bg-card'">
    <div class="sr-only">
      <h1 class="truncate text-[15px] font-semibold text-foreground">
        {{ title }}
      </h1>
    </div>

    <div class="flex items-center justify-center">
      <LayoutGroup v-if="showStepper" id="header-stepper">
        <nav
          class="hidden items-center gap-2 text-[13px] md:flex"
          :aria-label="t('工作台步骤')"
        >
          <template v-for="(step, idx) in steps" :key="step.n">
            <Tooltip :text="step.enabled ? step.label : ''" side="bottom">
              <button
                type="button"
                :disabled="!step.enabled"
                :aria-current="step.n === workflowStep ? 'step' : undefined"
                @click="emit('select-step', step.n)"
                :class="[
                  'relative flex items-center gap-2 rounded-full px-2.5 py-1 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
                  step.enabled ? 'cursor-pointer hover:bg-accent/70' : 'cursor-default',
                ]"
              >
                <span
                  class="relative z-10 flex h-5 w-5 items-center justify-center rounded-full text-[12px] font-semibold tabular-nums transition-colors"
                  :class="
                    step.n < workflowStep
                      ? 'bg-success/14 text-success'
                      : step.n === 4 && verifyStepWarning
                        ? 'bg-warning/15 text-warning'
                        : step.n === workflowStep
                          ? 'bg-brand text-brand-foreground'
                          : 'bg-muted text-muted-foreground'
                  "
                >
                  <Motion
                    v-if="step.n < workflowStep"
                    :initial="{ scale: 0.55, opacity: 0 }"
                    :animate="{ scale: 1, opacity: 1 }"
                    :transition="MOTION_SPRING_SNAPPY"
                    class="flex items-center justify-center"
                  >
                    <Check class="h-3 w-3 stroke-[2.6]" />
                  </Motion>
                  <span v-else-if="step.n === 4 && verifyStepWarning">!</span>
                  <span v-else>{{ step.n }}</span>
                </span>
                <span
                  class="relative z-10 whitespace-nowrap"
                  :class="
                    step.n === 4 && verifyStepWarning
                      ? 'font-medium text-warning'
                      : step.n === workflowStep
                        ? 'font-semibold text-foreground'
                        : step.n < workflowStep
                          ? 'font-medium text-secondary-foreground'
                          : 'text-muted-foreground'
                  "
                >{{ step.label }}</span>
              </button>
            </Tooltip>
            <ChevronRight
              v-if="idx < steps.length - 1"
              class="h-3.5 w-3.5 shrink-0 stroke-[1.5] text-muted-foreground/55"
            />
          </template>
        </nav>
      </LayoutGroup>
    </div>
  </div>
</template>
