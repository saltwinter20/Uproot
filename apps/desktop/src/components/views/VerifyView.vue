<script setup lang="ts">
import { computed, ref } from 'vue'
import { LayoutGroup, Motion } from 'motion-v'
import { Activity, AlertTriangle, ArrowLeft, CheckCircle2, RefreshCw, ShieldAlert } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Mole from '@/components/ui/Mole.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import { computeVerifyStats } from '@/lib/workbench'
import {
  ARTIFACT_KIND_LABELS,
  VERIFY_STATUS_LABELS,
  type VerifyReport,
  type VerifyStatus,
} from '@/types/uproot'
import type { VerifyFilter } from '@/types/view'

const props = defineProps<{
  verifyReport: VerifyReport | null
  targetName: string | null
  deferredCount: number
  failedCount: number
  busy: boolean
}>()

const emit = defineEmits<{
  verify: []
  back: []
  'retry-failed': []
  'open-safemode': []
  'trace-creator': []
}>()

const filter = ref<VerifyFilter>('all')

const stats = computed(() => computeVerifyStats(props.verifyReport))
const clean = computed(() => props.verifyReport?.summary_clean && stats.value.total > 0 && !stats.value.unverified)

const counterItems = computed<{ key: VerifyFilter; label: string; count: number; tone: string }[]>(() => [
  { key: 'all', label: t('总计'), count: stats.value.total, tone: 'text-foreground' },
  { key: 'removed', label: t('已清除'), count: stats.value.removed, tone: 'text-success' },
  { key: 'still_present', label: t('仍然存在'), count: stats.value.stillPresent, tone: 'text-destructive' },
  { key: 'newly_appeared', label: t('新出现/复活'), count: stats.value.newlyAppeared, tone: 'text-destructive' },
  { key: 'unverified', label: t('未核实'), count: stats.value.unverified, tone: 'text-warning' },
  { key: 'protected_kept', label: t('受保护保留'), count: stats.value.protectedKept, tone: 'text-foreground' },
])

const filteredEntries = computed(() => {
  const entries = props.verifyReport?.entries ?? []
  if (filter.value === 'all') return entries
  return entries.filter((e) => e.status === filter.value)
})

function verifyStatusVariant(st: VerifyStatus): 'success' | 'destructive' | 'warning' {
  if (st === 'removed' || st === 'protected_kept') return 'success'
  if (st === 'unverified') return 'warning'
  return 'destructive'
}

function toggleCounterFilter(key: VerifyFilter) {
  if (key === 'all') filter.value = 'all'
  else filter.value = filter.value === key ? 'all' : key
}
</script>

<template>
  <section class="verification sheet-turn mx-auto max-w-[1050px]">
    <div class="desk-heading mb-0! flex-wrap">
      <Mole pose="verify" class="w-20" />
      <div class="min-w-[200px] flex-1 space-y-1">
        <div class="flex flex-wrap items-center gap-2">
          <Button variant="ghost" size="sm" class="-ml-2" @click="emit('back')">
            <ArrowLeft class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('返回清理工作台') }}
          </Button>
          <Badge v-if="targetName" variant="secondary" class="min-w-0 max-w-full">
            <span class="truncate" :title="targetName">{{ t('当前目标：{name}', { name: targetName }) }}</span>
          </Badge>
        </div>
        <h1>{{ t('复检对比') }}</h1>
      </div>
      <div class="flex max-w-full flex-wrap items-center gap-2">
        <Button v-if="failedCount > 0" variant="destructive" size="sm" :disabled="busy" @click="emit('retry-failed')">
          <RefreshCw class="h-3.5 w-3.5 stroke-[1.6]" />
          {{ t('重试失败项 ({count})', { count: failedCount }) }}
        </Button>
        <Button v-if="deferredCount > 0" variant="outline" size="sm" @click="emit('open-safemode')">
          <ShieldAlert class="h-3.5 w-3.5 stroke-[1.6]" />
          {{ t('前往安全模式 ({count})', { count: deferredCount }) }}
        </Button>
        <Button :disabled="busy" @click="emit('verify')">
          <CheckCircle2 class="h-4 w-4 stroke-[1.6]" />
          {{ verifyReport ? t('重新复检') : t('立即复检') }}
        </Button>
      </div>
    </div>

    <template v-if="verifyReport">
      <Alert :variant="clean ? 'success' : 'warning'">
        <CheckCircle2 v-if="clean" class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <AlertTriangle v-else class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
          <span v-if="clean" class="case-stamp text-success!">{{ t('复检通过') }}</span>
          <span>
            {{
              clean
                ? t('全部正常清除，没有发现残留或复活。')
                : t('有项目待确认或缺少复检结果，请查看明细。')
            }}
          </span>
          <Button v-if="!clean" variant="outline" size="sm" @click="emit('trace-creator')">
            <Activity class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('去追踪创建者') }}
          </Button>
        </div>
      </Alert>

      <!-- Filterable summary counters with shared layout-id underline -->
      <LayoutGroup id="verify-counters">
        <div class="grid grid-cols-6 gap-2">
          <button
            v-for="item in counterItems"
            :key="item.key"
            type="button"
            class="relative flex cursor-pointer items-center justify-between gap-1 overflow-hidden rounded-lg px-3 py-2 text-left transition-colors hover:bg-muted/60"
            :class="filter === item.key && 'border-brand/50 bg-brand-soft/60'"
            :aria-pressed="filter === item.key"
            @click="toggleCounterFilter(item.key)"
          >
            <Motion
              v-if="filter === item.key"
              layout-id="verify-counter-active"
              :transition="MOTION_SPRING_SNAPPY"
              class="pointer-events-none absolute inset-x-0 bottom-0 h-0.5 bg-brand"
            />
            <div class="text-xs text-muted-foreground">{{ item.label }}</div>
            <div class="font-mono text-sm font-medium tabular-nums" :class="item.tone">{{ item.count }}</div>
          </button>
        </div>
      </LayoutGroup>

      <Alert v-if="verifyReport.warnings?.length" class="max-h-24 overflow-auto" variant="warning">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="space-y-1 text-xs">
          <div class="font-medium">{{ t('复检提示（{count} 条）', { count: verifyReport.warnings.length }) }}</div>
          <div v-for="(w, idx) in verifyReport.warnings" :key="idx" class="selectable break-all">
            <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
          </div>
        </div>
      </Alert>

      <div v-if="filteredEntries.length" :key="filter" class="records">
        <table class="paper-table bg-card">
          <thead><tr><th>{{ t('清理前') }}</th><th>{{ t('当前复检') }}</th></tr></thead>
          <tbody>
            <tr v-for="(entry,i) in filteredEntries" :key="i">
              <td>
                <template v-if="entry.status !== 'newly_appeared'">
                  <strong>{{ entry.product_name }}</strong> · {{ t(ARTIFACT_KIND_LABELS[entry.kind]) }}
                  <p class="selectable mt-1 font-mono text-xs">{{ entry.target }}</p>
                </template>
                <span v-else>{{ t('上次未发现') }}</span>
              </td>
              <td>
                <p v-if="entry.status === 'newly_appeared'" class="selectable mb-2">{{ entry.product_name }} · {{ t(ARTIFACT_KIND_LABELS[entry.kind]) }} · {{ entry.target }}</p>
                <div class="flex flex-wrap items-center gap-2">
                  <Button
                    v-if="entry.status === 'newly_appeared'"
                    variant="outline"
                    size="sm"
                    @click="emit('trace-creator')"
                  >
                    {{ t('去追踪创建者') }}
                  </Button>
                  <Button
                    v-else-if="entry.status === 'still_present' && deferredCount > 0"
                    variant="outline"
                    size="sm"
                    @click="emit('open-safemode')"
                  >
                    {{ t('安全模式') }}
                  </Button>
                  <Badge :variant="verifyStatusVariant(entry.status)">
                    {{ t(VERIFY_STATUS_LABELS[entry.status] ?? entry.status) }}
                  </Badge>
                </div>
                <p class="mt-1 text-xs text-muted-foreground">{{ localizeOutcomeMessage(entry.detail) }}</p>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-8 text-center text-xs text-muted-foreground">
        {{ t('暂无符合筛选条件的复检项。') }}
      </div>
    </template>

    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-12 text-center text-sm text-muted-foreground">
      {{ t('点击「立即复检」对比上次清理结果；如无上次清理报告，请先在清理工作台执行清理。') }}
    </div>
  </section>
</template>

<style scoped>
.verification { display:flex; flex-direction:column; gap:12px; max-height:calc(100cqh - 2 * var(--page-inset)) }
.verification > :not(.records) { flex:none }
@media (max-height:710px) {
  .verification { gap:8px }
  .desk-heading .mole { width:60px }
  .verification > [role=alert] { padding-block:7px }
  .records td { padding-block:7px }
}
</style>
