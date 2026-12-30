<script setup lang="ts">
import { computed, ref } from 'vue'
import { LayoutGroup, Motion } from 'motion-v'
import { ChevronDown, Languages, Moon, Shield, Sun, Settings, Minus, Square, X } from 'lucide-vue-next'
import Popover from '@/components/ui/Popover.vue'
import Button from '@/components/ui/Button.vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import detective from '@/assets/detective.webp'
import { locale, t, toggleLocale } from '@/lib/i18n'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import type { SystemStatus } from '@/types/uproot'
import type { NavItem, NavTab } from '@/types/view'

const props = defineProps<{
  toastMsg: string | null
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
  error: [message: string]
}>()

const deviceOpen = ref(false)
const canRelaunchAdmin = computed(
  () =>
    props.status?.runtime_mode === 'tauri' &&
    props.status.os === 'windows' &&
    !props.status.is_admin,
)

const statusLabel = computed(() => {
  if (props.safeBootArmed) return t('安全模式已武装')
  if (props.status?.is_safemode) return t('安全模式中')
  if (!props.status) return t('设备与权限')
  if (props.status.runtime_mode === 'browser-demo') return t('浏览器预览')
  if (props.status.os !== 'windows') return t('示例数据')
  if (props.hasSavedBackup) return t('备份已保存')
  return props.status?.is_admin ? t('管理员') : t('普通用户')
})

const moreOpen = ref(false)
const native = isTauri()
const tabs = computed(() => props.navItems.filter(item => ['health', 'scan', 'backups'].includes(item.id)))
const tools = computed(() => props.navItems.filter(item => ['guard', 'rules'].includes(item.id)))
const currentTool = computed(() => tools.value.find(item => item.id === props.activeTab))

async function control(action: 'minimize' | 'toggleMaximize' | 'close') {
  try {
    await getCurrentWindow()[action]()
  } catch (error) {
    emit('error', String(error))
  }
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <div class="logo" data-tauri-drag-region>
      <img :src="detective" alt="" draggable="false" />
      Uproot
    </div>
    <LayoutGroup id="main-nav">
      <nav class="flex h-full shrink-0" :aria-label="t('主导航')">
        <button v-for="item in tabs" :key="item.id" type="button" class="tab"
          :aria-current="item.id === activeTab ? 'page' : undefined" @click="emit('update:activeTab', item.id)">
          {{ item.label }}
          <span v-if="item.id === 'scan' && (safeBootArmed || safemodePendingCount)" class="text-amber-200">{{ safeBootArmed ? '!' : safemodePendingCount }}</span>
          <Motion v-if="item.id === activeTab" layout-id="nav-underline" class="marker" :transition="MOTION_SPRING_SNAPPY" />
        </button>
        <Popover :open="moreOpen" align="start" content-class="min-w-44" @update:open="moreOpen = $event">
          <template #trigger>
            <button type="button" class="tab">
              {{ currentTool?.label ?? t('更多') }} <ChevronDown class="size-4" />
              <Motion v-if="currentTool" layout-id="nav-underline" class="marker" :transition="MOTION_SPRING_SNAPPY" />
            </button>
          </template>
          <Button v-for="item in tools" :key="item.id" variant="ghost" class="w-full justify-start"
            @click="moreOpen = false; emit('update:activeTab', item.id)">
            <component :is="item.icon" class="size-4" />{{ item.label }}
            <span v-if="immunizationActive && item.id === 'guard'" class="text-xs text-success">{{ t('策略已启用') }}</span>
          </Button>
        </Popover>
      </nav>
    </LayoutGroup>
    <div class="flex h-full min-w-0 flex-1 items-center justify-end px-3" data-tauri-drag-region role="status">
      <Motion v-if="toastMsg" :key="toastMsg" :initial="{ opacity: 0, y: -3 }" :animate="{ opacity: 1, y: 0 }"
        class="line-clamp-2 max-w-lg break-all text-xs leading-4" :title="toastMsg" data-tauri-drag-region>
        {{ toastMsg }}
      </Motion>
    </div>
    <Popover :open="deviceOpen" content-class="w-64 space-y-1 p-3" @update:open="deviceOpen = $event">
      <template #trigger>
        <button type="button" class="window-button" :aria-label="t('设置')"><Settings class="size-5" /></button>
      </template>
      <div class="mb-2 space-y-1 border-b p-2 text-sm">
        <div class="selectable break-all font-semibold">{{ status?.hostname }}</div>
        <div class="text-xs text-muted-foreground">{{ statusLabel }}</div>
      </div>
      <Button variant="ghost" class="w-full justify-start" @click="toggleLocale">
        <Languages class="size-4" /> {{ locale === 'zh-CN' ? 'English' : '简体中文' }}
      </Button>
      <Button variant="ghost" class="w-full justify-start" @click="emit('toggle-dark')">
        <component :is="isDark ? Sun : Moon" class="size-4" />{{ isDark ? t('切换浅色') : t('切换深色') }}
      </Button>
      <Button v-if="canRelaunchAdmin" variant="ghost" class="w-full justify-start" :disabled="busy" @click="deviceOpen = false; emit('relaunch-admin')">
        <Shield class="size-4" /> {{ t('以管理员重启') }}
      </Button>
    </Popover>
    <div v-if="native" class="flex h-full items-center">
      <span class="mx-2 h-5 border-l border-white/65" />
      <button class="window-button" :aria-label="t('最小化')" @click="control('minimize')"><Minus /></button>
      <button class="window-button" :aria-label="t('最大化或还原')" @click="control('toggleMaximize')"><Square /></button>
      <button class="window-button close" :aria-label="t('关闭')" @click="control('close')"><X /></button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  display:flex; flex:none; align-items:center;
  height:38px; padding-inline:14px 6px;
  background:linear-gradient(110deg, #5239d7, #5528c0 68%, #492cb7); color:white;
}
.logo { display:flex; align-items:center; font:700 18px/1 var(--font-sans); padding-right:18px; letter-spacing:-.03em; }
.logo img { width:36px; margin-right:4px; pointer-events:none; }
.tab, .window-button { display:flex; align-items:center; justify-content:center; height:100%; cursor:pointer; }
.tab { white-space:nowrap; position:relative; font-size:13px; font-weight:500; padding-inline:15px; gap:4px; }
.tab[aria-current=page],.tab:has(.marker) { font-weight:650; }
.tab:first-child::before { content:''; position:absolute; left:0; height:14px; border-left:1px solid #ffffff70; }
.marker { position:absolute; inset:auto 14px 1px; height:2px; background:white; border-radius:3px; }
.tab svg { width:13px; height:13px; }
.window-button { width:40px; }
.window-button svg { width:16px; height:16px; stroke-width:2; }
.tab:hover,.window-button:hover { background:#ffffff15; }
.close:hover { background:#c63843; }
.titlebar button:focus-visible { outline:1px solid white; outline-offset:-5px; border-radius:10px; background:#ffffff20; }
</style>
