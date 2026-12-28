<script setup lang="ts">
import { computed } from 'vue'
import { LayoutGroup, Motion } from 'motion-v'
import { Languages, Moon, Shield, Sun } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Tooltip from '@/components/ui/Tooltip.vue'
import { locale, t, toggleLocale } from '@/lib/i18n'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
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
  hasSavedBackup: boolean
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

const statusLabel = computed(() => {
  if (props.safeBootArmed) return t('安全模式已武装')
  if (props.status?.is_safemode) return t('安全模式中')
  if (props.hasSavedBackup) return t('备份已保存')
  return t('就绪 · 自动备份')
})

const statusDotClass = computed(() =>
  props.safeBootArmed || props.status?.is_safemode ? 'bg-warning' : 'bg-success',
)

const hostTooltip = computed(() => {
  if (!props.status) return ''
  const role = props.status.is_admin ? t('管理员') : t('普通用户')
  const mode = props.status.runtime_mode === 'browser-demo' ? ` · ${t('浏览器预览')}` : ''
  return `${props.status.hostname} · ${role}${mode}`
})
</script>

<template>
  <aside class="flex w-[220px] shrink-0 flex-col border-r bg-sidebar">
    <!-- Brand header aligned to AppHeader height (56px) -->
    <div class="flex h-14 shrink-0 items-center gap-2.5 px-5">
      <div class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-brand-soft">
        <img src="/favicon.png" alt="Uproot icon" class="h-5 w-5 object-contain" />
      </div>
      <span class="text-[15px] font-semibold tracking-tight text-foreground">Uproot</span>
      <span class="rounded-md bg-muted px-1.5 py-0.5 font-mono text-[10px] font-medium text-muted-foreground tabular-nums">
        0.5
      </span>
    </div>

    <LayoutGroup id="sidebar-nav">
      <nav class="flex-1 space-y-1 px-3 pt-3" :aria-label="t('卸载清理')">
        <button
          v-for="item in navItems"
          :key="item.id"
          type="button"
          @click="emit('update:activeTab', item.id)"
          :class="[
            'group relative flex h-10 w-full cursor-pointer items-center gap-2.5 rounded-xl px-3.5 text-sm transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
            activeTab === item.id
              ? 'font-medium text-brand'
              : 'text-muted-foreground hover:bg-accent/70 hover:text-foreground',
          ]"
        >
          <Motion
            v-if="activeTab === item.id"
            layout-id="sidebar-active-bg"
            :transition="MOTION_SPRING_SNAPPY"
            class="pointer-events-none absolute inset-0 rounded-xl bg-brand-soft dark:bg-[#1b2434] dark:ring-1 dark:ring-brand/25"
          />
          <Motion
            v-if="activeTab === item.id"
            layout-id="sidebar-active-rail"
            :transition="MOTION_SPRING_SNAPPY"
            class="pointer-events-none absolute left-0 top-2.5 bottom-2.5 w-[3px] rounded-r-full bg-brand"
          />
          <span class="relative z-10 flex h-4 w-4 shrink-0 items-center justify-center">
            <component
              :is="item.icon"
              :class="[
                'h-[17px] w-[17px] stroke-[1.7]',
                activeTab === item.id ? 'text-brand' : 'text-muted-foreground group-hover:text-foreground',
              ]"
            />
          </span>
          <span class="relative z-10 flex-1 truncate text-left">{{ item.label }}</span>
          <Tooltip
            v-if="item.id === 'scan' && (safemodePendingCount > 0 || safeBootArmed)"
            :text="safeBootArmed ? t('安全模式已武装') : t('需安全模式 {count}', { count: safemodePendingCount })"
            side="right"
          >
            <span
              class="relative z-10 rounded-md bg-warning/15 px-1.5 py-0.5 font-mono text-[11px] font-medium leading-none text-warning tabular-nums"
            >
              {{ safeBootArmed ? '!' : safemodePendingCount }}
            </span>
          </Tooltip>
          <Tooltip
            v-else-if="item.id === 'guard' && immunizationActive"
            :text="t('策略已启用')"
            side="right"
          >
            <span class="relative z-10 h-2 w-2 shrink-0 rounded-full bg-success" />
          </Tooltip>
        </button>
      </nav>
    </LayoutGroup>

    <!-- Calm minimal footer matching approved mockup -->
    <div class="space-y-3 border-t px-4 py-3.5">
      <div class="space-y-2">
        <Tooltip :text="hostTooltip" side="right">
          <div class="flex items-center gap-2 text-xs text-muted-foreground">
            <span class="h-2 w-2 shrink-0 rounded-full" :class="statusDotClass" />
            <span class="truncate">{{ statusLabel }}</span>
          </div>
        </Tooltip>
        <Button
          v-if="canRelaunchAdmin"
          variant="outline"
          size="sm"
          class="h-7 w-full text-xs"
          :disabled="busy"
          @click="emit('relaunch-admin')"
        >
          <Shield class="h-3 w-3 stroke-[1.75]" />
          {{ t('以管理员重启') }}
        </Button>
      </div>

      <div class="grid grid-cols-2 gap-2">
        <Tooltip :text="t('界面语言')" side="top">
          <button
            type="button"
            class="flex h-8 w-full cursor-pointer items-center justify-center gap-1 rounded-lg border bg-card px-2 font-mono text-xs font-medium text-secondary-foreground transition-[background-color,color,border-color] duration-150 hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            @click="toggleLocale"
          >
            <Languages class="h-3.5 w-3.5 stroke-[1.6] text-muted-foreground" />
            <span>{{ locale === 'zh-CN' ? 'EN' : 'ZH' }}</span>
          </button>
        </Tooltip>
        <Tooltip :text="isDark ? t('切换浅色') : t('切换深色')" side="top">
          <button
            type="button"
            :aria-label="isDark ? t('切换浅色') : t('切换深色')"
            class="flex h-8 w-full cursor-pointer items-center justify-center rounded-lg border bg-card px-2 text-secondary-foreground transition-[background-color,color,border-color] duration-150 hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            @click="emit('toggle-dark')"
          >
            <component :is="isDark ? Sun : Moon" class="h-3.5 w-3.5 stroke-[1.6] text-muted-foreground" />
          </button>
        </Tooltip>
      </div>
    </div>
  </aside>
</template>
