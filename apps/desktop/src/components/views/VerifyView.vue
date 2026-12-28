<script setup lang="ts">
import { computed, ref } from 'vue'
import { Activity, AlertTriangle, ArrowLeft, CheckCircle2, RefreshCw, ShieldAlert } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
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
</script>

<template>
  <Card class="space-y-4 p-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="min-w-0 flex-1 space-y-1">
        <div class="flex flex-wrap items-center gap-2">
          <Button variant="ghost" size="sm" class="-ml-2" @click="emit('back')">
            <ArrowLeft class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('返回清理工作台') }}
          </Button>
          <Badge v-if="targetName" variant="secondary">{{ t('当前目标：{name}', { name: targetName }) }}</Badge>
        </div>
        <h2 class="text-base font-semibold text-foreground">{{ t('重启后复检对比') }}</h2>
        <p class="max-w-2xl text-sm text-muted-foreground">
          {{ t('对比上次清理报告与当前系统实时扫描，精确区分「已清除 / 仍然存在 / 新出现复活 / 受保护保留」。') }}
        </p>
      </div>
      <div class="flex shrink-0 flex-wrap items-center gap-2">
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
      <Alert :variant="verifyReport.summary_clean ? 'success' : 'warning'">
        <CheckCircle2 v-if="verifyReport.summary_clean" class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <AlertTriangle v-else class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
          <span>
            {{
              verifyReport.summary_clean
                ? t('全部正常清除，没有发现残留或复活。')
                : t('检测到仍存在或新出现的目标项，请检查以下明细。')
            }}
          </span>
          <Button v-if="!verifyReport.summary_clean" variant="outline" size="sm" @click="emit('trace-creator')">
            <Activity class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('去追踪创建者') }}
          </Button>
        </div>
      </Alert>

      <!-- Filterable summary counters -->
      <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">
        <button
          type="button"
          class="cursor-pointer rounded-lg border px-3 py-2 text-left transition-colors"
          :class="filter === 'all' ? 'border-brand bg-brand-soft' : 'bg-muted/30 hover:bg-muted/60'"
          @click="filter = 'all'"
        >
          <div class="text-xs text-muted-foreground">{{ t('总计') }}</div>
          <div class="font-mono text-lg font-medium text-foreground tabular-nums">{{ stats.total }}</div>
        </button>
        <button
          type="button"
          class="cursor-pointer rounded-lg border px-3 py-2 text-left transition-colors"
          :class="filter === 'removed' ? 'border-success bg-success/10' : 'bg-muted/30 hover:bg-muted/60'"
          @click="filter = filter === 'removed' ? 'all' : 'removed'"
        >
          <div class="text-xs text-muted-foreground">{{ t('已清除') }}</div>
          <div class="font-mono text-lg font-medium text-success tabular-nums">{{ stats.removed }}</div>
        </button>
        <button
          type="button"
          class="cursor-pointer rounded-lg border px-3 py-2 text-left transition-colors"
          :class="filter === 'still_present' ? 'border-destructive bg-destructive/10' : 'bg-muted/30 hover:bg-muted/60'"
          @click="filter = filter === 'still_present' ? 'all' : 'still_present'"
        >
          <div class="text-xs text-muted-foreground">{{ t('仍然存在') }}</div>
          <div class="font-mono text-lg font-medium text-destructive tabular-nums">{{ stats.stillPresent }}</div>
        </button>
        <button
          type="button"
          class="cursor-pointer rounded-lg border px-3 py-2 text-left transition-colors"
          :class="filter === 'newly_appeared' ? 'border-destructive bg-destructive/10' : 'bg-muted/30 hover:bg-muted/60'"
          @click="filter = filter === 'newly_appeared' ? 'all' : 'newly_appeared'"
        >
          <div class="text-xs text-muted-foreground">{{ t('新出现/复活') }}</div>
          <div class="font-mono text-lg font-medium text-destructive tabular-nums">{{ stats.newlyAppeared }}</div>
        </button>
        <button
          type="button"
          class="cursor-pointer rounded-lg border px-3 py-2 text-left transition-colors"
          :class="filter === 'protected_kept' ? 'border-success bg-success/10' : 'bg-muted/30 hover:bg-muted/60'"
          @click="filter = filter === 'protected_kept' ? 'all' : 'protected_kept'"
        >
          <div class="text-xs text-muted-foreground">{{ t('受保护保留') }}</div>
          <div class="font-mono text-lg font-medium text-foreground tabular-nums">{{ stats.protectedKept }}</div>
        </button>
      </div>

      <Alert v-if="verifyReport.warnings?.length" variant="warning">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="space-y-1 text-xs">
          <div class="font-medium">{{ t('复检提示（{count} 条）', { count: verifyReport.warnings.length }) }}</div>
          <div v-for="(w, idx) in verifyReport.warnings" :key="idx" class="selectable">
            <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
          </div>
        </div>
      </Alert>

      <div v-if="filteredEntries.length" class="divide-y overflow-hidden rounded-lg border">
        <div v-for="(entry, i) in filteredEntries" :key="i" class="flex flex-wrap items-center justify-between gap-4 px-4 py-3 text-sm">
          <div class="min-w-0 flex-1 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="truncate text-sm font-medium text-foreground">{{ entry.product_name }}</span>
              <span class="text-xs text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[entry.kind]) }}</span>
            </div>
            <div class="truncate font-mono text-xs text-secondary-foreground selectable">{{ entry.target }}</div>
            <div class="text-xs text-muted-foreground">{{ localizeOutcomeMessage(entry.detail) }}</div>
          </div>
          <div class="flex shrink-0 items-center gap-2">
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
        </div>
      </div>
      <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-8 text-center text-xs text-muted-foreground">
        {{ t('暂无符合筛选条件的复检项。') }}
      </div>
    </template>

    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-12 text-center text-sm text-muted-foreground">
      {{ t('点击「立即复检」对比上次清理结果；如无上次清理报告，请先在清理工作台执行清理。') }}
    </div>
  </Card>
</template>
