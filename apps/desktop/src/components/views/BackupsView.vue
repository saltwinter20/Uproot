<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ArrowRight, ChevronLeft, ChevronRight, Folder, FolderOpen, RefreshCw } from 'lucide-vue-next'
import Mole from '@/components/ui/Mole.vue'
import CopyPath from '@/components/ui/CopyPath.vue'
import Button from '@/components/ui/Button.vue'
import { t } from '@/lib/i18n'
import { ARTIFACT_KIND_LABELS, type BackupSummary } from '@/types/uproot'

const props = defineProps<{
  backups: BackupSummary[]
  loading: boolean
  loadError: string
  busy: boolean
}>()

const emit = defineEmits<{
  refresh: []
  report: []
  restore: [manifestPath: string]
}>()

const selected = ref('')
const current = computed(() => props.backups.find(b => b.manifest_id === selected.value) ?? props.backups[0])
const index = computed(() => props.backups.findIndex(b => b === current.value))
const newer = computed(() => props.backups[index.value - 1])
const older = computed(() => props.backups[index.value + 1])
const rail = ref<HTMLElement>()
const products = computed(() => [...new Set(current.value?.items.map(i => i.product_name).filter(Boolean))].join('、'))
watch(current, () => {
  const button = rail.value?.children[index.value]
  if (button) button.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}, { flush: 'post' })
function date(iso: string) {
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString([], { dateStyle: 'short', timeStyle: 'short' })
}
</script>

<template>
  <section class="mx-auto max-w-[1120px]" :class="{ populated: current }">
    <header class="desk-heading">
      <h1>{{ t('备份档案') }}</h1>
      <Button variant="ghost" size="sm" :title="t('刷新备份列表')" :aria-label="t('刷新备份列表')" :disabled="loading || busy" @click="emit('refresh')">
        <RefreshCw class="size-4" :class="loading && 'animate-spin'" />
      </Button>
    </header>
    <p v-if="loadError" role="alert" class="my-5 break-all text-sm text-destructive">{{ loadError }}</p>
    <p v-else-if="loading && !current" role="status" class="py-16 text-center text-sm">{{ t('正在加载备份清单…') }}</p>
    <div v-else-if="!current" class="empty-state sheet-turn">
      <div class="archive-art" aria-hidden="true">
        <Mole pose="archive" class="w-28" />
        <span><FolderOpen class="size-5" />Uproot</span>
      </div>
      <div>
        <h2 class="text-lg font-bold">{{ t('暂无备份记录') }}</h2>
        <p class="mt-2 mb-5 text-sm leading-6 text-muted-foreground">{{ t('确认清理后，Uproot 会自动保存备份清单。届时你可以按时间查看记录，核对哪些项目能恢复。') }}</p>
        <Button :disabled="busy" @click="emit('report')">{{ t('查看体检报告') }}<ArrowRight class="size-4" /></Button>
      </div>
    </div>
    <div v-if="backups.length > 1" class="flex items-center gap-3 py-1">
      <button :aria-label="t('较新备份')" :disabled="!newer" @click="newer && (selected = newer.manifest_id)"><ChevronLeft /></button>
      <div ref="rail" class="rail">
        <button v-for="b in backups" :key="b.manifest_id" :aria-pressed="b === current" :title="b.created_at" @click="selected = b.manifest_id">
          {{ date(b.created_at) }}
          <component :is="b === current ? FolderOpen : Folder" class="size-8" />
        </button>
      </div>
      <button :aria-label="t('较早备份')" :disabled="!older" @click="older && (selected = older.manifest_id)"><ChevronRight /></button>
    </div>
    <div v-if="current" class="folder">
      <time :datetime="current.created_at">{{ date(current.created_at) }}</time>
      <article :key="current.manifest_id" class="sheet-turn">
        <header class="flex items-center gap-4">
          <span class="font-mono font-bold text-brand">#{{ String(backups.length - index).padStart(3, '0') }}</span>
          <h2 class="flex-1 truncate text-lg font-bold" :title="products">{{ products || t('清理备份') }} · {{ current.items_count }} {{ t('项') }}</h2>
          <span class="case-stamp">{{ current.restore_point_created ? t('含还原点') : t('未创建还原点') }}</span>
          <Mole pose="archive" class="w-[72px]" />
        </header>
        <div class="records">
          <table class="paper-table">
            <thead><tr><th class="w-1/2">{{ t('备份项目') }}</th><th class="w-[18%]">{{ t('类型') }}</th><th>{{ t('保存内容') }}</th></tr></thead>
            <tbody class="selectable">
              <tr v-for="(item, i) in current.items" :key="i">
                <td><strong>{{ item.display_name || item.target }}</strong><p v-if="item.display_name !== item.target && item.display_name" class="truncate text-xs text-muted-foreground" :title="item.target">{{ item.target }}</p></td>
                <td>{{ t(ARTIFACT_KIND_LABELS[item.kind]) }}</td>
                <td :title="item.restore_error || item.backup_file || ''">
                  <span v-if="item.availability === 'restorable'">{{ item.backup_file?.split(/[\\/]/).pop() }}</span>
                  <span v-else-if="item.availability === 'record_only'" class="text-muted-foreground">{{ t('仅记录（不可恢复）') }}</span>
                  <span v-else class="text-destructive">{{ t('备份文件不可用') }}</span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
        <footer class="mt-3 flex items-center gap-5 border-t pt-3">
          <CopyPath :path="current.backup_dir" />
          <Button :disabled="busy || loading" @click="emit('restore', current.manifest_path)">{{ t('核对恢复范围') }}<ArrowRight class="size-4" /></Button>
        </footer>
      </article>
    </div>
  </section>
</template>

<style scoped>
button:not(:disabled) { cursor:pointer }
button:disabled { opacity:.35 }
.rail { flex:1; display:flex; overflow:auto; background:linear-gradient(var(--paper-rule),var(--paper-rule)) center calc(100% - 7px)/100% 2px no-repeat }
.rail button { flex:0 0 auto; display:grid; justify-items:center; gap:4px; padding:4px 20px; font-size:12px; font-variant-numeric:tabular-nums }
.rail svg { fill:#ffdc84; stroke-width:1.5; transition:transform .18s }
.rail button:hover svg { transform:translateY(-3px) }
.rail button:after { content:''; width:8px; height:8px; background:currentColor; border-radius:50% }
.rail [aria-pressed=true] { color:var(--brand); font-weight:700 }
.rail [aria-pressed=true] svg { fill:#bc9aff }
/* Keep the heading and restore controls outside the scrolling records. */
.populated { display:flex; flex-direction:column; max-height:calc(100cqh - 60px) }
.populated > :not(.folder) { flex:none }
.folder { display:flex; flex-direction:column; min-height:0; position:relative; margin-top:52px; background:#ffcf70; padding:10px; box-shadow:0 3px var(--foreground); isolation:isolate }
.folder,.folder time,article,.folder:before { border:1.6px solid var(--foreground); border-radius:12px }
.empty-state { display:flex; align-items:center; gap:48px; max-width:590px; margin:clamp(64px,18vh,215px) auto 0; padding-inline:12px }
.archive-art { isolation:isolate; position:relative; flex:none; display:grid; justify-items:center; width:158px; padding-bottom:58px }
.archive-art:before,.archive-art:after { content:''; position:absolute; bottom:5px; width:94%; height:84px; background:var(--brand-soft); border:1.5px solid; border-radius:9px; transform:rotate(-7deg); z-index:-1 }
.archive-art:after { transform:rotate(5deg); background:var(--card); height:78px }
.archive-art > span:not(.mole) { position:absolute; bottom:0; width:100%; display:flex; align-items:center; justify-content:center; gap:6px; height:72px; border:1.5px solid; border-radius:8px 8px 13px 13px; background:#ffd478; color:#24182f; font-weight:700; font-size:14px; box-shadow:0 3px currentColor }
.archive-art .mole { transition:transform .23s }
.empty-state:has(button:hover) .mole { transform:translateY(-6px) rotate(-4deg) }
.folder time { position:absolute; bottom:calc(100% + 6px); left:30px; padding:6px 16px; background:#ffcf70; color:#24182f; font-size:13px; font-weight:650; border-radius:10px 10px 0 0; border-bottom:none }
.folder:before { content:''; position:absolute; inset:-7px 24px 24px; background:var(--card); z-index:-1 }
article { display:flex; flex-direction:column; min-height:0; background:var(--card); padding:0 20px 16px }
article header, article footer { flex:none }
article header { padding:4px 0 8px }
.paper-table :is(th,td) { padding:8px 12px }
@media (max-height:710px) {
  .folder { margin-top:50px; padding:8px }
  article { padding:0 14px 12px }
  article header .mole { width:54px }
}
</style>
