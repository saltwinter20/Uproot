<script setup lang="ts">
import { computed } from 'vue'
import { ChevronRight, ArrowRight } from 'lucide-vue-next'
import Mole from '@/components/ui/Mole.vue'
import CopyPath from '@/components/ui/CopyPath.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
import {
  ARTIFACT_KIND_LABELS,
  type CleanupPlan,
  type Finding,
  type RemoveReport,
  type ScanReport,
  type VerifyReport,
} from '@/types/uproot'
import type { CleanupResultGroup, RemoveSummary } from '@/types/view'

const props = defineProps<{
  removeReport: RemoveReport
  scanReport: ScanReport | null
  cleanupPlan: CleanupPlan | null
  summary: RemoveSummary
  resultGroups: CleanupResultGroup[]
  failedCount: number
  protectedCount: number
  targetName: string | null
  targetModeActive: boolean
  verifyReport: VerifyReport | null
  showDetails: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:showDetails': [value: boolean]
  'retry-failed': []
  verify: []
  'open-safemode': []
  'open-immunize': []
  'open-watch': []
  'open-verify': []
  'open-backups': []
  'restore-backup': []
  'new-task': []
}>()

const itemLookup = computed(() => {
  const map = new Map<string, Finding>()
  for (const f of props.scanReport?.findings ?? []) map.set(f.id, f)
  for (const f of props.cleanupPlan?.items ?? []) map.set(f.id, f)
  return map
})

const processedTotal = computed(() => props.summary.succeeded + props.summary.alreadyGone)
</script>

<template>
  <section class="sheet-turn mx-auto max-w-[900px] space-y-4">
    <div class="desk-heading">
      <h1>{{ t('清理回执') }}</h1>
      <span class="truncate text-sm" :title="targetName || undefined">{{ targetName }}</span>
      <Button class="ml-auto" variant="outline" size="sm" :disabled="busy" @click="emit('new-task')">{{ t('清理其他软件') }}</Button>
    </div>
    <div class="receipt">
      <header class="flex items-center gap-4">
        <Mole pose="stamp" class="w-20" />
        <h2 class="flex-1 text-base font-semibold">{{ summary.tone !== 'success' ? summary.headline : removeReport.reboot_recommended ? t('建议重启后复检，确认是否还有残留。') : t('复检可确认是否还有残留。') }}</h2>
        <span class="case-stamp">{{ t('已处理 {count} 项', {count: processedTotal}) }}</span>
      </header>
      <div v-for="group in resultGroups" :key="group.status" class="flex items-center gap-4 py-2 text-sm">
        <Badge :variant="group.variant">{{ group.label }}</Badge>
        <span class="max-w-[60%] truncate text-xs text-muted-foreground">{{ [...new Set(group.outcomes.map(o => t(ARTIFACT_KIND_LABELS[o.kind])))].join(' · ') }}</span>
        <span class="flex-1 border-b-2 border-dotted" />{{ t('{count} 项', {count: group.outcomes.length}) }}
      </div>
      <div v-if="removeReport.backup_manifest_path" class="mt-3 flex items-center gap-3 border-t pt-3">
        <CopyPath :path="removeReport.backup_manifest_path" />
        <Button variant="ghost" size="sm" :disabled="busy" @click="emit('open-backups')">{{ t('备份档案') }}</Button>
        <Button variant="outline" size="sm" :disabled="busy" @click="emit('restore-backup')">{{ t('恢复这次备份') }}</Button>
      </div>
      <button class="mt-3 mb-1 flex cursor-pointer items-center gap-2 text-xs text-brand" :aria-expanded="showDetails" @click="emit('update:showDetails', !showDetails)">
        {{ showDetails ? t('收起明细') : t('查看本次清理明细（{count} 项）', { count: removeReport.outcomes.length }) }}
        <ChevronRight class="size-4 transition-transform" :class="showDetails && 'rotate-90'" />
      </button>
    <Collapsible reveal :open="showDetails" @update:open="emit('update:showDetails', $event)">
      <template #trigger>
        <div class="hidden" aria-hidden="true" />
      </template>
      <Card class="overflow-hidden rounded-2xl">
        <ScrollArea viewport-class="max-h-[clamp(144px,calc(100cqh-440px),340px)] p-4">
          <div class="space-y-3">
            <div v-if="removeReport.backup_manifest_path" class="break-all font-mono text-[11px] text-muted-foreground selectable">
              {{ t('备份清单:') }} {{ removeReport.backup_manifest_path }}
            </div>
            <div v-for="group in resultGroups" :key="group.status" class="space-y-1.5">
              <Badge :variant="group.variant">{{ group.label }} {{ group.outcomes.length }}</Badge>
              <div
                v-for="o in group.outcomes"
                :key="o.finding_id"
                class="space-y-0.5 rounded-lg bg-muted/40 px-3 py-2 text-xs"
              >
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate font-medium text-foreground">
                      {{ itemLookup.get(o.finding_id)?.display_name || o.target }}
                    </span>
                    <span class="shrink-0 text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
                  </div>
                  <span class="min-w-0 break-all text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</span>
                </div>
                <div class="break-all font-mono text-xs text-muted-foreground selectable">{{ o.target }}</div>
              </div>
            </div>
          </div>
        </ScrollArea>
      </Card>
    </Collapsible>
    </div>
    <div class="action-strip">
      <Button v-if="failedCount" variant="destructive" :disabled="busy" @click="emit('retry-failed')">{{ t('重试失败项 ({count})', { count: failedCount }) }}</Button>
      <Button v-if="removeReport.deferred_items.length" variant="outline" :disabled="busy" @click="emit('open-safemode')">{{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}</Button>
      <Button variant="ghost" :disabled="busy" @click="emit('open-watch')">{{ t('追查来源') }}</Button>
      <Button variant="outline" :disabled="busy" @click="emit('open-immunize')">{{ t('防止复活') }}</Button>
      <Button v-if="verifyReport" class="ml-auto" :disabled="busy" @click="emit('open-verify')">{{ t('查看复检结果') }}</Button>
      <Button v-else class="ml-auto" :disabled="busy" @click="emit('verify')">{{ t('立即复检') }}<ArrowRight class="size-4" /></Button>
    </div>
  </section>
</template>

<style scoped>
.receipt { background:var(--card); padding:4px 28px 24px; border:1.5px solid; border-radius:10px; box-shadow:0 3px var(--foreground) }
.receipt header { border-bottom:2px dashed var(--paper-rule); margin-bottom:10px }
</style>
