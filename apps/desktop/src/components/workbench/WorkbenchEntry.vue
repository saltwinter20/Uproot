<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { ArrowRight, Check, File, FolderOpen, LayoutGrid, Layers, List, Monitor, RefreshCw, Search, ScanSearch, X, Activity, Boxes } from 'lucide-vue-next'
import { Motion } from 'motion-v'
import Mole from '@/components/ui/Mole.vue'
import CopyPath from '@/components/ui/CopyPath.vue'
import ProgramIcon from './ProgramIcon.vue'
import Button from '@/components/ui/Button.vue'
import { MOTION_FAST } from '@/lib/motion'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import { buildUnifiedCandidates, looksLikePath, type UnifiedCandidate } from '@/lib/plainFindings'
import type { RulePackSummary, TargetCandidateList, TargetSeed } from '@/types/uproot'

const props = defineProps<{
  targetPathInput: string
  dragActive: boolean
  busy: boolean
  isDemoMode: boolean
  rulePacks: RulePackSummary[]
  pickerLoading: boolean
  pickerData: TargetCandidateList | null
}>()

const emit = defineEmits<{
  'update:targetPathInput': [value: string]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'analyze-target': [path: string]
  'browse-target': [kind: 'file' | 'folder']
  'rule-scan': []
  'refresh-picker': []
  'select-seed': [seed: TargetSeed, labelPath: string]
}>()

const tabs = [
  { value: 'installed', label: '已安装软件', icon: Boxes },
  { value: 'shortcuts', label: '快捷方式', icon: Monitor },
  { value: 'processes', label: '运行进程', icon: Activity },
  { value: 'all', label: '全部来源', icon: Layers },
] as const
const source = ref<(typeof tabs)[number]['value']>('installed')
const isPath = computed(() => looksLikePath(props.targetPathInput))
const view = ref<'list' | 'grid'>()
const counts = computed(() => {
  const installed = props.pickerData?.installed_apps.length ?? 0
  const shortcuts = props.pickerData?.shortcuts.length ?? 0
  const processes = props.pickerData?.processes.length ?? 0
  return { installed, shortcuts, processes, all: installed + shortcuts + processes }
})
const list = computed(() => view.value ? view.value === 'list' : counts.value[source.value] <= 6)
const selectedKey = ref('')
const shelf = ref<HTMLElement>()
const icons = ref<Record<string, string>>({})
const iconError = ref('')
const candidates = computed(() => buildUnifiedCandidates(props.pickerData, isPath.value ? '' : props.targetPathInput, source.value))
const selected = computed(() => candidates.value.find(item => item.key === selectedKey.value) ?? candidates.value[0])
const shortcuts = computed(() => new Map(props.pickerData?.shortcuts.map(sc => [sc.path, sc.target_path])))
const selectedApp = computed(() => {
  const seed = selected.value?.seed
  if (seed?.kind !== 'installed_app') return undefined
  return props.pickerData?.installed_apps.find(app => app.registry_key === seed.registry_key)
})
const path = computed(() => {
  if (isPath.value) return props.targetPathInput.trim()
  const item = selected.value
  if (item?.seed.kind === 'installed_app') return item.seed.install_location || item.seed.registry_key
  return item?.seed.kind === 'process' ? item.seed.executable_path : item?.labelPath
})
function iconOf(item: UnifiedCandidate) {
  const path = item.seed.kind === 'installed_app' ? item.seed.registry_key :
    item.seed.kind === 'shortcut' ? shortcuts.value.get(item.seed.path) : item.labelPath
  return path ? icons.value[path] : undefined
}
async function loadIcons() {
  if (props.isDemoMode || !navigator.userAgent.includes('Windows')) return
  iconError.value = ''
  try {
    icons.value = await invoke<Record<string, string>>('library_icons')
  } catch (error) {
    iconError.value = String(error)
  }
}
onMounted(loadIcons)
watch(() => props.pickerData, (_data, old) => { if (old) void loadIcons() })
watch([source, () => props.targetPathInput], () => {
  if (!candidates.value.some(item => item.key === selectedKey.value)) selectedKey.value = ''
  shelf.value?.scrollTo({ top: 0 })
})
function inspect() {
  if (props.busy || props.pickerLoading) return
  if (isPath.value) emit('analyze-target', props.targetPathInput.trim())
  else if (selected.value) emit('select-seed', selected.value.seed, selected.value.labelPath)
}
function choose(item: UnifiedCandidate) {
  if (isPath.value) emit('update:targetPathInput', '')
  selectedKey.value = item.key
}
const scope = computed(() => props.rulePacks.map(p => p.id === 'qihoo-360' ? t('360 系列软件') : p.name).join(' / '))
</script>

<template>
  <div class="library-page" @dragover.prevent="emit('update:dragActive', true)" @dragleave.prevent="emit('update:dragActive', false)" @drop.prevent="emit('browser-drop', $event)">
    <header>
      <h2 class="page-title shrink-0">{{ t('软件库') }}</h2>
      <span v-if="isDemoMode" class="shrink-0 text-xs text-muted-foreground">{{ t('示例数据，非本机结果') }}</span>
      <div class="search">
        <Search class="size-[17px]" />
        <input :value="targetPathInput" :aria-label="t('搜索软件或粘贴路径')" :placeholder="t('搜索名称、发布者或路径')" class="selectable min-w-0 flex-1 outline-none"
          @input="emit('update:targetPathInput', eventInputValue($event))"
          @keydown.esc="emit('update:targetPathInput', '')" @keydown.enter.prevent="inspect" />
        <button v-if="targetPathInput" :aria-label="t('清空')" @click="emit('update:targetPathInput', '')"><X class="size-4" /></button>
      </div>
      <Button size="icon" variant="ghost" :disabled="busy || pickerLoading" :aria-label="t('刷新列表')" @click="emit('refresh-picker')"><RefreshCw class="size-[18px]" :class="pickerLoading && 'animate-spin'" /></Button>
    </header>
    <div v-if="iconError || pickerData?.warnings.length" class="max-h-24 overflow-auto text-xs text-warning">
      <p v-if="iconError">{{ iconError }}</p>
      <p v-for="w in pickerData?.warnings" :key="w">{{ w }}</p>
    </div>
    <div class="workspace">
      <section>
        <div class="sources" role="group" :aria-label="t('来源')">
          <button v-for="tab in tabs" :key="tab.value" class="source" :aria-pressed="source === tab.value" @click="source = tab.value">
            <component :is="tab.icon" class="size-[17px] shrink-0" />{{ t(tab.label) }} <span class="tabular-nums text-xs">{{ counts[tab.value] }}</span>
          </button>
          <div class="views">
            <button :aria-label="t('网格视图')" :aria-pressed="!list" @click="view = 'grid'"><LayoutGrid /></button>
            <button :aria-label="t('列表视图')" :aria-pressed="list" @click="view = 'list'"><List /></button>
          </div>
        </div>
        <div ref="shelf" class="shelf">
          <p v-if="pickerLoading" class="py-12 text-center" role="status">{{ t('正在读取本机快捷方式、已安装程序与进程列表…') }}</p>
          <div v-else-if="!candidates.length" class="space-y-3 py-12 text-center">
            <p>{{ pickerData ? t('未找到匹配项。') : t('暂无软件列表') }}</p>
            <Button v-if="source !== 'all'" variant="outline" @click="source = 'all'">{{ t('在全部来源中查找') }}</Button>
          </div>
          <Motion v-else :key="source + list" :initial="{ opacity: 0, y: 4 }" :animate="{ opacity: 1, y: 0 }" :transition="MOTION_FAST" :class="list ? 'rows' : 'tiles'">
            <button v-for="item in candidates" :key="item.key" type="button" :title="item.labelPath" :disabled="busy" class="app"
              :aria-pressed="!isPath && selected?.key === item.key" @click="choose(item)">
              <ProgramIcon :item="item" :png="iconOf(item)" :demo="isDemoMode" />
              <span class="min-w-0"><strong>{{ item.name }}</strong><small v-if="list">{{ item.subtitle.split(' · ').map(part => t(part)).join(' · ') }}</small></span>
              <span v-if="list && item.labelPath !== item.name" class="row-path">{{ item.labelPath }}</span>
              <small v-if="list && item.badge">{{ t(item.badge) }}</small>
              <Check v-if="!isPath && selected?.key === item.key" class="chosen" />
            </button>
          </Motion>
        </div>
      </section>
      <aside>
        <div class="inspector">
          <Motion v-if="selected && !isPath" :key="selected.key" :initial="{ opacity: 0, x: 5 }" :animate="{ opacity: 1, x: 0 }" :transition="MOTION_FAST">
            <div class="flex items-center gap-3">
              <ProgramIcon class="size-10 shrink-0" :item="selected" :png="iconOf(selected)" :demo="isDemoMode" />
              <div class="min-w-0">
                <h3 class="selectable line-clamp-2 [overflow-wrap:anywhere] text-[15px] font-bold" :title="selected.name">{{ selected.name }}</h3>
                <p class="text-xs text-muted-foreground">{{ selectedApp ? t('已安装程序') : selected.subtitle.split(' · ').map(part => t(part)).join(' · ') }}</p>
              </div>
            </div>
            <dl v-if="selectedApp" class="mt-4 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 border-t pt-3">
              <dt>{{ t('发布者') }}</dt><dd>{{ selectedApp.publisher || t('未知') }}</dd>
              <dt>{{ t('版本') }}</dt><dd>{{ selectedApp.display_version || t('未知') }}</dd>
            </dl>
          </Motion>
          <strong v-else>{{ isPath ? t('检查此路径') : t('选择要检查的软件') }}</strong>
          <div v-if="path" class="mt-3">
            <p class="text-xs text-muted-foreground">{{ !isPath && selectedApp && !selectedApp.install_location ? t('注册表路径') : t('路径') }}</p>
            <CopyPath :key="path" class="location" :path="path" />
          </div>
          <p class="mt-4 mb-2 text-xs text-muted-foreground">{{ t('先查看关联项，不会删除文件。') }}</p>
          <Button class="w-full" :disabled="busy || pickerLoading || (!isPath && !selected)" @click="inspect">{{ isPath ? t('检查此路径') : t('检查关联项') }} <ArrowRight class="size-4" /></Button>
        </div>
        <div v-if="!isDemoMode" class="pocket" :class="{ dragging: dragActive }">
          <Mole pose="library" />
          <div class="sleeve">
            <p>{{ t('拖入文件或文件夹') }}</p>
            <div class="mt-2 flex flex-wrap justify-center gap-1">
              <Button size="sm" variant="outline" :disabled="busy" @click="emit('browse-target', 'file')"><File class="size-3.5" />{{ t('文件') }}</Button>
              <Button size="sm" variant="outline" :disabled="busy" @click="emit('browse-target', 'folder')"><FolderOpen class="size-3.5" />{{ t('文件夹') }}</Button>
            </div>
          </div>
        </div>
        <div v-if="scope" class="mt-5 border-t pt-3 text-xs">
          <div class="flex items-center justify-between gap-2">
            <strong>{{ t('软件已卸载？') }}</strong>
            <Button size="sm" variant="link" :disabled="busy" @click="emit('rule-scan')"><ScanSearch class="size-4" />{{ t('扫描残留') }}</Button>
          </div>
          <p class="leading-5 text-muted-foreground">{{ t('内置残留规则仅覆盖：{scope}。', { scope }) }}</p>
        </div>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.library-page { display:flex; flex-direction:column; height:100cqh; max-width:1350px; margin:auto; padding:clamp(16px,2.5vh,24px) clamp(24px,3vw,40px); font-size:13px }
header,.sources,.source { display:flex; align-items:center }
header { gap:14px; border-bottom:2px solid; padding-bottom:13px }
.workspace { display:grid; grid-template-rows:minmax(0,1fr); grid-template-columns:minmax(0,1fr) clamp(272px,26%,336px); gap:clamp(18px,2vw,32px); min-height:0; flex:1; padding-top:20px }
section { display:flex; flex-direction:column; min-width:0; min-height:0 }
button:not(:disabled) { cursor:pointer }
.sources { gap:4px; flex-wrap:wrap; padding-bottom:12px; border-bottom:1px solid var(--paper-rule) }
.source { gap:6px; padding:7px 10px; border-radius:7px; color:var(--muted-foreground); transition:background .16s }
.source:hover { background:var(--muted) }
.source[aria-pressed=true] { background:var(--brand-soft); color:var(--brand); font-weight:650 }
aside { min-width:0; overflow:auto; padding:0 4px 6px }
.inspector { padding:18px; border:1.5px solid; background:var(--card); border-radius:12px; box-shadow:0 3px var(--foreground) }
dt { color:var(--muted-foreground); font-size:12px }
dd { min-width:0; overflow-wrap:anywhere; user-select:text }
.location :deep(span) { white-space:normal; overflow-wrap:anywhere; font-family:var(--font-sans); display:block; max-height:6em; overflow:auto; text-overflow:clip }
.location :deep(div) { justify-content:space-between }
.pocket { display:flex; align-items:center; margin-top:20px; padding:10px; gap:8px; font-size:12px; background:var(--brand-soft); border:1px dashed var(--brand); border-radius:10px }
.sleeve { flex:1; text-align:center }
.sleeve button { padding:4px 7px; font-size:12px }
.pocket .mole { width:24%; transition:transform .2s }
.pocket:hover .mole,.dragging .mole { transform:translateY(-4px) rotate(-4deg) }
.dragging { outline:2px solid var(--brand); outline-offset:-2px }
.chosen { width:17px; height:17px; padding:2px; border-radius:50%; color:white; background:var(--brand) }
.tiles .chosen { position:absolute; right:8px; top:8px }
.rows .chosen { position:absolute; right:12px }
.rows .app { margin-bottom:4px }
.search { display:flex;align-items:center;gap:9px; flex:1;min-width:0;max-width:520px;margin-left:auto;border:1.5px solid;border-radius:30px; padding:7px 14px; }
.search:focus-within { border-color:var(--brand);box-shadow:0 0 0 3px var(--brand-soft); }
.views { display:flex;border:1.5px solid;border-radius:9px; overflow:hidden;margin-left:auto; }
.views button { padding:6px 10px; }
.views svg { width:17px;height:17px; }
.views button+button { border-left:1px solid; }
.views [aria-pressed=true] { background:var(--chart-node); }
.shelf { min-height:0;flex:1; overflow:auto; padding:10px 2px; }
.tiles { display:grid;grid-template-columns:repeat(auto-fill,minmax(140px,1fr));gap:12px; }
.app { position:relative;display:flex; gap:10px; align-items:center; padding:12px; border:1.5px solid transparent;border-radius:12px;min-width:0; }
.app:hover { background:var(--muted); }
.app[aria-pressed=true] { background:var(--chart);border-color:var(--brand); }
.app > :first-child { flex:none; width:44px;height:44px;transition:transform .18s; }
.app:hover > :first-child { transform:translateY(-3px); }
.app strong { font-size:13px;font-weight:600; overflow-wrap:anywhere; }
.tiles .app { flex-direction:column; padding-top:16px; min-height:108px; }
.tiles strong { display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden; }
.rows .app { width:100%; text-align:left; padding:7px 42px 7px 14px; }
.rows .app > :first-child { width:32px;height:32px; }
.rows .app > span:nth-child(2) { flex:1; }
.row-path { display:none }
@media (min-width:1160px) {
  .row-path { display:block; width:38%; font-size:12px; color:var(--muted-foreground); text-overflow:ellipsis; overflow:hidden; white-space:nowrap }
}
.rows small { font-size:12px; display:block; color:var(--muted-foreground);overflow-wrap:anywhere; }
@media (max-width:1080px) {
  .source { padding-inline:6px; gap:4px }
  .views button { padding:6px 8px }
  .inspector { padding:14px }
}
</style>
