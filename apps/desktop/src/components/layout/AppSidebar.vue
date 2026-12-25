<script setup lang="ts">
import { Languages, Moon, Sun } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import { locale, t, toggleLocale } from '@/lib/i18n'
import type { SystemStatus } from '@/types/uproot'
import type { NavItem, NavTab } from '@/types/view'

defineProps<{
  navItems: NavItem[]
  activeTab: NavTab
  status: SystemStatus | null
  isDark: boolean
  safemodePendingCount: number
  immunizationActive: boolean
}>()

const emit = defineEmits<{
  'update:activeTab': [tab: NavTab]
  'toggle-dark': []
}>()
</script>

<template>
  <aside class="flex w-60 shrink-0 flex-col border-r bg-card">
    <div class="flex items-center gap-2.5 border-b px-5 py-4">
      <img src="/favicon.png" alt="Uproot icon" class="h-8 w-8 rounded-lg shadow-xs" />
      <div class="min-w-0">
        <div class="truncate text-sm font-semibold tracking-tight">Uproot</div>
        <div class="truncate text-[11px] text-muted-foreground">{{ t('卸载残留清理与启动项审计 v0.4') }}</div>
      </div>
    </div>
    <nav class="flex-1 space-y-1 p-3">
      <button
        v-for="item in navItems"
        :key="item.id"
        type="button"
        @click="emit('update:activeTab', item.id)"
        :class="[
          'flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition-colors cursor-pointer',
          activeTab === item.id
            ? 'bg-secondary text-foreground'
            : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
        ]"
      >
        <component :is="item.icon" class="h-4 w-4 shrink-0" />
        <span class="flex-1 text-left">{{ item.label }}</span>
        <Badge
          v-if="item.id === 'safemode' && safemodePendingCount > 0"
          variant="destructive"
        >
          {{ safemodePendingCount }}
        </Badge>
        <Badge
          v-else-if="item.id === 'immunize' && immunizationActive"
          variant="success"
        >
          {{ t('已启用') }}
        </Badge>
      </button>
    </nav>
    <div class="space-y-2 border-t p-3 text-xs">
      <div v-if="status" class="space-y-1.5 rounded-lg bg-muted/50 px-3 py-2.5">
        <div class="flex items-center justify-between">
          <span class="text-muted-foreground">{{ t('主机') }}</span>
          <span class="font-mono font-medium">{{ status.hostname }}</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-muted-foreground">{{ t('权限') }}</span>
          <span :class="status.is_admin ? 'text-emerald-600 dark:text-emerald-400 font-medium' : 'text-amber-600 dark:text-amber-400 font-medium'">
            {{ status.is_admin ? t('管理员') : t('普通用户') }}
          </span>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-muted-foreground">{{ t('运行模式') }}</span>
          <span class="text-foreground/80">
            {{ status.runtime_mode === 'tauri' ? t('Tauri 原生') : t('浏览器预览') }}
          </span>
        </div>
        <div v-if="status.is_safemode" class="flex items-center justify-between">
          <span class="text-muted-foreground">{{ t('启动状态') }}</span>
          <Badge variant="warning">{{ t('安全模式中') }}</Badge>
        </div>
      </div>
      <Button variant="outline" size="sm" class="w-full" @click="toggleLocale">
        <Languages class="h-3.5 w-3.5" />
        <span>{{ locale === 'zh-CN' ? 'English' : '简体中文' }}</span>
      </Button>
      <Button variant="outline" size="sm" class="w-full" @click="emit('toggle-dark')">
        <component :is="isDark ? Sun : Moon" class="h-3.5 w-3.5" />
        <span>{{ isDark ? t('切换浅色') : t('切换深色') }}</span>
      </Button>
    </div>
  </aside>
</template>
