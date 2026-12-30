<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Motion } from 'motion-v'
import {
  AlertTriangle, ArrowRight, Box, CalendarDays, ChevronDown, ChevronRight, Cog, FolderOpen,
  GitFork, Globe2, Info, Monitor, RefreshCw, RotateCcw, Search, Settings,
} from 'lucide-vue-next'
import detective from '@/assets/detective.webp'
import Checkbox from '@/components/ui/Checkbox.vue'
import Alert from '@/components/ui/Alert.vue'
import RelationMap from '@/components/checkup/RelationMap.vue'
import { checkSoftware, type CheckupItem } from '@/lib/checkup'
import { reportName, rowsFor, reportRequests, type ReportRequest, type ReportRow } from '@/lib/reportRows'
import { locale, t } from '@/lib/i18n'
import { MOTION_FAST } from '@/lib/motion'
import type { SystemStatus, TargetCandidateList } from '@/types/uproot'

const props = defineProps<{
  status: SystemStatus | null
  data: TargetCandidateList | null
  checkedAt: Date | null
  loading: boolean
  failed: boolean
  busy: boolean
  ignored: Set<string>
  selected: Set<string>
}>()
const emit = defineEmits<{
  refresh: []
  preview: [requests: ReportRequest[]]
  review: [item: CheckupItem]
  'toggle-ignore': [id: string]
  'update:selected': [value: Set<string>]
}>()

const demo = computed(() => props.status && (props.status.runtime_mode === 'browser-demo' || props.status.os !== 'windows'))
const scanning = computed(() => props.loading || (!props.data && !props.failed))
const items = computed(() => props.data ? checkSoftware(props.data) : [])
const visible = computed(() => items.value.filter(item => !props.ignored.has(item.id)))
const openId = ref('')
const current = computed(() => visible.value.find(item => item.id === openId.value))
const focusKey = ref('')
const graphOpen = ref(true)
const evidenceOpen = ref(false)
const requests = computed(() => reportRequests(visible.value, props.selected))
const count = computed(() => requests.value.reduce((n, req) => n + req.selections.length, 0))
const icons: Partial<Record<ReportRow['kind'], typeof Box>> = {
  installed_app: Box, shortcut: Globe2, run_key: Monitor, scheduled_task: CalendarDays,
  startup_file: FolderOpen, service: Settings, process: Cog,
}
const stamp = computed(() => {
  if (scanning.value) return t('体检中')
  if (props.failed) return t('未能完成体检')
  if (visible.value.length) return t('待核对 {count} 项', { count: visible.value.length })
  if (props.data?.warnings.length) return t('部分完成')
  return t('待核对 0 项')
})
const empty = computed(() => {
  if (scanning.value) return t('正在读取本机记录，不会更改系统。')
  if (props.failed) return t('没有可用的体检结果，请重新检查。')
  if (props.data && !props.data.installed_apps.length && !props.data.processes.length && !props.data.launches.length && !props.data.shortcuts.length) return t('未读取到可检查的记录')
  if (props.ignored.size) return t('目前没有待核对的项目')
  return props.data?.warnings.length ? t('已读取的项目未见异常') : t('未发现符合条件的可疑项')
})
watch(items, () => { openId.value = visible.value[0]?.id ?? '' }, { immediate: true })
watch(openId, () => { focusKey.value = ''; evidenceOpen.value = false })

function toggle(row: ReportRow, checked: boolean) {
  const next = new Set(props.selected)
  if (checked) next.add(row.key)
  else next.delete(row.key)
  emit('update:selected', next)
}
function ignore(item: CheckupItem) {
  const next = new Set(props.selected)
  for (const row of rowsFor(item)) next.delete(row.key)
  emit('update:selected', next)
  if (openId.value === item.id) openId.value = visible.value.find(other => other !== item)?.id ?? ''
  emit('toggle-ignore', item.id)
}
function focus(row: ReportRow) {
  focusKey.value = graphOpen.value && focusKey.value === row.key ? '' : row.key
  graphOpen.value = true
}
</script>

<template>
  <div class="report">
    <header class="masthead">
      <img :src="detective" alt="" draggable="false" :class="{ inspecting: scanning }" />
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-x-6 gap-y-1">
          <h2>{{ t('电脑体检报告') }}</h2>
          <span :key="stamp" role="status" class="stamp">{{ stamp }}</span>
        </div>
        <div class="metadata">
          <span v-if="data && !scanning">{{ t('已检查 {count} 个软件', { count: data.installed_apps.length }) }}</span>
          <time v-if="checkedAt && !scanning && !failed" :datetime="checkedAt.toISOString()">
            {{ checkedAt.toDateString() === new Date().toDateString() ? t('今天') : checkedAt.toLocaleDateString(locale) }} {{ checkedAt.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' }) }}
          </time>
          <span v-if="demo">{{ t('示例数据') }}</span>
        </div>
      </div>
      <button class="refresh" :disabled="scanning || busy" @click="emit('refresh')">
        <RefreshCw :class="scanning && 'animate-spin'" />{{ scanning ? t('体检中') : t('重新体检') }}
      </button>
    </header>
    <div class="spread" :class="{ split: current && graphOpen }">
      <div class="ledger">
        <Alert v-if="data?.warnings.length" variant="warning" class="my-2">
          <AlertTriangle class="size-4 shrink-0" />
          <details class="min-w-0 break-words text-xs">
            <summary class="cursor-pointer">{{ t('部分记录未能读取，结果可能不完整。') }}</summary>
            <p v-for="(warning, i) in data.warnings" :key="i" class="selectable mt-1">{{ warning }}</p>
          </details>
        </Alert>
        <div v-if="!visible.length || scanning" class="empty" role="status">
          <Search class="size-10 text-brand" /><p>{{ empty }}</p>
        </div>
        <template v-else>
          <div class="line columns">
            <span>{{ t('序号') }}</span><span>{{ t('项目') }}</span><span>{{ t('问题原因') }}</span>
            <button v-if="current && !graphOpen" class="link" @click="graphOpen = true"><GitFork />{{ t('关联分析') }}</button>
          </div>
          <article v-for="(item, index) in visible" :key="item.id">
            <div class="line entry">
              <span class="number">{{ String(index + 1).padStart(2, '0') }}</span>
              <button class="name" :title="item.name" :aria-expanded="openId === item.id" @click="openId = openId === item.id ? '' : item.id">
                <ChevronDown :class="openId !== item.id && '-rotate-90'" />
                <span>{{ reportName(item) }}</span>
              </button>
              <div class="reason">
                <strong v-if="item.priority === 'priority'" class="text-warning">{{ t('优先核对') }} · </strong>
                <span v-for="reason in item.reasons" :key="reason">{{ item.host ? t('指向推广网站') : t(reason) }}</span>
              </div>
              <button class="skip" :disabled="busy" @click="ignore(item)">{{ locale === 'zh-CN' ? t('本次忽略') : t('仅本次忽略') }}</button>
            </div>
            <Motion v-if="current?.id === item.id" :initial="{ opacity: 0, y: -5 }" :animate="{ opacity: 1, y: 0 }" :transition="MOTION_FAST" class="sheet">
              <table>
                <thead><tr><th>{{ t('选择') }}</th><th>{{ t('项目类型') }}</th><th>{{ t('名称') }}</th></tr></thead>
                <tbody>
                  <tr v-for="row in rowsFor(item)" :key="row.key"
                    :class="{ highlighted: graphOpen && (focusKey === row.key || focusKey === row.kind) }">
                    <td>
                      <Checkbox :aria-label="t(row.label) + ' ' + row.name" :model-value="selected.has(row.key)" :disabled="busy"
                        @update:model-value="toggle(row, $event)" />
                    </td>
                    <td><button @click="focus(row)"><component :is="icons[row.kind]" />{{ t(row.label) }}</button></td>
                    <td><button :title="row.target" @click="focus(row)">{{ row.kind === 'installed_app' ? reportName(item) : row.name }}</button></td>
                  </tr>
                </tbody>
              </table>
              <div class="evidence-links">
                <button class="link" :aria-expanded="evidenceOpen" @click="evidenceOpen = !evidenceOpen"><Info />{{ evidenceOpen ? t('收起依据') : t('查看判断依据') }}</button>
                <button class="link" :disabled="busy" @click="emit('review', item)">{{ t('检查全部关联项') }}<ChevronRight /></button>
              </div>
              <dl v-if="evidenceOpen" class="selectable grid grid-cols-[minmax(0,30%)_minmax(0,1fr)] gap-x-5 gap-y-1 break-all border-t py-3 text-sm">
                <dt>{{ t('位置') }}</dt><dd>{{ item.path }}</dd>
                <template v-if="item.host"><dt>{{ t('目标域名') }}</dt><dd>{{ item.host }}</dd></template>
                <template v-else>
                  <dt>{{ t('发布者') }}</dt><dd>{{ item.publisher || t('未知发布者') }}</dd>
                  <dt>{{ t('数字签名') }}</dt><dd>{{ item.signer || t('未获取签名信息') }}</dd>
                </template>
                <template v-for="launch in item.launches" :key="launch.target"><dt>{{ launch.name }}</dt><dd>{{ launch.target }}</dd></template>
              </dl>
            </Motion>
          </article>
        </template>
        <div v-if="ignored.size" class="my-4 text-sm [overflow-wrap:anywhere]">
          <div v-for="item in items.filter(i => ignored.has(i.id))" :key="item.id" class="flex items-center justify-between gap-3 py-2 text-muted-foreground">
            <span>{{ item.name }}</span><button class="link" :disabled="busy" @click="emit('toggle-ignore', item.id); openId = item.id"><RotateCcw />{{ t('移回待核对') }}</button>
          </div>
        </div>
        <details v-if="data && !scanning" class="mt-4 text-[13px] text-muted-foreground">
          <summary class="w-fit cursor-pointer">{{ t('体检检查了什么？') }}</summary>
          <p class="mt-2 leading-6">{{ t('体检会比对软件目录、进程、注册表启动项、启动文件夹、自动服务和计划任务，检查异常路径、多种启动途径和推广类网页快捷方式。只分析能识别的本地程序路径，不扫描文件内容，也不能替代杀毒软件。') }}</p>
          <p>{{ t('这些迹象不代表软件一定有害。先核对来源，再决定是否清理。') }}</p>
        </details>
      </div>
      <RelationMap v-if="current && graphOpen && !scanning" :key="current.id" class="inspector" :item="current" :rows="rowsFor(current)"
        :focus-key="focusKey" @focus="focusKey = $event" @close="graphOpen = false; focusKey = ''" />
    </div>
    <footer>
      <strong>{{ t('已选') }} <b>{{ count }}</b> {{ locale === 'en-US' && count === 1 ? 'item' : t('项') }}</strong>
      <span>{{ t('确认前不会删除任何内容') }}</span>
      <button class="preview" :disabled="!count || busy || scanning" @click="emit('preview', requests)">
        {{ t('预览清理方案') }} <ArrowRight />
      </button>
    </footer>
  </div>
</template>

<style scoped>
.report {
  --gutter: clamp(18px, 2.2vw, 36px);
  --pad: calc(max(0px, (100% - 1480px) / 2) + var(--gutter));
  --number: 52px;
  --rule: 1px solid var(--paper-rule);
  height: 100cqh; min-height:480px; display:flex; flex-direction:column;
  font-size:14px; color:var(--foreground);
  background:radial-gradient(ellipse at 60% 40%, var(--card), transparent 78%),var(--background);
}
.masthead { display:flex; align-items:center; margin-inline:var(--pad); height:98px; gap:18px; border-bottom:2px solid; flex:none; }
.masthead img { width:146px; margin-bottom:-6px; align-self:flex-end; position:relative; pointer-events:none; }
h2 { font-size:26px; letter-spacing:-.03em; font-weight:750; line-height:1.25; }
.stamp { display:inline-block; position:relative; color:var(--brand); font-size:16px; font-weight:700; border:2px solid; border-radius:5px; padding:2px 7px; transform:rotate(-5deg); animation:stamp .32s ease-out; }
.stamp::after { content:''; position:absolute; right:-1.14em; top:-.65em; width:1em; height:1em; background:currentColor; clip-path:polygon(0 63%,5% 4%,23% 0,20% 57%,74% 15%,84% 28%,30% 74%,98% 80%,97% 99%,10% 90%); }
.metadata { display:flex; flex-wrap:wrap; align-items:center; margin-top:.55em; color:var(--muted-foreground); font-size:13px; }
.metadata > * + *::before { content:'·'; margin-inline:.55em; }
button { cursor:pointer; }
button:disabled { cursor:not-allowed; }
.refresh, .preview { display:inline-flex; align-items:center; justify-content:center; gap:.7em; margin-left:auto; flex:none; font-weight:750; border:1.5px solid; transition:transform .15s,background-color .15s; }
.refresh { padding-inline:16px; height:36px;font-size:14px; border-radius:2em; margin-right:.7vw; }
.refresh:hover { background:var(--brand-soft); }
.refresh svg,.preview svg { width:1.15em;height:1.15em;stroke-width:2.5; }
.spread { min-height:0;flex:1;display:grid;grid-template-rows:minmax(0,1fr);padding:16px var(--pad); }
.spread.split { grid-template-columns:minmax(0,1fr) clamp(336px,36%,510px); }
.ledger { overflow:auto; scroll-padding-top:48px; overflow-wrap:anywhere;min-height:0;padding-right:14px;scrollbar-gutter:stable; }
.inspector { min-width:0;min-height:0;overflow:auto;padding-left:18px;border-left:var(--rule); }
.line { display:grid;grid-template-columns:var(--number) 36% minmax(0,1fr) auto;align-items:baseline; }
.columns { position:sticky; top:0; z-index:2; background:var(--background); font-size:13px;color:var(--secondary-foreground);font-weight:600;border-bottom:var(--rule);padding:10px 0; }
article { border-bottom:var(--rule); }
.entry { padding:1em 0; align-items:start; }
.number,.name { font-weight:650; font-size:15px; line-height:1.4; }
.name { min-width:0; text-align:left; display:flex; gap:.55em; align-items:flex-start; padding-right:.65em; overflow-wrap:anywhere; }
.name svg { flex:none; height:1.4em; width:1em; stroke-width:3; transition:transform .18s; }
.name:hover,.skip:hover,.link:hover { color:var(--brand); }
.reason { min-width:0; padding-right:.7em; line-height:1.55; }
.skip { line-height:1.9; text-decoration:underline; text-underline-offset:4px; font-size:.92em; color:var(--secondary-foreground); }
.sheet { margin-left:var(--number); }
table { width:100%; border:var(--rule); border-radius:6px; border-collapse:separate; border-spacing:0; overflow:hidden; table-layout:fixed; }
th,td { padding:9px 12px; font-size:13px; font-weight:500; text-align:left; line-height:1.35; overflow-wrap:anywhere; }
th { font-size:.92em; color:var(--secondary-foreground); }
th:first-child,td:first-child { width:64px; text-align:center; padding-inline:.25em; }
th:nth-child(2) { width:30%; }
th+th,td+td { border-left:var(--rule); }
td { border-top:var(--rule); }
td button { display:flex; gap:.6em; align-items:center; text-align:left; width:100%; }
td svg { width:1.25em; height:1.25em; flex:none; stroke-width:2.35; }
td :deep([role=checkbox]) { width:1.42em;height:1.42em;margin:auto;border-width:1.5px; }
td :deep([role=checkbox] svg) { width:1.05em;height:1.05em; }
tbody tr:hover,.highlighted { background:var(--brand-soft); }
.evidence-links { display:flex;justify-content:space-between;gap:1em;padding:.7em 0; }
.link { flex:none; display:inline-flex; gap:.3em; align-items:center; font-size:13px;color:var(--muted-foreground); }
.link svg { width:1.15em;height:1.15em; }
.empty { display:flex;flex-direction:column;align-items:center;gap:1rem;padding:10vh 2rem; }
footer { flex:none; display:flex;gap:20px; align-items:center; background:var(--brand-soft); border:1.5px solid #573199; border-radius:14px 14px 0 0; padding:0 var(--pad); border-bottom:none; height:62px; }
footer strong { font-size:16px; }
footer b { font-size:18px; color:var(--brand); }
footer span { border-left:var(--rule); padding-left:20px; font-size:13px; }
.preview { background:var(--primary); color:white; font-size:15px; min-width:172px; height:38px; padding-inline:18px; border-color:#191322; border-radius:10px; box-shadow:0 2px 0 #1c1226; }
.preview:disabled { background:#7351c6; box-shadow:none; }
.preview:enabled:hover { transform:translateY(-2px); }
.preview:enabled:active { transform:translateY(2px); box-shadow:none; }
.inspecting { animation:investigate 1.3s ease-in-out infinite alternate;transform-origin:30% 90%; }
@keyframes investigate { to { transform:rotate(-4deg) translateX(5px); } }
@keyframes stamp { from {opacity:0; transform:scale(1.4) rotate(-12deg);} 65% {transform:scale(.94) rotate(-7deg);} }
@media (max-height:710px),(max-width:1050px) {
  .report { --number:42px; }
  .masthead { height:76px;gap:14px; }
  .masthead img { width:114px;margin-bottom:-5px; }
  .masthead h2 { font-size:23px; }
  .stamp { font-size:14px; }
  .stamp::after { top:-.35em }
  .spread { padding-block:10px; }
  .entry { padding-block:9px; }
  .inspector { padding-left:12px; }
  th, td { padding-block:7px; }
  footer { height:56px; }
}
:lang(en) td, :lang(en) th { padding-inline:.5em; }
@media (prefers-reduced-motion:reduce) { .inspecting,.stamp { animation:none; } }
</style>
