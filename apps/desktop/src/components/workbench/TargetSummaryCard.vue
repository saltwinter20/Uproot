<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle, ChevronDown, RefreshCw, ShieldCheck } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { localizeSourceReason, localizeTargetNote, t } from '@/lib/i18n'
import { SOURCE_KIND_LABELS, type ScanReport, type TargetAnalysis } from '@/types/uproot'

const props = defineProps<{
  scanReport: ScanReport
  targetAnalysis: TargetAnalysis | null
  targetModeActive: boolean
  showDetails: boolean
  hasTargetImmPreview: boolean
  dragActive: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:showDetails': [value: boolean]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'change-target': []
  'reanalyze-target': []
  'rule-scan': []
  'preview-target-immunize': []
}>()

const detailCount = computed(() => {
  if (!props.targetAnalysis) return 0
  return (
    props.targetAnalysis.source_candidates.length +
    props.targetAnalysis.alternatives.length +
    props.targetAnalysis.profile.identity_evidence.length
  )
})

const topSources = computed(() =>
  (props.targetAnalysis?.source_candidates ?? []).slice(0, 3),
)

const composition = computed(() => {
  const list = props.scanReport.findings
  const total = list.length || 1
  const protectedCount = list.filter((f) => !f.removable).length
  const safemodeCount = list.filter((f) => f.removable && f.likely_needs_safemode).length
  const removableCount = list.length - protectedCount - safemodeCount
  return {
    total: list.length,
    removableCount,
    safemodeCount,
    protectedCount,
    removablePct: (removableCount / total) * 100,
    safemodePct: (safemodeCount / total) * 100,
    protectedPct: (protectedCount / total) * 100,
  }
})
</script>

<template>
  <Card
    class="space-y-4 p-5"
    :class="dragActive && 'ring-2 ring-brand/40'"
    @dragover.prevent="emit('update:dragActive', true)"
    @dragleave.prevent="emit('update:dragActive', false)"
    @drop.prevent="emit('browser-drop', $event)"
  >
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div v-if="targetAnalysis && targetModeActive" class="min-w-0 flex-1 space-y-1.5">
        <div class="flex flex-wrap items-center gap-2">
          <h2 class="text-lg font-semibold text-foreground">{{ targetAnalysis.profile.display_name }}</h2>
          <Badge :variant="targetAnalysis.profile.signer_subject ? 'success' : 'warning'">
            {{ targetAnalysis.profile.signer_subject ? t('有效签名') : t('未签名') }}
          </Badge>
          <Badge v-if="targetAnalysis.quick_shortcut_only" variant="warning">{{ t('仅快捷方式 / 推广入口') }}</Badge>
        </div>
        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
          <span class="max-w-[520px] truncate font-mono selectable" :title="targetAnalysis.profile.install_root || ''">
            {{ targetAnalysis.profile.install_root || t('未定位到安装目录（仅快捷方式 / 推广入口）') }}
          </span>
          <span class="text-border" aria-hidden="true">|</span>
          <span class="inline-flex items-center gap-1.5 tabular-nums">
            <span>{{ t('置信度') }}</span>
            <span class="font-mono font-medium text-foreground">{{ targetAnalysis.profile.identity_confidence }}</span>
            <span class="h-1.5 w-12 overflow-hidden rounded-full bg-muted" aria-hidden="true">
              <span
                class="block h-full rounded-full bg-brand"
                :style="{ width: `${Math.min(100, Math.max(0, targetAnalysis.profile.identity_confidence))}%` }"
              />
            </span>
          </span>
          <span class="text-border" aria-hidden="true">|</span>
          <span class="tabular-nums">{{ t('发现 {count} 项', { count: targetAnalysis.report.findings.length }) }}</span>
        </div>
      </div>

      <div v-else class="min-w-0 flex-1 space-y-1.5">
        <div class="flex flex-wrap items-center gap-2">
          <h2 class="text-lg font-semibold text-foreground">{{ t('规则包扫描') }}</h2>
          <span class="rounded-md border bg-muted/60 px-2 py-0.5 font-mono text-xs text-secondary-foreground">
            {{ scanReport.rule_packs.join(', ') }}
          </span>
        </div>
        <div class="text-xs text-muted-foreground tabular-nums">
          {{ t('发现 {count} 项', { count: scanReport.findings.length }) }}
        </div>
      </div>

      <div class="flex shrink-0 flex-wrap items-center gap-2">
        <Button
          v-if="targetAnalysis && targetModeActive && !hasTargetImmPreview"
          variant="outline"
          size="sm"
          :disabled="busy"
          @click="emit('preview-target-immunize')"
        >
          <ShieldCheck class="h-3.5 w-3.5 stroke-[1.6]" />
          {{ t('防护此目标') }}
        </Button>
        <Button
          v-if="targetAnalysis && targetModeActive"
          variant="outline"
          size="sm"
          :disabled="busy"
          @click="emit('reanalyze-target')"
        >
          <RefreshCw :class="['h-3.5 w-3.5 stroke-[1.6]', busy && 'animate-spin']" />
          {{ t('重新分析') }}
        </Button>
        <Button
          v-if="targetAnalysis && targetModeActive"
          variant="ghost"
          size="sm"
          :disabled="busy"
          @click="emit('change-target')"
        >
          {{ t('换个目标') }}
        </Button>
        <Button
          v-else
          variant="outline"
          size="sm"
          :disabled="busy"
          @click="emit('rule-scan')"
        >
          <RefreshCw :class="['h-3.5 w-3.5 stroke-[1.6]', busy && 'animate-spin']" />
          {{ t('重新扫描') }}
        </Button>
      </div>
    </div>

    <!-- Finding composition hairline bar -->
    <div v-if="composition.total > 0" class="space-y-2 border-t pt-3">
      <div class="flex h-1.5 w-full overflow-hidden rounded-full bg-muted">
        <div
          v-if="composition.removablePct > 0"
          class="h-full bg-brand transition-[width] duration-300"
          :style="{ width: `${composition.removablePct}%` }"
        />
        <div
          v-if="composition.safemodePct > 0"
          class="h-full bg-destructive transition-[width] duration-300"
          :style="{ width: `${composition.safemodePct}%` }"
        />
        <div
          v-if="composition.protectedPct > 0"
          class="h-full bg-success transition-[width] duration-300"
          :style="{ width: `${composition.protectedPct}%` }"
        />
      </div>
      <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-muted-foreground">
        <div class="flex flex-wrap items-center gap-4 tabular-nums">
          <span class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-brand" />
            {{ t(composition.safemodeCount > 0 ? '常规可删' : '可删') }} <span class="font-mono font-medium text-foreground">{{ composition.removableCount }}</span>
          </span>
          <span v-if="composition.safemodeCount > 0" class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-destructive" />
            {{ t('安全模式') }} <span class="font-mono font-medium text-foreground">{{ composition.safemodeCount }}</span>
          </span>
          <span v-if="composition.protectedCount > 0" class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-success" />
            {{ t('受保护') }} <span class="font-mono font-medium text-foreground">{{ composition.protectedCount }}</span>
          </span>
        </div>
        <button
          v-if="targetAnalysis && targetModeActive"
          type="button"
          class="inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-secondary-foreground hover:text-foreground"
          @click="emit('update:showDetails', !showDetails)"
        >
          <span class="tabular-nums">{{ showDetails ? t('收起识别详情') : t('展开识别详情与技术信息') }} ({{ detailCount }})</span>
          <ChevronDown
            class="h-3.5 w-3.5 stroke-[1.6] transition-transform duration-150"
            :class="showDetails && 'rotate-180'"
          />
        </button>
      </div>
    </div>

    <!-- Visible suspected local sources highlight strip -->
    <div
      v-if="targetAnalysis && targetModeActive && targetAnalysis.source_candidates.length && !showDetails"
      class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-warning/25 bg-warning/6 px-3.5 py-2.5 text-xs"
    >
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2">
        <span class="inline-flex items-center gap-1.5 font-medium text-warning">
          <AlertTriangle class="h-3.5 w-3.5 shrink-0 stroke-[1.75]" />
          {{ t('发现 {count} 个疑似本地源头', { count: targetAnalysis.source_candidates.length }) }}
        </span>
        <span class="hidden text-muted-foreground sm:inline">{{ t('这些文件或任务可能在清理后把软件重新拉起来') }}</span>
        <Badge v-for="(s, idx) in topSources" :key="idx" variant="warning">
          {{ t(SOURCE_KIND_LABELS[s.kind] ?? s.kind) }}
        </Badge>
      </div>
      <Button variant="ghost" size="sm" class="h-7 shrink-0 text-xs" @click="emit('update:showDetails', true)">
        {{ t('查看全部源头') }}
      </Button>
    </div>

    <!-- Visible target warnings -->
    <div v-if="targetAnalysis && targetModeActive && targetAnalysis.notes.length" class="space-y-2">
      <Alert v-for="(note, idx) in targetAnalysis.notes" :key="idx" variant="warning" class="py-2.5 text-xs">
        <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
        <span>{{ localizeTargetNote(note) }}</span>
      </Alert>
    </div>

    <!-- Expandable technical profile & full source list -->
    <div v-if="targetAnalysis && targetModeActive && showDetails" class="grid grid-cols-1 gap-4 border-t pt-4 lg:grid-cols-12">
      <div class="space-y-3 lg:col-span-6">
        <div class="grid grid-cols-2 gap-3 text-xs">
          <div class="space-y-1">
            <div class="text-muted-foreground">{{ t('发布者') }}</div>
            <div class="truncate font-medium text-foreground">{{ targetAnalysis.profile.company_name || t('未知发布者') }}</div>
          </div>
          <div class="min-w-0 space-y-1">
            <div class="text-muted-foreground">{{ t('可执行文件') }}</div>
            <div class="truncate font-mono text-foreground" :title="targetAnalysis.profile.exe_paths.join(' · ')">
              {{ targetAnalysis.profile.exe_names.join(' · ') || '—' }}
            </div>
          </div>
          <div class="min-w-0 space-y-1">
            <div class="text-muted-foreground">{{ t('安装目录') }}</div>
            <div class="truncate font-mono text-foreground selectable" :title="targetAnalysis.profile.install_root || ''">
              {{ targetAnalysis.profile.install_root || '—' }}
            </div>
          </div>
          <div class="min-w-0 space-y-1">
            <div class="text-muted-foreground">{{ t('卸载注册表') }}</div>
            <div class="truncate font-mono text-foreground selectable" :title="targetAnalysis.profile.installed_registry_keys.join(' · ')">
              {{ targetAnalysis.profile.installed_registry_keys.at(0) || t('未匹配') }}
            </div>
          </div>
        </div>
        <div v-if="targetAnalysis.profile.identity_evidence.length" class="space-y-1.5 text-xs">
          <div class="font-medium text-muted-foreground">{{ t('识别依据') }}</div>
          <ul class="list-disc space-y-0.5 pl-4 text-secondary-foreground">
            <li v-for="(ev, idx) in targetAnalysis.profile.identity_evidence" :key="idx">{{ ev }}</li>
          </ul>
        </div>
        <div v-if="targetAnalysis.alternatives.length" class="border-t pt-3">
          <div class="text-xs font-semibold text-foreground">{{ t('其他候选（不会自动清理）') }}</div>
          <div v-for="(alt, idx) in targetAnalysis.alternatives" :key="idx" class="mt-2 space-y-1 rounded-lg border bg-muted/35 p-3 text-xs">
            <div class="font-medium text-foreground">{{ alt.label }}</div>
            <div class="break-all text-muted-foreground">{{ alt.detail }}</div>
          </div>
        </div>
      </div>

      <div class="space-y-2 lg:col-span-6">
        <div class="flex items-center justify-between">
          <div class="text-xs font-semibold text-foreground">{{ t('疑似本地源头') }}</div>
          <span class="font-mono text-xs text-muted-foreground tabular-nums">{{ t('{count} 项', { count: targetAnalysis.source_candidates.length }) }}</span>
        </div>
        <div v-if="!targetAnalysis.source_candidates.length" class="text-xs text-muted-foreground">
          {{ t('未发现明显的本地源头或重建机制候选。') }}
        </div>
        <div class="max-h-60 space-y-2 overflow-y-auto pr-1">
          <div v-for="(s, idx) in targetAnalysis.source_candidates" :key="idx" class="space-y-1 rounded-lg border bg-muted/35 p-3 text-xs">
            <div class="flex items-center justify-between gap-2">
              <span class="font-medium text-foreground">{{ t(SOURCE_KIND_LABELS[s.kind] ?? s.kind) }}</span>
              <Badge :variant="s.in_standard_plan ? 'warning' : 'outline'">
                {{ s.in_standard_plan ? t('纳入标准方案') : t('仅提示') }}
              </Badge>
            </div>
            <div class="break-all font-mono text-secondary-foreground selectable">{{ s.target }}</div>
            <div class="text-muted-foreground">{{ localizeSourceReason(s.kind, s.target, s.reason) }}</div>
          </div>
        </div>
      </div>
    </div>
  </Card>
</template>
