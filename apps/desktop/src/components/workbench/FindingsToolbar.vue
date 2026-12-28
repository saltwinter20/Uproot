<script setup lang="ts">
import { computed } from 'vue'
import { SlidersHorizontal, X } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { EffectiveStrength, FindingFilter, FindingStats, Strength } from '@/types/view'

const props = defineProps<{
  targetModeActive: boolean
  effectiveStrength: EffectiveStrength
  strengthCounts: Record<Strength, number>
  findingsFilter: FindingFilter
  findingsQuery: string
  hasActiveFilter: boolean
  showFilterMenu: boolean
  stats: FindingStats
  runUninstallers: boolean
  createRestorePoint: boolean
}>()

const emit = defineEmits<{
  'change-strength': [strength: Strength]
  'select-all': []
  'clear-selection': []
  'update:findingsFilter': [filter: FindingFilter]
  'toggle-filter': [filter: FindingFilter]
  'update:findingsQuery': [value: string]
  'reset-filters': []
  'update:showFilterMenu': [value: boolean]
  'update:runUninstallers': [value: boolean]
  'update:createRestorePoint': [value: boolean]
}>()

const strengthHint = computed(() => {
  if (props.effectiveStrength === 'conservative') {
    return t('保守：仅本体与自启 ({count})', { count: props.strengthCounts.conservative })
  }
  if (props.effectiveStrength === 'standard') {
    return t('标准：+服务/进程/源头 ({count})', { count: props.strengthCounts.standard })
  }
  if (props.effectiveStrength === 'thorough') {
    return t('彻底：+全部缓存与残留 ({count})', { count: props.strengthCounts.thorough })
  }
  return t('自定义勾选：当前已选 {count} 项', { count: props.stats.selected })
})
</script>

<template>
  <div class="space-y-2">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-3">
        <!-- Target strength segmented control with honest custom state -->
        <div v-if="targetModeActive" class="flex flex-wrap items-center gap-2">
          <div class="inline-flex rounded-lg border bg-muted/60 p-0.5 text-xs">
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              :class="effectiveStrength === 'conservative' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('change-strength', 'conservative')"
            >{{ t('保守') }} <span class="font-mono text-muted-foreground">{{ strengthCounts.conservative }}</span></button>
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              :class="effectiveStrength === 'standard' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('change-strength', 'standard')"
            >{{ t('标准') }} <span class="font-mono text-muted-foreground">{{ strengthCounts.standard }}</span></button>
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              :class="effectiveStrength === 'thorough' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('change-strength', 'thorough')"
            >{{ t('彻底') }} <span class="font-mono text-muted-foreground">{{ strengthCounts.thorough }}</span></button>
          </div>
          <Badge v-if="effectiveStrength === 'custom'" variant="info">{{ t('自定义') }}</Badge>
        </div>

        <div v-else class="flex items-center gap-2 text-xs">
          <button type="button" class="cursor-pointer font-medium text-foreground underline-offset-2 hover:underline" @click="emit('select-all')">{{ t('全选可删') }}</button>
          <span class="text-border" aria-hidden="true">|</span>
          <button type="button" class="cursor-pointer text-muted-foreground hover:text-foreground" @click="emit('clear-selection')">{{ t('清空') }}</button>
        </div>

        <!-- Filter tabs -->
        <div class="flex flex-wrap items-center gap-1 text-xs">
          <button
            type="button"
            class="h-7 cursor-pointer rounded-md px-2.5 transition-[background-color,color] duration-150 tabular-nums"
            :class="findingsFilter === 'all' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:bg-muted/60 hover:text-foreground'"
            @click="emit('update:findingsFilter', 'all')"
          >{{ t('全部') }} <span class="ml-1 font-mono text-muted-foreground">{{ stats.total }}</span></button>
          <button
            v-if="stats.removable !== stats.total"
            type="button"
            class="h-7 cursor-pointer rounded-md px-2.5 transition-[background-color,color] duration-150 tabular-nums"
            :class="findingsFilter === 'removable' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:bg-muted/60 hover:text-foreground'"
            @click="emit('toggle-filter', 'removable')"
          >{{ t('可删') }} <span class="ml-1 font-mono text-muted-foreground">{{ stats.removable }}</span></button>
          <button
            v-if="stats.protected > 0"
            type="button"
            class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 transition-[background-color,color] duration-150 tabular-nums"
            :class="findingsFilter === 'protected' ? 'bg-success/12 font-medium text-success' : 'text-muted-foreground hover:bg-success/8 hover:text-success'"
            @click="emit('toggle-filter', 'protected')"
          >
            <span class="h-1.5 w-1.5 rounded-full bg-success" aria-hidden="true" />
            <span>{{ t('受保护') }}</span>
            <span class="font-mono">{{ stats.protected }}</span>
          </button>
          <button
            v-if="stats.safemode > 0"
            type="button"
            class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 transition-[background-color,color] duration-150 tabular-nums"
            :class="findingsFilter === 'safemode' ? 'bg-destructive/12 font-medium text-destructive' : 'text-muted-foreground hover:bg-destructive/8 hover:text-destructive'"
            @click="emit('toggle-filter', 'safemode')"
          >
            <span class="h-1.5 w-1.5 rounded-full bg-destructive" aria-hidden="true" />
            <span>{{ t('安全模式') }}</span>
            <span class="font-mono">{{ stats.safemode }}</span>
          </button>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <div class="relative flex items-center">
          <input
            :value="findingsQuery"
            @input="emit('update:findingsQuery', eventInputValue($event))"
            type="text"
            :placeholder="t('搜索')"
            class="h-8 w-44 rounded-lg border border-input bg-card px-3 pr-7 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
          />
          <button
            v-if="findingsQuery"
            type="button"
            :aria-label="t('清空')"
            class="absolute right-1.5 cursor-pointer rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground"
            @click="emit('update:findingsQuery', '')"
          >
            <X class="h-3.5 w-3.5 stroke-[1.75]" />
          </button>
        </div>

        <!-- View filter popover ONLY (execution options live openly below) -->
        <div class="relative" @click.stop>
          <Button
            variant="outline"
            size="sm"
            :class="(findingsFilter === 'high' || findingsFilter === 'selected') && 'border-brand text-brand'"
            @click="emit('update:showFilterMenu', !showFilterMenu)"
          >
            <SlidersHorizontal class="h-3.5 w-3.5 stroke-[1.6]" />
            <span>{{ t('过滤条件') }}</span>
          </Button>
          <Transition name="popover-pop">
            <div
              v-if="showFilterMenu"
              class="absolute right-0 top-10 z-30 w-52 space-y-1 rounded-xl border bg-popover p-2 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)]"
            >
              <button
                type="button"
                class="flex h-8 w-full cursor-pointer items-center justify-between rounded-lg px-2 transition-colors hover:bg-accent"
                :class="findingsFilter === 'high' && 'bg-accent font-medium text-foreground'"
                @click="emit('toggle-filter', 'high')"
              >
                <span>{{ t('仅看高置信') }}</span>
                <span class="font-mono text-muted-foreground tabular-nums">{{ stats.high }}</span>
              </button>
              <button
                type="button"
                class="flex h-8 w-full cursor-pointer items-center justify-between rounded-lg px-2 transition-colors hover:bg-accent"
                :class="findingsFilter === 'selected' && 'bg-accent font-medium text-foreground'"
                @click="emit('toggle-filter', 'selected')"
              >
                <span>{{ t('仅看已勾选') }}</span>
                <span class="font-mono text-muted-foreground tabular-nums">{{ stats.selected }}</span>
              </button>
              <button
                v-if="hasActiveFilter"
                type="button"
                class="flex h-8 w-full cursor-pointer items-center rounded-lg px-2 text-left text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                @click="emit('reset-filters'); emit('update:showFilterMenu', false)"
              >
                {{ t('清除筛选') }}
              </button>
            </div>
          </Transition>
        </div>
      </div>
    </div>

    <!-- Transparent strength hint + openly visible execution options -->
    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg border bg-muted/30 px-3 py-2 text-xs">
      <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground tabular-nums">
        <span v-if="targetModeActive">{{ strengthHint }}</span>
        <span v-if="stats.lowRemovable > 0" class="text-warning">
          {{ t('已有 {count} 项低置信疑似项未自动勾选', { count: stats.lowRemovable }) }}
        </span>
      </div>
      <div class="flex flex-wrap items-center gap-4 text-secondary-foreground">
        <span class="text-muted-foreground">{{ t('执行选项') }}:</span>
        <label class="flex cursor-pointer items-center gap-1.5">
          <Checkbox :model-value="runUninstallers" @update:model-value="(v) => emit('update:runUninstallers', v)" />
          <span>{{ t('优先调用原卸载器') }}</span>
        </label>
        <label class="flex cursor-pointer items-center gap-1.5">
          <Checkbox :model-value="createRestorePoint" @update:model-value="(v) => emit('update:createRestorePoint', v)" />
          <span>{{ t('创建系统还原点') }}</span>
        </label>
      </div>
    </div>
  </div>
</template>
