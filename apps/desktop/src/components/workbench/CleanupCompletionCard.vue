<script setup lang="ts">
import { computed } from 'vue'
import {
  Activity,
  AlertTriangle,
  Archive,
  CheckCircle2,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
} from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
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
</script>

<template>
  <Transition name="card-reveal">
    <Card class="overflow-hidden border bg-card">
      <div class="space-y-4 p-6">
        <div class="flex flex-wrap items-start justify-between gap-4">
          <div class="flex min-w-0 items-start gap-3">
            <div
              class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg"
              :class="
                summary.tone === 'destructive'
                  ? 'bg-destructive/12 text-destructive'
                  : summary.tone === 'warning'
                    ? 'bg-warning/12 text-warning'
                    : 'bg-success/12 text-success'
              "
            >
              <AlertTriangle v-if="summary.tone === 'destructive'" class="h-5 w-5 stroke-[1.6]" />
              <ShieldAlert v-else-if="summary.tone === 'warning'" class="h-5 w-5 stroke-[1.6]" />
              <CheckCircle2 v-else class="h-5 w-5 stroke-[1.6]" />
            </div>
            <div class="min-w-0 space-y-1">
              <div class="flex flex-wrap items-center gap-2">
                <h2 class="text-base font-semibold text-foreground">{{ summary.headline }}</h2>
                <Badge v-if="targetName" variant="secondary">
                  {{ targetName }}
                </Badge>
              </div>
              <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground tabular-nums">
                <span v-if="summary.succeeded > 0">{{ t('已处理 {count}', { count: summary.succeeded }) }}</span>
                <span v-if="summary.alreadyGone > 0">· {{ t('已不存在 {count}', { count: summary.alreadyGone }) }}</span>
                <span v-if="summary.deferred > 0" class="font-medium text-warning">· {{ t('需安全模式 {count}', { count: summary.deferred }) }}</span>
                <span v-if="summary.failed > 0" class="font-medium text-destructive">· {{ t('失败 {count}', { count: summary.failed }) }}</span>
                <span v-if="summary.skipped > 0">· {{ t('跳过 {count}', { count: summary.skipped }) }}</span>
                <span v-if="removeReport.backup_manifest_path">· {{ t('备份已保存，可随时恢复') }}</span>
              </div>
              <div v-if="removeReport.backup_manifest_path" class="break-all font-mono text-xs text-muted-foreground selectable">
                {{ t('备份清单:') }} {{ removeReport.backup_manifest_path }}
              </div>
            </div>
          </div>

          <div class="flex shrink-0 flex-wrap items-center gap-2">
            <Button
              v-if="failedCount > 0"
              variant="destructive"
              :disabled="busy"
              @click="emit('retry-failed')"
            >
              <RefreshCw class="h-4 w-4 stroke-[1.6]" />
              {{ t('重试失败项 ({count})', { count: failedCount }) }}
            </Button>
            <Button
              v-else-if="removeReport.deferred_items.length > 0"
              variant="default"
              @click="emit('open-safemode')"
            >
              <ShieldAlert class="h-4 w-4 stroke-[1.6]" />
              {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
            </Button>
            <Button v-else :disabled="busy" @click="emit('verify')">
              <CheckCircle2 class="h-4 w-4 stroke-[1.6]" />
              {{ verifyReport ? t('重新复检') : t('立即复检') }}
            </Button>
            <Button variant="outline" @click="emit('new-task')">{{ t('开始新任务') }}</Button>
          </div>
        </div>

        <div
          v-if="removeReport.reboot_recommended || verifyReport"
          class="flex flex-wrap items-center gap-x-5 gap-y-2 border-t pt-3 text-xs"
        >
          <div v-if="removeReport.reboot_recommended" class="flex items-center gap-2 text-warning">
            <RefreshCw class="h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
            <span>{{ t('建议先重启电脑再进行复检，以确认驱动、服务或安装目录是否彻底清除。') }}</span>
          </div>
          <div
            v-if="verifyReport"
            class="flex items-center gap-2"
            :class="verifyReport.summary_clean ? 'text-success' : 'text-warning'"
          >
            <CheckCircle2 v-if="verifyReport.summary_clean" class="h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
            <AlertTriangle v-else class="h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
            <span>
              {{
                verifyReport.summary_clean
                  ? t('复检通过：未发现残留或复活项。')
                  : t('复检未完全通过：仍存在残留或新出现项。')
              }}
              <button type="button" class="ml-1 cursor-pointer underline underline-offset-2" @click="emit('open-verify')">
                {{ t('查看复检明细') }}
              </button>
            </span>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-2 border-t pt-3">
          <div class="flex flex-wrap items-center gap-2">
            <Button
              v-if="failedCount > 0 || removeReport.deferred_items.length > 0"
              variant="outline"
              size="sm"
              :disabled="busy"
              @click="emit('verify')"
            >
              <CheckCircle2 class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ verifyReport ? t('重新复检') : t('立即复检') }}
            </Button>
            <Button
              v-if="failedCount > 0 && removeReport.deferred_items.length > 0"
              variant="outline"
              size="sm"
              @click="emit('open-safemode')"
            >
              <ShieldAlert class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
            </Button>
            <Button variant="ghost" size="sm" @click="emit('open-immunize')">
              <ShieldCheck class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ targetModeActive ? t('防护此目标') : t('去防复活与监测') }}
            </Button>
            <Button variant="ghost" size="sm" @click="emit('open-watch')">
              <Activity class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('复活监测 / 溯源') }}
            </Button>
            <Button
              v-if="removeReport.backup_manifest_path"
              variant="ghost"
              size="sm"
              :disabled="busy"
              @click="emit('restore-backup')"
            >
              <RotateCcw class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('恢复备份') }}
            </Button>
            <Button variant="ghost" size="sm" @click="emit('open-backups')">
              <Archive class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('查看全部备份') }}
            </Button>
          </div>
          <Button variant="ghost" size="sm" @click="emit('update:showDetails', !showDetails)">
            {{ showDetails ? t('收起明细') : t('查看明细 ({count})', { count: removeReport.outcomes.length }) }}
          </Button>
        </div>

        <!-- Expandable outcomes list with readable names & kinds -->
        <div class="accordion" :data-open="showDetails">
          <div class="accordion-inner">
            <div class="max-h-64 space-y-3 overflow-y-auto border-t pt-3">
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
                    <span class="shrink-0 text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</span>
                  </div>
                  <div class="truncate font-mono text-xs text-muted-foreground selectable">{{ o.target }}</div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </Card>
  </Transition>
</template>
