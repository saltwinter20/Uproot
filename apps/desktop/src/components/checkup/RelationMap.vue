<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Box, CalendarDays, Cog, Focus, FolderOpen, GitFork, Globe2, Maximize, Minimize, Minus, Monitor, Plus, Power, X } from 'lucide-vue-next'
import { t } from '@/lib/i18n'
import type { CheckupItem } from '@/lib/checkup'
import { reportName, type ReportRow } from '@/lib/reportRows'
import Dialog from '@/components/ui/Dialog.vue'

const props = defineProps<{ item: CheckupItem; rows: ReportRow[]; focusKey: string }>()
const emit = defineEmits<{ close: []; focus: [key: string] }>()
const full = ref(false)
const zoom = ref(1)
const offset = ref({ x: 0, y: 0 })
let drag: { x: number; y: number } | null = null

const middle = computed(() => props.rows.filter(r =>
  ['run_key', 'scheduled_task', 'startup_file', 'service'].includes(r.kind),
))
const groups = computed(() => [...new Set(middle.value.map(r => r.kind))].map(kind => ({
  kind, rows: middle.value.filter(row => row.kind === kind),
})))
const appRow = computed(() => props.rows.find(r => r.kind === 'installed_app' || r.kind === 'shortcut'))
const processRow = computed(() => props.rows.find(r => r.kind === 'process'))
const endpoint = computed(() => props.item.host || props.item.path.split(/[\\/]/).pop())
const icon: Partial<Record<ReportRow['kind'], typeof Power>> = { run_key: Power, scheduled_task: CalendarDays, startup_file: FolderOpen, service: Cog }
const details = computed(() => {
  if (props.focusKey === 'destination') return [props.item.host || props.item.path]
  if (props.focusKey === 'identity' || props.focusKey === appRow.value?.key) return [props.item.name, props.item.path, props.item.publisher, props.item.signer].filter(Boolean)
  return props.rows.filter(r => r.key === props.focusKey || r.kind === props.focusKey).map(r => r.target)
})
// One fork per actual launch method; top and bottom ports share the same axis.
function connector(index: number) {
  const x = 400 * (index + .5) / groups.value.length
  const y = 150
  return `M200 38 C200 118 ${x} 70 ${x} ${y} C${x} 230 200 182 200 262`
}
function setZoom(value: number) {
  zoom.value = Math.max(.5, Math.min(2, Math.round(value * 10) / 10))
}
function fit() {
  zoom.value = 1
  offset.value = { x: 0, y: 0 }
}
function startDrag(event: PointerEvent) {
  if (event.button !== 0 || !(event.currentTarget instanceof HTMLElement) ||
      (event.target instanceof Element && event.target.closest('button'))) return
  event.currentTarget.setPointerCapture(event.pointerId)
  drag = { x: event.clientX - offset.value.x, y: event.clientY - offset.value.y }
}
function pan(event: PointerEvent) {
  if (drag) offset.value = { x: event.clientX - drag.x, y: event.clientY - drag.y }
}
function focus(key: string) {
  emit('focus', key === props.focusKey ? '' : key)
}
watch(() => props.item.id, fit)
watch(full, fit)
</script>

<template>
  <component :is="full ? Dialog : 'section'" v-bind="full ? { open: true, title: t('关联分析'), contentClass: 'max-w-[94vw]' } : {}"
    @update:open="full = false">
    <div class="map" :class="{ full }">
      <div class="map-title">
        <GitFork class="size-[1.15em] rotate-90" :stroke-width="2.5" /> {{ t('关联分析') }}
        <button type="button" class="ml-auto" :aria-label="t('关闭')" @click="full ? full = false : emit('close')">
          <X class="size-[1.25em]" />
        </button>
      </div>
      <div class="viewport" @pointerdown="startDrag" @pointermove="pan" @lostpointercapture="drag = null">
        <div class="world" :class="{ dense: groups.length > 2 }" :style="{ transform: 'translate(' + offset.x + 'px,' + offset.y + 'px) scale(' + zoom + ')' }">
          <svg class="absolute inset-0 size-full" viewBox="0 0 400 300" preserveAspectRatio="none" fill="none" aria-hidden="true">
            <template v-if="groups.length">
              <path v-for="(group, i) in groups" :key="group.kind" :d="connector(i)" pathLength="1" />
            </template>
            <path v-else d="M200 38 V262" />
          </svg>
          <button class="node root" :class="{ focused: focusKey && focusKey === (appRow?.key ?? 'identity') }"
            :title="item.name" @click="focus(appRow?.key ?? 'identity')">
            <Box class="size-[1.45em] shrink-0" /><span>{{ reportName(item) }}</span>
          </button>
          <div v-if="groups.length" class="branches" :style="{ gridTemplateColumns: 'repeat(' + groups.length + ', minmax(0, 1fr))' }" :class="{ single: groups.length === 1 }">
            <button v-for="group in groups" :key="group.kind" class="node" :title="group.rows.map(r => r.name).join(' / ')"
              :class="{ focused: focusKey === group.kind || group.rows.some(row => row.key === focusKey) }"
              @click="focus(group.kind)">
              <component :is="icon[group.kind]" class="size-[1.4em] shrink-0" />
              <span>{{ group.kind === 'run_key' ? t('登录启动') : t(group.rows[0]?.label ?? '') }}</span>
            </button>
          </div>
          <button class="node end" :class="{ focused: focusKey === (processRow?.key ?? 'destination') }"
            :title="item.host || item.path" @click="focus(processRow?.key ?? 'destination')">
            <component :is="item.host ? Globe2 : item.seed.kind === 'installed_app' && !item.launches.length ? Monitor : Cog" class="size-[1.45em] shrink-0" />
            <span>{{ endpoint }}</span>
          </button>
        </div>
      </div>

      <div v-if="details.length" class="selectable mx-3 max-h-16 overflow-auto rounded-lg border bg-card p-2.5 text-[13px]">
        <p v-for="(line, i) in details" :key="i" class="break-all">{{ line }}</p>
      </div>
      <div class="tools">
        <button :aria-label="full ? t('退出全屏') : t('全屏查看')" @click="full = !full"><component :is="full ? Minimize : Maximize" /></button>
        <div class="flex">
          <button :aria-label="t('缩小')" :disabled="zoom <= .5" @click="setZoom(zoom - .1)"><Minus /></button>
          <button :aria-label="t('适应视图')" :title="t('适应视图')" class="zoom" @click="fit">{{ Math.round(zoom * 100) }}% <Focus /></button>
          <button :aria-label="t('放大')" :disabled="zoom >= 2" @click="setZoom(zoom + .1)"><Plus /></button>
        </div>
      </div>
    </div>
  </component>
</template>

<style scoped>
.map {
  background-color: var(--chart);
  background-image: radial-gradient(var(--chart-dot) 1px, transparent 1.2px);
  background-size: 15px 15px;
  border: 1.5px solid var(--chart-line);
  border-radius: 15px;
  display: flex; flex-direction: column; overflow: hidden;
  height: 100%; min-height: 295px; max-height: 560px;
  font-size: 14px;
}
.map.full { max-height:none; height: 90vh; font-size: 16px; }
.map-title,.tools { display:flex; align-items:center; gap:.65em; padding: .65em .85em; }
.map-title { font-size:16px; font-weight:700; padding:12px 16px; background:var(--chart); }
.map-title button { color:var(--foreground); }
button { cursor:pointer; }
.viewport { flex:1; min-height:0; position:relative; overflow:hidden; cursor:grab; touch-action:none; }
.viewport:active { cursor:grabbing; }
.world { position:absolute; inset:0; width:100%; max-width:860px; margin:auto; }
path { stroke:var(--brand); stroke-width:1.6; }
.node {
  display:flex; justify-content:center; align-items:center; gap:.55em; font-weight:600;
  background:var(--card); padding:.54em .7em; border:1.5px solid var(--foreground);
  border-radius:.75em; position:relative; min-width:0; width:min(90%,165px); justify-self:center;
  transition:background .15s, border-color .15s, box-shadow .15s;
}
path[pathLength] { stroke-dasharray:1; animation:trace .55s ease-out; }
@keyframes trace { from {stroke-dashoffset:1;} to {stroke-dashoffset:0;} }
.node span { min-width:0; overflow-wrap:anywhere; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.node::before,.node::after {
  content:'';position:absolute;left:50%;width:.75em;height:.75em;border:2px solid var(--brand);
  border-radius:50%; background:var(--chart); transform:translate(-50%, -50%);top:-1px;
}
.node::after { top:calc(100% + 1px); }
.node.root::before,.node.end::after { display:none; }
.root,.end { position:absolute;left:50%;transform:translate(-50%,-50%); background:var(--chart-node); width:max-content; max-width:86%; padding-inline:1.25em; }
.root { top:12.67%; border-color:var(--brand); }
.end { top:87.33%; }
.branches { display:grid; width:100%; position:absolute; top:50%; transform:translateY(-50%); }
.dense .node { font-size:.82em; padding-block:.35em; }
.dense .branches { row-gap:.55em; }
:lang(en) .branches .node { font-size:.86em; width:94%; padding-inline:.35em; }
:lang(en) .branches .node span { min-width:0; overflow-wrap:anywhere; white-space:normal; line-height:1.1; }
.branches.single .node { width: max-content; max-width:90%; }
.dense .branches .node { flex-direction:column; width:94%; gap:.25em; padding-inline:.1em; }
.dense .branches .node span { min-width:0; overflow-wrap:anywhere; white-space:normal; line-height:1.2; }
.node:hover,.node.focused { border-color:var(--brand); box-shadow:0 0 0 4px var(--chart-dot); }
.tools { justify-content:space-between; font-size:.9em; }
.tools button { height:2.3em; padding-inline:.6em; display:flex; align-items:center; gap:.5em; background:var(--card); border:1px solid var(--input); border-radius:.45em; }
.tools svg { width:1.15em; height:1.15em; }
.tools button:hover { background:var(--accent); }
.tools button:disabled { opacity:.5; cursor:default; }
.tools .zoom { border-radius:0; border-inline:0; font-variant-numeric:tabular-nums; }
.tools div button:first-child { border-radius:.45em 0 0 .45em; }
.tools div button:last-child { border-radius:0 .45em .45em 0; }
</style>
