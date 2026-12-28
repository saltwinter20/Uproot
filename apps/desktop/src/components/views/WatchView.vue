<script setup lang="ts">
import { computed, ref } from 'vue'
import { Activity, Eye, ScanSearch } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import Select, { type SelectOption } from '@/components/ui/Select.vue'
import Switch from '@/components/ui/Switch.vue'
import { t } from '@/lib/i18n'
import type { ForensicEvent } from '@/types/uproot'

const props = defineProps<{
  sinceMinutes: number
  watchDurationSecs: number
  events: ForensicEvent[]
  targetName: string | null
  matchCurrentTarget: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:sinceMinutes': [value: number]
  'update:watchDurationSecs': [value: number]
  'update:matchCurrentTarget': [value: boolean]
  search: []
  'live-watch': []
  'analyze-actor': [path: string]
}>()

const filterMode = ref<'all' | 'suspicious'>('all')

const sinceOptions = computed<SelectOption[]>(() => [
  { value: '60', label: t('最近 1 小时') },
  { value: '1440', label: t('最近 24 小时') },
  { value: '10080', label: t('最近 7 天') },
])

const watchOptions = computed<SelectOption[]>(() => [
  { value: '30', label: t('盯防 30 秒') },
  { value: '60', label: t('盯防 60 秒') },
  { value: '120', label: t('盯防 120 秒') },
])

const filterItems = computed<SegmentedTabItem[]>(() => [
  { value: 'all', label: t('全部'), count: props.events.length },
  {
    value: 'suspicious',
    label: t('仅看可疑'),
    count: props.events.filter((e) => e.suspicious_match).length,
  },
])

const filteredEvents = computed(() =>
  filterMode.value === 'suspicious'
    ? props.events.filter((e) => e.suspicious_match)
    : props.events,
)

function handleSinceChange(val: string) {
  const n = Number(val)
  if (Number.isFinite(n)) emit('update:sinceMinutes', n)
}

function handleWatchChange(val: string) {
  const n = Number(val)
  if (Number.isFinite(n)) emit('update:watchDurationSecs', n)
}

function handleFilterChange(val: string) {
  if (val === 'all' || val === 'suspicious') filterMode.value = val
}
</script>

<template>
  <Card class="space-y-4 rounded-2xl p-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="min-w-0 flex-1 space-y-1">
        <h2 class="text-base font-semibold text-foreground">{{ t('变更溯源与实时监测') }}</h2>
        <p class="max-w-2xl text-sm text-muted-foreground">
          {{ t('检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。') }}
        </p>
      </div>
      <label
        v-if="targetName"
        class="flex cursor-pointer items-center gap-2.5 rounded-lg border bg-muted/40 px-3 py-1.5 text-xs text-foreground"
      >
        <Switch
          :model-value="matchCurrentTarget"
          @update:model-value="(v) => emit('update:matchCurrentTarget', v)"
        />
        <span>{{ t('按当前目标匹配：{name}', { name: targetName }) }}</span>
      </label>
    </div>

    <div class="grid gap-3 md:grid-cols-2">
      <!-- Historical log search -->
      <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/25 p-4">
        <div class="min-w-[150px] space-y-1.5">
          <div class="text-xs font-semibold text-foreground">{{ t('历史日志检索') }}</div>
          <Select
            :model-value="String(sinceMinutes)"
            :options="sinceOptions"
            :disabled="busy"
            trigger-class="h-8 w-40"
            @update:model-value="handleSinceChange"
          />
        </div>
        <Button :disabled="busy" @click="emit('search')">
          <Activity class="h-4 w-4 stroke-[1.6]" />
          {{ t('检索事件') }}
        </Button>
      </div>

      <!-- Live desktop & process watch -->
      <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/25 p-4">
        <div class="min-w-[150px] space-y-1.5">
          <div class="text-xs font-semibold text-foreground">{{ t('实时盯防') }}</div>
          <Select
            :model-value="String(watchDurationSecs)"
            :options="watchOptions"
            :disabled="busy"
            trigger-class="h-8 w-40"
            @update:model-value="handleWatchChange"
          />
        </div>
        <Button variant="outline" :disabled="busy" @click="emit('live-watch')">
          <Eye class="h-4 w-4 stroke-[1.6]" />
          {{ t('开始实时盯防') }}
        </Button>
      </div>
    </div>

    <div v-if="events.length" class="space-y-3">
      <div class="flex items-center justify-between gap-2 text-xs">
        <SegmentedTabs
          :model-value="filterMode"
          :items="filterItems"
          layout-id="watch-event-filter"
          size="sm"
          @update:model-value="handleFilterChange"
        />
      </div>

      <div v-for="(ev, idx) in filteredEvents" :key="idx" class="space-y-2 rounded-lg border bg-muted/30 p-4 text-xs">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="flex items-center gap-2">
            <Badge :variant="ev.suspicious_match ? 'destructive' : 'outline'">
              {{ ev.suspicious_match ? t('可疑复活/捆绑') : t('普通记录') }}
            </Badge>
            <span class="font-mono font-medium text-foreground">{{ ev.event_type }}</span>
          </div>
          <span class="font-mono text-muted-foreground tabular-nums">{{ ev.timestamp }}</span>
        </div>
        <div class="break-all font-mono text-foreground selectable">{{ ev.path_or_name }}</div>
        <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
        <div v-if="ev.actor_name" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-card p-3 font-mono text-secondary-foreground selectable">
          <div class="min-w-0 flex-1 break-all">
            {{ t('操作进程:') }} {{ ev.actor_name }} (PID {{ ev.actor_pid }}) | {{ t('父进程:') }} {{ ev.parent_name ?? t('未知') }} | {{ t('命令行:') }} {{ ev.actor_cmdline ?? '-' }}
          </div>
          <Button
            v-if="ev.actor_path"
            variant="outline"
            size="sm"
            class="shrink-0 font-sans"
            @click="emit('analyze-actor', ev.actor_path)"
          >
            <ScanSearch class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('分析此程序') }}
          </Button>
        </div>
      </div>
    </div>
    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-10 text-center text-xs text-muted-foreground">
      {{ t('未检索到相关记录。如果系统未安装 Sysmon 或当前不是管理员权限，部分安全日志（4697/4698）和父进程信息可能不可见。') }}
    </div>
  </Card>
</template>
