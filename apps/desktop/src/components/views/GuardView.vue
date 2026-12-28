<script setup lang="ts">
import { computed } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { Activity, ShieldCheck } from 'lucide-vue-next'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import ImmunizeView from '@/components/views/ImmunizeView.vue'
import WatchView from '@/components/views/WatchView.vue'
import { t } from '@/lib/i18n'
import { MOTION_PAGE } from '@/lib/motion'
import type {
  CertInfo,
  ForensicEvent,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  RulePackSummary,
  TargetAnalysis,
} from '@/types/uproot'
import type { GuardSubTab } from '@/types/view'

defineProps<{
  subTab: GuardSubTab
  rulePacks: RulePackSummary[]
  rulePackId: string
  mode: ImmunizationMode
  applocker: boolean
  wdac: boolean
  thumbprints: string
  certFilePath: string
  extractedCert: CertInfo | null
  preview: ImmunizationPreview | null
  previewStale: boolean
  stateInfo: ImmunizationStateInfo | null
  targetAnalysis: TargetAnalysis | null
  sinceMinutes: number
  watchDurationSecs: number
  events: ForensicEvent[]
  matchCurrentTarget: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:subTab': [tab: GuardSubTab]
  'update:rulePackId': [value: string]
  'update:mode': [value: ImmunizationMode]
  'update:applocker': [value: boolean]
  'update:wdac': [value: boolean]
  'update:thumbprints': [value: string]
  'update:certFilePath': [value: string]
  'browse-cert': []
  'extract-cert': []
  preview: []
  'preview-target': []
  apply: []
  rollback: []
  'update:sinceMinutes': [value: number]
  'update:watchDurationSecs': [value: number]
  'update:matchCurrentTarget': [value: boolean]
  search: []
  'live-watch': []
  'analyze-actor': [path: string]
}>()

const subTabItems = computed<SegmentedTabItem[]>(() => [
  { value: 'policy', label: t('拦住它别启动'), icon: ShieldCheck },
  { value: 'watch', label: t('查查是谁装的'), icon: Activity },
])

function handleSubTabChange(val: string) {
  if (val === 'policy' || val === 'watch') emit('update:subTab', val)
}
</script>

<template>
  <div class="mx-auto max-w-[960px] space-y-4">
    <SegmentedTabs
      :model-value="subTab"
      :items="subTabItems"
      layout-id="guard-subtabs"
      @update:model-value="handleSubTabChange"
    />

    <AnimatePresence mode="wait" :initial="false">
      <Motion
        v-if="subTab === 'policy'"
        key="guard-policy"
        :initial="{ opacity: 0, y: 6 }"
        :animate="{ opacity: 1, y: 0 }"
        :exit="{ opacity: 0, y: -4 }"
        :transition="MOTION_PAGE"
      >
        <ImmunizeView
          :rule-packs="rulePacks"
          :rule-pack-id="rulePackId"
          :mode="mode"
          :applocker="applocker"
          :wdac="wdac"
          :thumbprints="thumbprints"
          :cert-file-path="certFilePath"
          :extracted-cert="extractedCert"
          :preview="preview"
          :preview-stale="previewStale"
          :state-info="stateInfo"
          :target-analysis="targetAnalysis"
          :busy="busy"
          @update:rule-pack-id="emit('update:rulePackId', $event)"
          @update:mode="emit('update:mode', $event)"
          @update:applocker="emit('update:applocker', $event)"
          @update:wdac="emit('update:wdac', $event)"
          @update:thumbprints="emit('update:thumbprints', $event)"
          @update:cert-file-path="emit('update:certFilePath', $event)"
          @browse-cert="emit('browse-cert')"
          @extract-cert="emit('extract-cert')"
          @preview="emit('preview')"
          @preview-target="emit('preview-target')"
          @apply="emit('apply')"
          @rollback="emit('rollback')"
        />
      </Motion>
      <Motion
        v-else
        key="guard-watch"
        :initial="{ opacity: 0, y: 6 }"
        :animate="{ opacity: 1, y: 0 }"
        :exit="{ opacity: 0, y: -4 }"
        :transition="MOTION_PAGE"
      >
        <WatchView
          :since-minutes="sinceMinutes"
          :watch-duration-secs="watchDurationSecs"
          :events="events"
          :target-name="targetAnalysis ? targetAnalysis.profile.display_name : null"
          :match-current-target="matchCurrentTarget"
          :busy="busy"
          @update:since-minutes="emit('update:sinceMinutes', $event)"
          @update:watch-duration-secs="emit('update:watchDurationSecs', $event)"
          @update:match-current-target="emit('update:matchCurrentTarget', $event)"
          @search="emit('search')"
          @live-watch="emit('live-watch')"
          @analyze-actor="emit('analyze-actor', $event)"
        />
      </Motion>
    </AnimatePresence>
  </div>
</template>
