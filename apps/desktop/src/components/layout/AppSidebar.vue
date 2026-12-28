<script setup lang="ts">
import { computed } from 'vue'
import { Languages, Moon, Shield, Sun } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import { locale, t, toggleLocale } from '@/lib/i18n'
import type { SystemStatus } from '@/types/uproot'
import type { NavItem, NavTab } from '@/types/view'

const props = defineProps<{
  navItems: NavItem[]
  activeTab: NavTab
  status: SystemStatus | null
  isDark: boolean
  safemodePendingCount: number
  safeBootArmed: boolean
  immunizationActive: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:activeTab': [tab: NavTab]
  'toggle-dark': []
  'relaunch-admin': []
}>()

const canRelaunchAdmin = computed(
  () =>
    props.status?.runtime_mode === 'tauri' &&
    props.status.os === 'windows' &&
    !props.status.is_admin,
)
</script>

<template>
  <aside class="flex w-56 shrink-0 flex-col border-r bg-sidebar lg:w-60">
    <!-- Height matches AppHeader (h-14 / 56px) for one continuous horizontal datum -->
    <div class="flex h-14 shrink-0 items-center gap-3 border-b px-4">
      <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-brand-soft">
        <img src="/favicon.png" alt="Uproot icon" class="h-6 w-6 object-contain" />
      </div>
      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2">
          <span class="truncate text-sm font-semibold text-foreground">Uproot</span>
          <span class="font-mono text-xs text-muted-foreground tabular-nums">v0.4</span>
        </div>
        <div class="truncate text-xs text-muted-foreground">{{ t('残留清理与启动审计') }}</div>
      </div>
    </div>

    <nav class="flex-1 space-y-1 p-3" :aria-label="t('清理工作台')">
      <button
        v-for="item in navItems"
        :key="item.id"
        type="button"
        @click="emit('update:activeTab', item.id)"
        :class="[
          'group flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-lg px-3 text-sm transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
          activeTab === item.id
            ? 'surface-raised bg-secondary font-medium text-foreground'
            : 'text-muted-foreground hover:bg-accent/70 hover:text-foreground',
        ]"
      >
        <span class="flex h-4 w-4 shrink-0 items-center justify-center">
          <component
            :is="item.icon"
            :class="[
              'h-4 w-4 stroke-[1.6]',
              activeTab === item.id ? 'text-brand' : 'text-muted-foreground group-hover:text-foreground',
            ]"
          />
        </span>
        <span class="flex-1 truncate text-left">{{ item.label }}</span>
        <span
          v-if="item.id === 'scan' && (safemodePendingCount > 0 || safeBootArmed)"
          class="rounded-md bg-warning/15 px-1.5 py-0.5 font-mono text-xs font-medium leading-none text-warning tabular-nums"
          :title="safeBootArmed ? t('安全模式已武装') : t('需安全模式 {count}', { count: safemodePendingCount })"
        >
          {{ safeBootArmed ? '!' : safemodePendingCount }}
        </span>
        <span
          v-else-if="item.id === 'guard' && immunizationActive"
          class="h-2 w-2 shrink-0 rounded-full bg-success"
          :title="t('策略已启用')"
        />
      </button>
    </nav>

    <div class="space-y-3 border-t p-3 text-xs">
      <div v-if="status" class="space-y-2 rounded-lg border bg-muted/45 p-3">
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{{ t('主机') }}</span>
          <span class="truncate font-mono font-medium text-foreground">{{ status.hostname }}</span>
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{{ t('权限') }}</span>
          <span
            class="inline-flex items-center gap-1.5 font-medium"
            :class="status.is_admin ? 'text-success' : 'text-warning'"
          >
            <span
              class="h-1.5 w-1.5 rounded-full"
              :class="status.is_admin ? 'bg-success' : 'bg-warning'"
            />
            {{ status.is_admin ? t('管理员') : t('普通用户') }}
          </span>
        </div>
        <div v-if="status.runtime_mode === 'browser-demo'" class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{{ t('运行模式') }}</span>
          <span class="text-secondary-foreground">{{ t('浏览器预览') }}</span>
        </div>
        <div v-if="status.is_safemode" class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{{ t('启动状态') }}</span>
          <span class="font-medium text-warning">{{ t('安全模式中') }}</span>
        </div>
        <div v-else-if="safeBootArmed" class="flex items-center justify-between gap-2">
          <span class="text-muted-foreground">{{ t('启动状态') }}</span>
          <span class="font-medium text-warning">{{ t('安全模式已武装') }}</span>
        </div>
        <Button
          v-if="canRelaunchAdmin"
          variant="outline"
          size="sm"
          class="mt-1 h-7 w-full text-xs"
          :disabled="busy"
          @click="emit('relaunch-admin')"
        >
          <Shield class="h-3 w-3 stroke-[1.75]" />
          {{ t('以管理员重启') }}
        </Button>
      </div>

      <div class="grid grid-cols-2 gap-2">
        <button
          type="button"
          class="flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-lg border bg-card px-2 text-xs font-medium text-secondary-foreground transition-[background-color,color,border-color] duration-150 hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          @click="toggleLocale"
        >
          <Languages class="h-3.5 w-3.5 stroke-[1.6] text-muted-foreground" />
          <span>{{ locale === 'zh-CN' ? 'EN' : '中文' }}</span>
        </button>
        <button
          type="button"
          class="flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-lg border bg-card px-2 text-xs font-medium text-secondary-foreground transition-[background-color,color,border-color] duration-150 hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          @click="emit('toggle-dark')"
        >
          <component :is="isDark ? Sun : Moon" class="h-3.5 w-3.5 stroke-[1.6] text-muted-foreground" />
          <span>{{ isDark ? t('浅色') : t('深色') }}</span>
        </button>
      </div>
    </div>
  </aside>
</template>
