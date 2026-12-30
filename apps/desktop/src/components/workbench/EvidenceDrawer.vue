<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { Info, Lock, X } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Progress from '@/components/ui/Progress.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import { localizeEvidenceDetail, localizeSourceReason, t } from '@/lib/i18n'
import { MOTION_SPRING_GENTLE } from '@/lib/motion'
import { plainFindingTitle } from '@/lib/plainFindings'
import {
  ARTIFACT_KIND_LABELS,
  EVIDENCE_SOURCE_LABELS,
  PROTECTION_LABELS,
  SOURCE_KIND_LABELS,
  type Finding,
  type TargetAnalysis,
} from '@/types/uproot'

const props = defineProps<{
  open: boolean
  finding: Finding | null
  targetAnalysis: TargetAnalysis | null
  targetModeActive: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const drawerTab = ref<'finding' | 'target'>('finding')

watch(() => props.finding?.id, () => { drawerTab.value = 'finding' })

const tabItems = computed<SegmentedTabItem[]>(() => [
  { value: 'finding', label: t('证据明细') },
  { value: 'target', label: t('目标识别档案') },
])

function evidenceSourceLabel(source: string): string {
  return t(EVIDENCE_SOURCE_LABELS[source] ?? source)
}

function handleTabChange(val: string) {
  if (val === 'finding' || val === 'target') drawerTab.value = val
}
</script>

<template>
  <AnimatePresence>
    <Motion
      v-if="open"
      :initial="{ opacity: 0, x: 36 }"
      :animate="{ opacity: 1, x: 0 }"
      :exit="{ opacity: 0, x: 28 }"
      :transition="MOTION_SPRING_GENTLE"
      class="flex h-full min-h-0 flex-col overflow-hidden rounded-2xl border bg-card"
      role="complementary"
      :aria-label="t('技术详情与证据链')"
    >
      <div class="flex shrink-0 items-center justify-between gap-2 border-b px-4 py-2.5">
        <div class="text-sm font-semibold text-foreground">{{ t('技术详情与证据链') }}</div>
        <button
          type="button"
          :aria-label="t('关闭')"
          class="cursor-pointer rounded-lg p-1 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          @click="emit('update:open', false)"
        >
          <X class="h-4 w-4 stroke-[1.8]" />
        </button>
      </div>

      <div v-if="targetAnalysis && targetModeActive" class="shrink-0 border-b px-4 py-2">
        <SegmentedTabs
          :model-value="drawerTab"
          :items="tabItems"
          layout-id="audit-drawer-tab"
          size="sm"
          list-class="w-full grid grid-cols-2"
          @update:model-value="handleTabChange"
        />
      </div>

      <ScrollArea :key="drawerTab === 'finding' ? finding?.id : 'target'" class="min-h-0 flex-1" viewport-class="p-4 [overflow-wrap:anywhere]">
        <template v-if="drawerTab === 'finding' || !(targetAnalysis && targetModeActive)">
          <div v-if="finding" class="space-y-4">
            <div class="flex flex-wrap items-center gap-2">
              <div class="text-base font-semibold text-foreground">{{ plainFindingTitle(finding, t) }}</div>
              <Badge variant="secondary" class="rounded-full text-[11px]">
                {{ t(ARTIFACT_KIND_LABELS[finding.kind]) }}
              </Badge>
            </div>

            <!-- Confidence score card -->
            <div class="space-y-2 rounded-xl border bg-muted/35 p-3.5">
              <div class="flex items-center justify-between text-xs">
                <span class="text-muted-foreground">{{ t('可信度评分') }}</span>
                <span class="font-mono font-semibold text-foreground tabular-nums">
                  {{ finding.score }}<span class="font-normal text-muted-foreground"> / 100</span>
                </span>
              </div>
              <Progress
                :value="finding.score"
                :indicator-class="!finding.removable ? 'bg-success' : finding.likely_needs_safemode ? 'bg-destructive' : 'bg-brand'"
              />
            </div>

            <div class="space-y-3 text-xs">
              <div class="space-y-1">
                <div class="text-muted-foreground">{{ t('原始路径 / 对象') }}</div>
                <div class="break-all rounded-xl border bg-muted/40 px-3 py-2.5 font-mono text-foreground selectable">
                  {{ finding.target }}
                </div>
              </div>
              <div v-if="finding.signer" class="space-y-1">
                <div class="text-muted-foreground">{{ t('数字签名 / 发布者') }}</div>
                <div class="break-all font-mono text-secondary-foreground selectable">{{ finding.signer }}</div>
              </div>
              <div v-if="finding.uninstall_cmd" class="space-y-1">
                <div class="text-muted-foreground">{{ t('卸载命令') }}</div>
                <div class="break-all rounded-xl border bg-muted/40 px-3 py-2 font-mono text-foreground selectable">
                  {{ finding.uninstall_cmd }}
                </div>
              </div>
              <Alert v-if="!finding.removable && finding.protection_reason" variant="success" class="py-2.5 text-xs">
                <Lock class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.7]" />
                <span>{{ t(PROTECTION_LABELS[finding.protection_reason]) }}</span>
              </Alert>
            </div>

            <div class="space-y-2 pt-1">
              <div
                v-for="(ev, idx) in finding.evidence"
                :key="idx"
                class="space-y-1 rounded-xl border bg-muted/30 p-3.5 text-xs"
              >
                <div class="flex items-start justify-between gap-2">
                  <div class="min-w-0 space-y-0.5">
                    <div class="font-semibold text-foreground">{{ evidenceSourceLabel(ev.source) }}</div>
                    <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ ev.source }}</div>
                  </div>
                  <span class="shrink-0 rounded-md bg-brand-soft px-2 py-0.5 font-mono text-[11px] font-semibold text-brand tabular-nums">
                    +{{ ev.weight }}
                  </span>
                </div>
                <div class="text-secondary-foreground selectable">{{ localizeEvidenceDetail(ev.detail) }}</div>
              </div>
            </div>
          </div>
          <div v-else class="py-10 text-center text-xs text-muted-foreground">
            {{ t('点击左侧任意条目查看完整证据链。') }}
          </div>
        </template>

        <template v-else-if="targetAnalysis">
          <div class="space-y-4 text-xs">
            <div class="grid grid-cols-1 gap-3">
              <div class="space-y-1">
                <div class="text-muted-foreground">{{ t('发布者') }}</div>
                <div class="font-medium text-foreground">{{ targetAnalysis.profile.company_name || t('未知发布者') }}</div>
              </div>
              <div class="space-y-1">
                <div class="text-muted-foreground">{{ t('安装目录') }}</div>
                <div class="break-all rounded-lg border bg-muted/40 px-2.5 py-1.5 font-mono text-foreground selectable">
                  {{ targetAnalysis.profile.install_root || '—' }}
                </div>
              </div>
              <div class="space-y-1">
                <div class="text-muted-foreground">{{ t('卸载注册表') }}</div>
                <div class="break-all rounded-lg border bg-muted/40 px-2.5 py-1.5 font-mono text-foreground selectable">
                  {{ targetAnalysis.profile.installed_registry_keys.at(0) || t('未匹配') }}
                </div>
              </div>
            </div>

            <div v-if="targetAnalysis.profile.identity_evidence.length" class="space-y-1.5 border-t pt-3">
              <div class="font-semibold text-foreground">{{ t('识别依据') }}</div>
              <ul class="list-disc space-y-1 pl-4 text-secondary-foreground">
                <li v-for="(ev, idx) in targetAnalysis.profile.identity_evidence" :key="idx">{{ ev }}</li>
              </ul>
            </div>

            <div v-if="targetAnalysis.source_candidates.length" class="space-y-2 border-t pt-3">
              <div class="font-semibold text-foreground">{{ t('疑似本地源头') }} ({{ targetAnalysis.source_candidates.length }})</div>
              <div
                v-for="(s, idx) in targetAnalysis.source_candidates"
                :key="idx"
                class="space-y-1 rounded-xl border bg-muted/30 p-3"
              >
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
        </template>
      </ScrollArea>

      <div class="flex shrink-0 items-center gap-2 border-t bg-muted/25 px-4 py-2 text-[11px] text-muted-foreground">
        <Info class="h-3.5 w-3.5 shrink-0 stroke-[1.7]" />
        <span>{{ t('执行前将生成备份清单，可在「恢复备份」随时撤回') }}</span>
      </div>
    </Motion>
  </AnimatePresence>
</template>
