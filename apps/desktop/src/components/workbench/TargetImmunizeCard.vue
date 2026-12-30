<script setup lang="ts">
import { computed, ref } from 'vue'
import { Motion } from 'motion-v'
import { AlertTriangle, ChevronDown, RefreshCw, RotateCcw, ShieldCheck, X } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import Switch from '@/components/ui/Switch.vue'
import { t } from '@/lib/i18n'
import { MOTION_SPRING_GENTLE } from '@/lib/motion'
import type {
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  TargetAnalysis,
} from '@/types/uproot'

defineProps<{
  targetAnalysis: TargetAnalysis
  preview: ImmunizationPreview
  previewStale: boolean
  mode: ImmunizationMode
  blockCert: boolean
  stateInfo: ImmunizationStateInfo | null
  busy: boolean
}>()

const emit = defineEmits<{
  'update:mode': [value: ImmunizationMode]
  'update:blockCert': [value: boolean]
  regenerate: []
  apply: []
  rollback: []
  close: []
}>()

const showXml = ref(false)

const modeItems = computed<SegmentedTabItem[]>(() => [
  { value: 'audit', label: t('只记录不拦截（推荐先试）') },
  { value: 'enforce', label: t('直接阻止启动（请先试审计）'), danger: true },
])

function modeLabel(mode: ImmunizationMode): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}

function handleModeChange(val: string) {
  if (val === 'audit' || val === 'enforce') emit('update:mode', val)
}
</script>

<template>
  <Motion
    :initial="{ opacity: 0, y: 10 }"
    :animate="{ opacity: 1, y: 0 }"
    :transition="MOTION_SPRING_GENTLE"
  >
    <Card id="target-imm-preview" class="space-y-3 p-4 [overflow-wrap:anywhere]">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="space-y-0.5">
          <div class="text-sm font-semibold text-foreground">{{ t('策略防护预览 · {name}', { name: targetAnalysis.profile.display_name }) }}</div>
          <div class="text-xs text-muted-foreground">{{ t('防复活策略（阻止再次启动/安装）') }}</div>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <SegmentedTabs
            :model-value="mode"
            :items="modeItems"
            layout-id="target-imm-mode"
            size="sm"
            @update:model-value="handleModeChange"
          />
          <Button v-if="previewStale" size="sm" variant="outline" :disabled="busy" @click="emit('regenerate')">
            <RefreshCw class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('重新生成预览') }}
          </Button>
          <Button size="sm" :variant="mode === 'enforce' ? 'destructive' : 'default'" :disabled="busy || previewStale" @click="emit('apply')">
            {{ t('应用防复活策略') }}
          </Button>
          <Button v-if="stateInfo?.state.active" size="sm" variant="secondary" :disabled="busy" @click="emit('rollback')">
            <RotateCcw class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('回滚策略防护') }}
          </Button>
          <button
            type="button"
            :aria-label="t('关闭预览')"
            :title="t('关闭预览')"
            class="cursor-pointer rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
            @click="emit('close')"
          >
            <X class="h-4 w-4 stroke-[1.6]" />
          </button>
        </div>
      </div>

      <Alert v-if="previewStale" variant="warning" class="py-2 text-xs">
        <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
        <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
      </Alert>

      <div class="flex flex-wrap items-center justify-between gap-2 text-xs">
        <label
          v-if="targetAnalysis.profile.signer_thumbprint"
          class="flex cursor-pointer items-center gap-2.5 text-muted-foreground"
        >
          <Switch :model-value="blockCert" @update:model-value="(v) => emit('update:blockCert', v)" />
          <span>{{ t('同时把目标有效证书指纹加入不受信任发布者黑名单（影响同发布者软件）') }}</span>
        </label>
        <span v-else class="text-muted-foreground">{{ t('未签名') }}</span>

        <button
          type="button"
          class="inline-flex cursor-pointer items-center gap-1 font-medium text-secondary-foreground hover:text-foreground"
          :aria-expanded="showXml" @click="showXml = !showXml"
        >
          <span>{{ showXml ? t('隐藏 XML') : t('查看 XML') }}</span>
          <ChevronDown class="h-3.5 w-3.5 transition-transform duration-150" :class="showXml && 'rotate-180'" />
        </button>
      </div>

      <div v-if="preview.thumbprints.length" class="text-xs text-warning tabular-nums">
        {{ t('已包含在当前预览中的阻断指纹：{count} 个', { count: preview.thumbprints.length }) }}
      </div>

      <Collapsible reveal :open="showXml" @update:open="showXml = $event">
        <template #trigger>
          <div class="hidden" aria-hidden="true" />
        </template>
        <div class="space-y-2 pt-1">
          <ScrollArea v-if="preview.applocker_xml" viewport-class="max-h-36">
            <pre class="whitespace-pre-wrap break-all rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.applocker_xml }}</pre>
          </ScrollArea>
          <ScrollArea v-if="preview.wdac_xml" viewport-class="max-h-28">
            <pre class="whitespace-pre-wrap break-all rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.wdac_xml }}</pre>
          </ScrollArea>
        </div>
      </Collapsible>

      <Alert v-if="stateInfo" :variant="stateInfo.state.active ? 'success' : 'default'" class="py-2 text-xs">
        <ShieldCheck class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
        <div class="space-y-0.5">
          <div>
            {{
              t('策略防护已应用 · 模式 {mode} · AppLocker: {applocker} · WDAC: {wdac}', {
                mode: modeLabel(stateInfo.state.mode),
                applocker: t(stateInfo.state.applocker_applied ? '已启用' : '未启用'),
                wdac: t(stateInfo.state.wdac_applied ? '已启用' : '未启用'),
              })
            }}
          </div>
          <div v-if="stateInfo.state_path" class="break-all font-mono text-xs text-muted-foreground selectable">
            {{ t('策略状态文件:') }} {{ stateInfo.state_path }}
          </div>
        </div>
      </Alert>
    </Card>
  </Motion>
</template>
