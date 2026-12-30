<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Activity, Eye, ScanSearch, ArrowRight, ChevronDown, ArrowUpDown } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import CopyPath from '@/components/ui/CopyPath.vue'
import detective from '@/assets/detective.webp'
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

const expanded = ref<ForensicEvent>()
const newest = ref(true)
const filteredEvents = computed(() => props.events
  .filter(e => filterMode.value === 'all' || e.suspicious_match)
  .sort((a,b) => (newest.value ? -1 : 1) * a.timestamp.localeCompare(b.timestamp)))
watch(() => props.events, () => { expanded.value = filteredEvents.value[0] }, { immediate: true })
function displayTime(timestamp: string) {
  const date = new Date(timestamp)
  return Number.isNaN(date.getTime()) ? timestamp : date.toLocaleString()
}
function eventName(type: string) {
  if (type.startsWith('desktop_shortcut') || type === 'shortcut_created') return t('创建桌面快捷方式')
  if (type === 'task_registered') return t('注册计划任务')
  return type
}

function handleSinceChange(val: string) {
  const n = Number(val)
  if (Number.isFinite(n)) emit('update:sinceMinutes', n)
}

function handleWatchChange(val: string) {
  const n = Number(val)
  if (Number.isFinite(n)) emit('update:watchDurationSecs', n)
}

</script>

<template>
  <div class="text-[13px] [overflow-wrap:anywhere]">
    <div class="flex flex-wrap items-center gap-3 py-2">
      <Select :model-value="String(sinceMinutes)" :options="sinceOptions" :disabled="busy" trigger-class="w-36" @update:model-value="handleSinceChange" />
      <Button :disabled="busy" @click="emit('search')"><ScanSearch class="size-4" />{{ t('检索记录') }}</Button>
      <label class="flex items-center gap-2">
        <Switch :model-value="filterMode === 'suspicious'" @update:model-value="filterMode = $event ? 'suspicious' : 'all'" />
        {{ t('仅看可疑') }}
      </label>
      <div class="ml-auto flex items-center gap-2">
        <Select :model-value="String(watchDurationSecs)" :options="watchOptions" :disabled="busy" trigger-class="w-36" @update:model-value="handleWatchChange" />
        <Button variant="outline" :disabled="busy" @click="emit('live-watch')"><Eye class="size-4" />{{ t('开始实时盯防') }}</Button>
      </div>
    </div>
    <label v-if="targetName" class="flex items-center gap-2 py-2">
      <Switch :model-value="matchCurrentTarget" :disabled="busy" @update:model-value="emit('update:matchCurrentTarget', $event)" />
      {{ t('按当前目标匹配：{name}', { name: targetName }) }}
    </label>
    <div class="my-3 flex items-center justify-between border-b pb-2">
      <strong>{{ t('事件时间线') }} · {{ filteredEvents.length }}</strong>
      <button class="flex cursor-pointer items-center gap-2" @click="newest = !newest"><ArrowUpDown class="size-4" />{{ newest ? t('最新在前') : t('最早在前') }}</button>
    </div>
    <article v-for="(ev,i) in filteredEvents" :key="i">
      <button class="event" :aria-expanded="expanded === ev" @click="expanded = expanded === ev ? undefined : ev">
        <Activity class="absolute -left-4 size-8 rounded-full border-2 border-brand bg-card p-1.5 text-brand" />
        <time class="font-mono text-xs" :title="ev.timestamp">{{ displayTime(ev.timestamp) }}</time>
        <strong>{{ eventName(ev.event_type) }}</strong>
        <span class="min-w-0 flex-1 truncate" :title="ev.path_or_name">{{ ev.path_or_name }}</span>
        <Badge v-if="ev.suspicious_match" variant="destructive">{{ t('可疑复活/捆绑') }}</Badge>
        <ChevronDown class="size-4 transition-transform" :class="expanded === ev && 'rotate-180'" />
      </button>
      <div v-if="expanded === ev" class="evidence sheet-turn selectable">
        <div class="flex items-center gap-3">
          <img :src="detective" class="w-20" alt="" />
          <template v-if="ev.parent_name || ev.parent_pid"><b>{{ t('父进程:') }} {{ ev.parent_name }} {{ ev.parent_pid }}</b><ArrowRight /></template>
          <template v-if="ev.actor_name || ev.actor_pid"><b>{{ t('操作进程:') }} {{ ev.actor_name }} {{ ev.actor_pid }}</b><ArrowRight /></template>
          <b>{{ ev.event_type }}</b>
        </div>
        <p class="font-mono">{{ ev.path_or_name }}</p>
        <p>{{ ev.detail }}</p>
        <p v-if="ev.actor_signer">{{ t('签名者') }} · {{ ev.actor_signer }}</p>
        <p v-if="ev.actor_cmdline">{{ t('命令行:') }} {{ ev.actor_cmdline }}</p>
        <div v-if="ev.actor_path" class="flex items-center gap-4 border-t pt-3">
          <CopyPath :path="ev.actor_path" />
          <Button size="sm" :disabled="busy" @click="emit('analyze-actor', ev.actor_path)">{{ t('检查此程序') }}<ArrowRight class="size-4" /></Button>
        </div>
      </div>
    </article>
    <div v-if="!filteredEvents.length" class="grid justify-items-center gap-3 py-12">
      <img :src="detective" class="w-28" alt="" />
      <strong>{{ events.length ? t('没有符合筛选条件的记录') : t('检索历史记录，或开始实时盯防') }}</strong>
    </div>
    <p class="mt-4 text-xs text-muted-foreground">{{ t('如果系统未安装 Sysmon 或当前不是管理员权限，部分安全日志和父进程信息可能不可见。') }}</p>
  </div>
</template>
<style scoped>
article { margin-left:18px; border-left:2px solid var(--brand); padding:6px 0 6px 28px }
.event { display:flex; position:relative; align-items:center; width:100%; gap:16px; padding:13px 16px; text-align:left; border-radius:8px; cursor:pointer; transition:background .15s }
.event svg:first-child { left:-45px }
.event:hover,.event[aria-expanded=true] { background:var(--brand-soft) }
.evidence { display:grid; grid-template-columns:minmax(0,1fr); gap:12px; margin-top:8px; padding:16px 24px; border:1.5px solid; border-radius:12px; overflow-wrap:anywhere; background:radial-gradient(color-mix(in srgb,var(--paper-rule) 42%,transparent) .7px,transparent 1px) 0 0/14px 14px,var(--card) }
.evidence svg { flex:none }
.evidence b { min-width:0; padding:8px 12px; background:var(--background); border:1px solid; border-radius:6px }
</style>
