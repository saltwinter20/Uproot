<script setup lang="ts">
import { SlidersHorizontal, X } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { FindingFilter, FindingStats, Strength } from '@/types/view'

defineProps<{
  targetModeActive: boolean
  targetStrength: Strength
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
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div class="flex flex-wrap items-center gap-3">
      <!-- Target strength segmented control -->
      <div v-if="targetModeActive" class="inline-flex rounded-lg border bg-muted/60 p-0.5 text-xs">
        <button
          type="button"
          class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="targetStrength === 'conservative' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'conservative')"
        >{{ t('保守') }}</button>
        <button
          type="button"
          class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="targetStrength === 'standard' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'standard')"
        >{{ t('标准') }}</button>
        <button
          type="button"
          class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="targetStrength === 'thorough' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'thorough')"
        >{{ t('彻底') }}</button>
      </div>
      <div v-else class="flex items-center gap-2 text-xs">
        <button type="button" class="cursor-pointer font-medium text-foreground underline-offset-2 hover:underline" @click="emit('select-all')">{{ t('全选可删') }}</button>
        <span class="text-border" aria-hidden="true">|</span>
        <button type="button" class="cursor-pointer text-muted-foreground hover:text-foreground" @click="emit('clear-selection')">{{ t('清空') }}</button>
      </div>

      <!-- Minimal filter tabs using unified semantic tokens -->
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
          class="h-8 w-48 rounded-lg border border-input bg-card px-3 pr-7 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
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

      <!-- Options popover for secondary filters & cleanup options -->
      <div class="relative" @click.stop>
        <Button
          variant="outline"
          size="sm"
          :class="(findingsFilter === 'high' || findingsFilter === 'selected') && 'border-brand text-brand'"
          @click="emit('update:showFilterMenu', !showFilterMenu)"
        >
          <SlidersHorizontal class="h-3.5 w-3.5 stroke-[1.6]" />
          <span>{{ t('选项') }}</span>
        </Button>
        <Transition name="popover-pop">
          <div
            v-if="showFilterMenu"
            class="absolute right-0 top-10 z-30 w-60 space-y-3 rounded-xl border bg-popover p-3 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)]"
          >
            <div class="space-y-1">
              <div class="px-2 pb-1 font-medium text-muted-foreground">{{ t('过滤条件') }}</div>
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
            <div class="space-y-2 border-t pt-3">
              <div class="px-2 font-medium text-muted-foreground">{{ t('清理选项') }}</div>
              <label class="flex cursor-pointer items-center gap-2 px-2 py-0.5">
                <Checkbox :model-value="runUninstallers" @update:model-value="(v) => emit('update:runUninstallers', v)" />
                <span>{{ t('优先调用原卸载器') }}</span>
              </label>
              <label class="flex cursor-pointer items-center gap-2 px-2 py-0.5">
                <Checkbox :model-value="createRestorePoint" @update:model-value="(v) => emit('update:createRestorePoint', v)" />
                <span>{{ t('创建系统还原点') }}</span>
              </label>
            </div>
          </div>
        </Transition>
      </div>
    </div>
  </div>
</template>
