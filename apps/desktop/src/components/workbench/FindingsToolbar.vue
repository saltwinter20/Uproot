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
      <div v-if="targetModeActive" class="inline-flex rounded-lg border bg-muted/40 p-0.5 text-xs">
        <button
          type="button"
          class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer"
          :class="targetStrength === 'conservative' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'conservative')"
        >{{ t('保守') }}</button>
        <button
          type="button"
          class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer"
          :class="targetStrength === 'standard' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'standard')"
        >{{ t('标准') }}</button>
        <button
          type="button"
          class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer"
          :class="targetStrength === 'thorough' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('change-strength', 'thorough')"
        >{{ t('彻底') }}</button>
      </div>
      <div v-else class="flex items-center gap-2 text-xs">
        <button type="button" class="text-foreground underline-offset-2 hover:underline cursor-pointer" @click="emit('select-all')">{{ t('全选可删') }}</button>
        <span class="text-muted-foreground/50">|</span>
        <button type="button" class="text-muted-foreground hover:text-foreground cursor-pointer" @click="emit('clear-selection')">{{ t('清空') }}</button>
      </div>

      <!-- Minimal filter tabs (only show special states when non-zero) -->
      <div class="flex flex-wrap items-center gap-1 text-xs">
        <button
          type="button"
          class="rounded-md px-2 py-1 transition-colors cursor-pointer"
          :class="findingsFilter === 'all' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('update:findingsFilter', 'all')"
        >{{ t('全部') }} <span class="tabular-nums opacity-75">{{ stats.total }}</span></button>
        <button
          v-if="stats.removable !== stats.total"
          type="button"
          class="rounded-md px-2 py-1 transition-colors cursor-pointer"
          :class="findingsFilter === 'removable' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('toggle-filter', 'removable')"
        >{{ t('可删') }} <span class="tabular-nums opacity-75">{{ stats.removable }}</span></button>
        <button
          v-if="stats.protected > 0"
          type="button"
          class="rounded-md px-2 py-1 transition-colors cursor-pointer"
          :class="findingsFilter === 'protected' ? 'bg-emerald-500/15 font-medium text-emerald-700 dark:text-emerald-400' : 'text-emerald-700/80 hover:bg-emerald-500/10 dark:text-emerald-400/80'"
          @click="emit('toggle-filter', 'protected')"
        >{{ t('受保护') }} <span class="tabular-nums">{{ stats.protected }}</span></button>
        <button
          v-if="stats.safemode > 0"
          type="button"
          class="rounded-md px-2 py-1 transition-colors cursor-pointer"
          :class="findingsFilter === 'safemode' ? 'bg-rose-500/15 font-medium text-rose-700 dark:text-rose-400' : 'text-rose-700/80 hover:bg-rose-500/10 dark:text-rose-400/80'"
          @click="emit('toggle-filter', 'safemode')"
        >{{ t('安全模式') }} <span class="tabular-nums">{{ stats.safemode }}</span></button>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <div class="relative flex items-center">
        <input
          :value="findingsQuery"
          @input="emit('update:findingsQuery', eventInputValue($event))"
          type="text"
          :placeholder="t('搜索…')"
          class="h-8 w-44 rounded-md border bg-card px-2.5 pr-7 text-xs focus:outline-none focus:ring-2 focus:ring-ring"
        />
        <button
          v-if="findingsQuery"
          type="button"
          :aria-label="t('清空')"
          class="absolute right-1.5 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
          @click="emit('update:findingsQuery', '')"
        >
          <X class="h-3 w-3" />
        </button>
      </div>

      <!-- Options popover for secondary filters & cleanup options -->
      <div class="relative" @click.stop>
        <Button
          variant="outline"
          size="sm"
          :class="(findingsFilter === 'high' || findingsFilter === 'selected') && 'border-primary text-primary'"
          @click="emit('update:showFilterMenu', !showFilterMenu)"
        >
          <SlidersHorizontal class="h-3.5 w-3.5" />
          <span>{{ t('选项') }}</span>
        </Button>
        <Transition name="popover-pop">
          <div
            v-if="showFilterMenu"
            class="absolute right-0 top-10 z-30 w-60 space-y-3 rounded-lg border bg-popover p-3 text-xs shadow-lg"
          >
            <div class="space-y-1.5">
              <div class="font-medium text-muted-foreground">{{ t('过滤条件') }}</div>
              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-2 py-1.5 hover:bg-accent cursor-pointer"
                :class="findingsFilter === 'high' && 'bg-accent font-medium'"
                @click="emit('toggle-filter', 'high')"
              >
                <span>{{ t('仅看高置信') }}</span>
                <span class="tabular-nums text-muted-foreground">{{ stats.high }}</span>
              </button>
              <button
                type="button"
                class="flex w-full items-center justify-between rounded-md px-2 py-1.5 hover:bg-accent cursor-pointer"
                :class="findingsFilter === 'selected' && 'bg-accent font-medium'"
                @click="emit('toggle-filter', 'selected')"
              >
                <span>{{ t('仅看已勾选') }}</span>
                <span class="tabular-nums text-muted-foreground">{{ stats.selected }}</span>
              </button>
              <button
                v-if="hasActiveFilter"
                type="button"
                class="w-full rounded-md px-2 py-1 text-left text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
                @click="emit('reset-filters'); emit('update:showFilterMenu', false)"
              >
                {{ t('清除筛选') }}
              </button>
            </div>
            <div class="space-y-2 border-t pt-2.5">
              <div class="font-medium text-muted-foreground">{{ t('清理选项') }}</div>
              <label class="flex cursor-pointer items-center gap-2">
                <Checkbox :model-value="runUninstallers" @update:model-value="(v) => emit('update:runUninstallers', v)" />
                <span>{{ t('优先调用原卸载器') }}</span>
              </label>
              <label class="flex cursor-pointer items-center gap-2">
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
