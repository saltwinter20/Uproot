<script setup lang="ts">
import { Activity, ShieldCheck } from 'lucide-vue-next'
import ImmunizeView from '@/components/views/ImmunizeView.vue'
import WatchView from '@/components/views/WatchView.vue'
import { t } from '@/lib/i18n'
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
</script>

<template>
  <div class="space-y-4">
    <div class="inline-flex rounded-lg border bg-muted/60 p-1 text-xs">
      <button
        type="button"
        class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md px-4 font-medium transition-[background-color,color] duration-150"
        :class="subTab === 'policy' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
        @click="emit('update:subTab', 'policy')"
      >
        <ShieldCheck class="h-3.5 w-3.5 stroke-[1.6]" />
        <span>{{ t('策略防护') }}</span>
      </button>
      <button
        type="button"
        class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md px-4 font-medium transition-[background-color,color] duration-150"
        :class="subTab === 'watch' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
        @click="emit('update:subTab', 'watch')"
      >
        <Activity class="h-3.5 w-3.5 stroke-[1.6]" />
        <span>{{ t('变更溯源与实时监测') }}</span>
      </button>
    </div>

    <ImmunizeView
      v-if="subTab === 'policy'"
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
    <WatchView
      v-else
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
  </div>
</template>
