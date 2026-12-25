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
    <div class="text-sm font-semibold">{{ t('证据链详情') }}</div>
    <template v-if="finding">
      <div class="space-y-2 text-xs">
        <div>
          <div class="text-muted-foreground">{{ t('编号') }}</div>
          <div class="font-mono selectable">{{ finding.id }}</div>
        </div>
        <div>
          <div class="text-muted-foreground">{{ t('目标路径 / 标识') }}</div>
          <div class="mt-1 break-all rounded bg-muted/60 p-2 font-mono selectable">{{ finding.target }}</div>
        </div>
        <div v-if="finding.signer">
          <div class="text-muted-foreground">{{ t('数字签名 / 发布者') }}</div>
          <div class="break-all font-mono selectable">{{ finding.signer }}</div>
        </div>
        <div v-if="finding.uninstall_cmd">
          <div class="text-muted-foreground">{{ t('卸载命令') }}</div>
          <div class="mt-1 break-all rounded bg-muted/60 p-2 font-mono selectable">{{ finding.uninstall_cmd }}</div>
        </div>
        <div class="flex flex-wrap gap-1.5">
          <Badge v-if="finding.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
          <Badge v-if="finding.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
        </div>
        <div v-if="!finding.removable && finding.protection_reason">
          <Alert variant="success">
            <Lock class="mt-0.5 h-4 w-4 shrink-0" />
            <span>{{ t(PROTECTION_LABELS[finding.protection_reason]) }}</span>
          </Alert>
        </div>
      </div>
      <div class="space-y-2 border-t pt-3">
        <div class="text-xs font-medium text-muted-foreground">{{ t('命中证据 (总分 {score})', { score: finding.score }) }}</div>
        <div
          v-for="(ev, idx) in finding.evidence"
          :key="idx"
          class="space-y-1 rounded-md border bg-muted/30 p-2.5 text-xs"
        >
          <div class="flex items-center justify-between font-medium">
            <span>{{ ev.source }}</span>
            <Badge variant="outline">+{{ ev.weight }}</Badge>
          </div>
          <div class="text-muted-foreground selectable">{{ localizeEvidenceDetail(ev.detail) }}</div>
        </div>
      </div>
    </template>
    <div v-else class="text-xs text-muted-foreground">{{ t('点击左侧任意条目查看完整证据链。') }}</div>
  </Card>
</template>
