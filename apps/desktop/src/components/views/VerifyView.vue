<script setup lang="ts">
import { AlertTriangle, CheckCircle2 } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
import {
  ARTIFACT_KIND_LABELS,
  VERIFY_STATUS_LABELS,
  type VerifyReport,
  type VerifyStatus,
} from '@/types/uproot'

defineProps<{
  verifyReport: VerifyReport | null
  busy: boolean
}>()

const emit = defineEmits<{
  verify: []
}>()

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
        <h2 class="text-base font-semibold text-foreground">{{ t('重启后复检对比') }}</h2>
        <p class="max-w-2xl text-sm text-muted-foreground">
          {{ t('对比上次清理报告与当前系统实时扫描，精确区分「已清除 / 仍然存在 / 新出现复活 / 受保护保留」。') }}
        </p>
      </div>
      <Button class="shrink-0" :disabled="busy" @click="emit('verify')">
        <CheckCircle2 class="h-4 w-4 stroke-[1.6]" />
        {{ t('立即复检') }}
      </Button>
    </div>
    <Alert v-if="verifyReport" :variant="verifyReport.summary_clean ? 'success' : 'warning'">
      <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <span>
        {{
          verifyReport.summary_clean
            ? t('未发现残留或复活项，受保护数据已按预期保留。')
            : t('检测到仍存在或新出现的目标项，请检查以下明细。')
        }}
      </span>
    </Alert>
    <Alert v-if="verifyReport?.warnings?.length" variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <div class="space-y-1 text-xs">
        <div class="font-medium">{{ t('复检提示（{count} 条）', { count: verifyReport.warnings.length }) }}</div>
        <div v-for="(w, idx) in verifyReport.warnings" :key="idx" class="selectable">
          <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
        </div>
      </div>
    </Alert>
    <div v-if="verifyReport" class="divide-y overflow-hidden rounded-lg border">
      <div v-for="(entry, i) in verifyReport.entries" :key="i" class="flex items-center justify-between gap-4 px-4 py-3 text-sm">
        <div class="min-w-0 space-y-1">
          <div class="flex flex-wrap items-center gap-2">
            <span class="truncate text-sm font-medium text-foreground">{{ entry.product_name }}</span>
            <span class="text-xs text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[entry.kind]) }}</span>
          </div>
          <div class="truncate font-mono text-xs text-secondary-foreground selectable">{{ entry.target }}</div>
          <div class="text-xs text-muted-foreground">{{ localizeOutcomeMessage(entry.detail) }}</div>
        </div>
        <Badge :variant="verifyStatusVariant(entry.status)">
          {{ t(VERIFY_STATUS_LABELS[entry.status] ?? entry.status) }}
        </Badge>
      </div>
    </div>
    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-12 text-center text-sm text-muted-foreground">
      {{ t('点击「立即复检」对比上次清理结果；如无上次清理报告，请先在清理工作台执行清理。') }}
    </div>
  </Card>
</template>
