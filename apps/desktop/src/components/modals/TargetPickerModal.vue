<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw, X } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { TargetCandidateList, TargetSeed } from '@/types/uproot'
import type { PickerTab } from '@/types/view'

const props = defineProps<{
  open: boolean
  tab: PickerTab
  query: string
  loading: boolean
  data: TargetCandidateList | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:tab': [value: PickerTab]
  'update:query': [value: string]
  refresh: []
  select: [seed: TargetSeed, labelPath: string]
}>()

function baseName(p: string): string {
  return p.split(/[\\/]/).pop() || p
}

const filteredShortcuts = computed(() => {
  const q = props.query.trim().toLowerCase()
  const list = props.data?.shortcuts ?? []
  if (!q) return list
  return list.filter(
    (s) => s.path.toLowerCase().includes(q) || (s.target_path ?? '').toLowerCase().includes(q),
  )
})

const filteredInstalledApps = computed(() => {
  const q = props.query.trim().toLowerCase()
  const list = props.data?.installed_apps ?? []
  if (!q) return list
  return list.filter(
    (a) =>
      a.display_name.toLowerCase().includes(q) ||
      (a.publisher ?? '').toLowerCase().includes(q) ||
      (a.install_location ?? '').toLowerCase().includes(q),
  )
})

const filteredProcesses = computed(() => {
  const q = props.query.trim().toLowerCase()
  const list = props.data?.processes ?? []
  if (!q) return list
  return list.filter(
    (p) =>
      p.name.toLowerCase().includes(q) ||
      (p.executable_path ?? '').toLowerCase().includes(q) ||
      String(p.pid).includes(q),
  )
})
</script>

<template>
  <Transition name="modal-fade">
    <div v-if="open" class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4">
      <Card class="modal-panel flex max-h-[82vh] w-full max-w-3xl flex-col overflow-hidden shadow-[0_16px_48px_rgba(0,0,0,0.22)]">
        <div class="flex items-center justify-between border-b px-5 py-4">
          <div class="text-sm font-semibold text-foreground">{{ t('从本机选择目标') }}</div>
          <div class="flex items-center gap-2">
            <Button variant="outline" size="sm" :disabled="loading" @click="emit('refresh')">
              <RefreshCw :class="['h-3.5 w-3.5 stroke-[1.6]', loading && 'animate-spin']" />
              {{ t('重新扫描') }}
            </Button>
            <button
              type="button"
              :aria-label="t('关闭')"
              class="cursor-pointer rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
              @click="emit('update:open', false)"
            >
              <X class="h-4 w-4 stroke-[1.6]" />
            </button>
          </div>
        </div>
        <div class="flex flex-wrap items-center justify-between gap-3 border-b px-5 py-3">
          <div class="inline-flex rounded-lg border bg-muted/60 p-1 text-xs">
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums"
              :class="tab === 'shortcuts' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('update:tab', 'shortcuts')"
            >
              {{ t('桌面快捷方式') }} ({{ filteredShortcuts.length }})
            </button>
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums"
              :class="tab === 'installed' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('update:tab', 'installed')"
            >
              {{ t('已安装程序列表') }} ({{ filteredInstalledApps.length }})
            </button>
            <button
              type="button"
              class="h-7 cursor-pointer rounded-md px-3 font-medium transition-[background-color,color] duration-150 tabular-nums"
              :class="tab === 'processes' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
              @click="emit('update:tab', 'processes')"
            >
              {{ t('运行中进程列表') }} ({{ filteredProcesses.length }})
            </button>
          </div>
          <input
            :value="query"
            @input="emit('update:query', eventInputValue($event))"
            type="text"
            :placeholder="t('搜索')"
            class="h-8 w-full max-w-xs rounded-lg border border-input bg-background px-3 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
          />
        </div>
        <div class="flex-1 overflow-y-auto p-3">
          <div v-if="loading" class="flex items-center justify-center gap-2 py-12 text-xs text-muted-foreground">
            <RefreshCw class="h-4 w-4 animate-spin stroke-[1.6]" />
            <span>{{ t('正在读取本机快捷方式、已安装程序与进程列表…') }}</span>
          </div>
          <template v-else-if="tab === 'shortcuts'">
            <div v-if="!filteredShortcuts.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(sc, idx) in filteredShortcuts"
              :key="idx"
              type="button"
              class="flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg px-3 py-2 text-left text-xs transition-colors hover:bg-accent"
              @click="emit('select', { kind: 'shortcut', path: sc.path }, sc.path)"
            >
              <div class="min-w-0">
                <div class="truncate font-medium text-foreground">{{ baseName(sc.path) }}</div>
                <div class="truncate font-mono text-xs text-muted-foreground">{{ sc.target_path || sc.path }}</div>
              </div>
              <Badge v-if="sc.is_public_desktop" variant="outline">Public</Badge>
            </button>
          </template>
          <template v-else-if="tab === 'installed'">
            <div v-if="!filteredInstalledApps.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(app, idx) in filteredInstalledApps"
              :key="idx"
              type="button"
              class="flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg px-3 py-2 text-left text-xs transition-colors hover:bg-accent"
              @click="
                emit(
                  'select',
                  {
                    kind: 'installed_app',
                    registry_key: app.registry_key,
                    display_name: app.display_name,
                    install_location: app.install_location,
                  },
                  app.install_location || app.display_name,
                )
              "
            >
              <div class="min-w-0">
                <div class="truncate font-medium text-foreground">{{ app.display_name }}</div>
                <div class="truncate text-xs text-muted-foreground">
                  {{ app.publisher || t('未知发布者') }} · <span class="font-mono">{{ app.install_location || t('未定位') }}</span>
                </div>
              </div>
              <Badge v-if="app.display_version" variant="outline">v{{ app.display_version }}</Badge>
            </button>
          </template>
          <template v-else>
            <div v-if="!filteredProcesses.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(proc, idx) in filteredProcesses"
              :key="`${proc.pid}-${idx}`"
              type="button"
              class="flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg px-3 py-2 text-left text-xs transition-colors hover:bg-accent"
              @click="
                emit(
                  'select',
                  {
                    kind: 'process',
                    pid: proc.pid,
                    name: proc.name,
                    executable_path: proc.executable_path,
                  },
                  proc.executable_path || proc.name,
                )
              "
            >
              <div class="min-w-0">
                <div class="truncate font-medium text-foreground">{{ proc.name }}</div>
                <div class="truncate font-mono text-xs text-muted-foreground">{{ proc.executable_path || proc.command_line || '—' }}</div>
              </div>
              <Badge variant="outline">PID {{ proc.pid }}</Badge>
            </button>
          </template>
        </div>
      </Card>
    </div>
  </Transition>
</template>
