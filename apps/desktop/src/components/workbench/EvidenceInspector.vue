<script setup lang="ts">
import { Lock } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Card from '@/components/ui/Card.vue'
import { localizeEvidenceDetail, t } from '@/lib/i18n'
import { PROTECTION_LABELS, type Finding } from '@/types/uproot'

defineProps<{
  finding: Finding | null
}>()
</script>

<template>
  <Card class="sticky top-0 space-y-4 p-4">
    <div class="flex items-center justify-between gap-2 border-b pb-3">
      <div class="text-sm font-semibold text-foreground">{{ t('证据链详情') }}</div>
      <span v-if="finding" class="font-mono text-xs text-muted-foreground selectable">{{ finding.id }}</span>
    </div>

    <template v-if="finding">
      <!-- Evidence score bar: compact precision meter -->
      <div class="space-y-2 rounded-lg border bg-muted/35 p-3">
        <div class="flex items-center justify-between text-xs">
          <span class="text-muted-foreground">{{ t('证据总分') }}</span>
          <span class="font-mono font-semibold text-foreground tabular-nums">
            {{ finding.score }}<span class="font-normal text-muted-foreground"> / 100</span>
          </span>
        </div>
        <div class="h-1.5 w-full overflow-hidden rounded-full bg-muted">
          <div
            class="h-full rounded-full transition-[width] duration-300"
            :class="!finding.removable ? 'bg-success' : finding.likely_needs_safemode ? 'bg-destructive' : 'bg-brand'"
            :style="{ width: `${Math.min(100, Math.max(0, finding.score))}%` }"
          />
        </div>
      </div>

      <div class="space-y-3 text-xs">
        <div class="space-y-1">
          <div class="text-muted-foreground">{{ t('目标路径 / 标识') }}</div>
          <div class="break-all rounded-lg border bg-muted/40 px-3 py-2 font-mono text-foreground selectable">{{ finding.target }}</div>
        </div>
        <div v-if="finding.signer" class="space-y-1">
          <div class="text-muted-foreground">{{ t('数字签名 / 发布者') }}</div>
          <div class="break-all font-mono text-secondary-foreground selectable">{{ finding.signer }}</div>
        </div>
        <div v-if="finding.uninstall_cmd" class="space-y-1">
          <div class="text-muted-foreground">{{ t('卸载命令') }}</div>
          <div class="break-all rounded-lg border bg-muted/40 px-3 py-2 font-mono text-foreground selectable">{{ finding.uninstall_cmd }}</div>
        </div>
        <div v-if="finding.requires_admin || finding.likely_needs_safemode" class="flex flex-wrap gap-2">
          <Badge v-if="finding.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
          <Badge v-if="finding.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
        </div>
        <div v-if="!finding.removable && finding.protection_reason">
          <Alert variant="success">
            <Lock class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
            <span>{{ t(PROTECTION_LABELS[finding.protection_reason]) }}</span>
          </Alert>
        </div>
      </div>

      <div class="space-y-2 border-t pt-3">
        <div class="flex items-center justify-between text-xs font-medium text-muted-foreground">
          <span>{{ t('证据明细') }}</span>
          <span class="font-mono tabular-nums">{{ finding.evidence.length }}</span>
        </div>
        <div
          v-for="(ev, idx) in finding.evidence"
          :key="idx"
          class="space-y-1 rounded-lg border bg-muted/30 p-3 text-xs"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="truncate font-mono font-medium text-foreground">{{ ev.source }}</span>
            <span class="shrink-0 font-mono text-xs font-medium text-brand tabular-nums">+{{ ev.weight }}</span>
          </div>
          <div class="text-muted-foreground selectable">{{ localizeEvidenceDetail(ev.detail) }}</div>
        </div>
      </div>
    </template>

    <div v-else class="py-8 text-center text-xs text-muted-foreground">
      {{ t('点击左侧任意条目查看完整证据链。') }}
    </div>
  </Card>
</template>
