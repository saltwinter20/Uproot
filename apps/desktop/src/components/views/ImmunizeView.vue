<script setup lang="ts">
import { computed, ref } from 'vue'
import { AlertTriangle, ChevronDown, FolderOpen, RotateCcw, ShieldCheck } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import Select, { type SelectOption } from '@/components/ui/Select.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type {
  CertInfo,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  RulePackSummary,
  TargetAnalysis,
} from '@/types/uproot'

const props = defineProps<{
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
  busy: boolean
}>()

const emit = defineEmits<{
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
}>()

const showAdvanced = ref(false)
const showXml = ref(false)

const packOptions = computed<SelectOption[]>(() =>
  props.rulePacks.map((pack) => ({
    value: pack.id,
    label: pack.name,
    meta: `${pack.id} · v${pack.version}`,
  })),
)

const modeItems = computed<SegmentedTabItem[]>(() => [
  { value: 'audit', label: t('先观察记录（推荐）') },
  { value: 'enforce', label: t('直接拦截启动'), danger: true },
])

function modeLabel(mode: ImmunizationMode): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}

function handleModeChange(val: string) {
  if (val === 'audit' || val === 'enforce') emit('update:mode', val)
}
</script>

<template>
  <Card class="space-y-5 rounded-2xl p-6">
    <div class="space-y-1">
      <h2 class="text-base font-semibold text-foreground">{{ t('防复活策略（阻止再次启动/安装）') }}</h2>
      <p class="max-w-3xl text-sm text-muted-foreground">
        {{ t('默认使用') }} <strong class="font-medium text-foreground">Audit</strong> {{ t('模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用') }}
        <code class="rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground">uproot-cli immunize extract-cert</code> {{ t('提取真实指纹。') }}
      </p>
    </div>

    <!-- Active policy banner (shows target-specific OR rule-pack policy cleanly) -->
    <Alert :variant="stateInfo?.state.active ? 'success' : 'default'">
      <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <div class="flex flex-1 flex-wrap items-center justify-between gap-3 text-xs">
        <div class="space-y-1 selectable">
          <div class="flex flex-wrap items-center gap-2 font-medium text-foreground">
            <span>{{ stateInfo?.state.active ? t('当前生效策略') : t('尚无已启用的防复活策略') }}</span>
            <Badge v-if="stateInfo?.state.active" :variant="stateInfo.state.mode === 'enforce' ? 'destructive' : 'info'">
              {{ modeLabel(stateInfo.state.mode) }}
            </Badge>
            <Badge v-if="stateInfo?.state.active" variant="outline">
              {{
                stateInfo.state.rule_pack_id.startsWith('target-')
                  ? t('目标策略：{target}', { target: stateInfo.state.rule_pack_id.slice(7) })
                  : t('规则包策略：{target}', { target: stateInfo.state.rule_pack_id })
              }}
            </Badge>
          </div>
          <div v-if="stateInfo?.state_path" class="break-all font-mono text-muted-foreground">
            {{ t('策略状态文件:') }} {{ stateInfo.state_path }}
          </div>
        </div>
        <Button
          v-if="stateInfo?.state.active && stateInfo.state_path"
          variant="secondary"
          size="sm"
          :disabled="busy"
          @click="emit('rollback')"
        >
          <RotateCcw class="h-3.5 w-3.5 stroke-[1.6]" />
          {{ t('回滚策略防护') }}
        </Button>
      </div>
    </Alert>

    <div v-if="targetAnalysis" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-brand-soft/60 px-4 py-3 text-xs">
      <div class="space-y-0.5">
        <div class="font-medium text-foreground">{{ t('目标策略：{target}', { target: targetAnalysis.profile.display_name }) }}</div>
        <div class="text-muted-foreground">{{ t('按当前目标生成') }}</div>
      </div>
      <Button size="sm" variant="outline" :disabled="busy" @click="emit('preview-target')">
        <ShieldCheck class="h-3.5 w-3.5 stroke-[1.6]" />
        {{ t('防护此目标') }}
      </Button>
    </div>

    <div v-if="rulePacks.length > 0" class="max-w-md space-y-2 text-sm">
      <label class="block text-xs font-medium text-secondary-foreground">{{ t('按规则包生成') }}</label>
      <Select
        :model-value="rulePackId"
        :options="packOptions"
        :placeholder="t('请选择规则包')"
        :disabled="busy"
        @update:model-value="emit('update:rulePackId', $event)"
      />
    </div>

    <div class="grid gap-5 sm:grid-cols-2">
      <div class="space-y-2">
        <label class="block text-xs font-medium text-secondary-foreground">{{ t('执行模式') }}</label>
        <SegmentedTabs
          :model-value="mode"
          :items="modeItems"
          layout-id="immunize-mode"
          @update:model-value="handleModeChange"
        />
      </div>

      <div class="space-y-2">
        <label class="block text-xs font-medium text-secondary-foreground">{{ t('策略模块') }}</label>
        <div class="flex flex-wrap items-center gap-5 pt-2 text-sm text-foreground">
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox :model-value="applocker" @update:model-value="(v) => emit('update:applocker', v)" />
            <span class="font-mono text-xs">AppLocker XML</span>
          </label>
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox :model-value="wdac" @update:model-value="(v) => emit('update:wdac', v)" />
            <span class="font-mono text-xs">WDAC Supplemental XML</span>
          </label>
        </div>
      </div>
    </div>

    <Alert v-if="mode === 'enforce'" variant="warning" class="py-2 text-xs">
      <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
      <span>{{ t('当前未处于「只记录」模式的防护可能拦截同发布者软件，操作前请仔细核对。') }}</span>
    </Alert>

    <!-- Collapsible advanced cert thumbprint & XML tools (reka-ui Collapsible + motion-v) -->
    <div class="overflow-hidden rounded-lg border bg-muted/25">
      <Collapsible :open="showAdvanced" @update:open="showAdvanced = $event">
        <template #trigger>
          <button
            type="button"
            class="flex w-full cursor-pointer items-center justify-between px-4 py-3 text-left text-xs font-medium text-secondary-foreground transition-colors hover:text-foreground"
          >
            <span>{{ t('高级技术选项（策略 XML 与证书黑名单）') }}</span>
            <ChevronDown class="h-4 w-4 transition-transform duration-150" :class="showAdvanced && 'rotate-180'" />
          </button>
        </template>
        <div class="space-y-4 border-t px-4 py-4">
          <div class="space-y-2">
            <label class="block text-xs font-medium text-secondary-foreground">{{ t('从真实已签名样本提取证书指纹') }}</label>
            <div class="flex flex-wrap gap-2 sm:flex-nowrap">
              <input
                :value="certFilePath"
                @input="emit('update:certFilePath', eventInputValue($event))"
                type="text"
                :placeholder="t('例如 C:\\Downloads\\360se_setup.exe')"
                class="h-9 flex-1 rounded-lg border border-input bg-card px-3 font-mono text-xs text-foreground placeholder:text-muted-foreground selectable focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
              />
              <Button variant="outline" :disabled="busy" @click="emit('browse-cert')">
                <FolderOpen class="h-4 w-4 stroke-[1.6]" />
                {{ t('浏览文件') }}
              </Button>
              <Button variant="secondary" :disabled="busy" @click="emit('extract-cert')">{{ t('提取指纹') }}</Button>
            </div>
            <div v-if="extractedCert" class="pt-1 font-mono text-xs text-muted-foreground selectable">
              Subject: {{ extractedCert.subject }} | Thumbprint: {{ extractedCert.thumbprint }}
            </div>
          </div>
          <div class="space-y-2">
            <label class="block text-xs font-medium text-secondary-foreground">{{ t('已核验的证书指纹（SHA-1 / SHA-256，可选，逗号或换行分隔）') }}</label>
            <textarea
              :value="thumbprints"
              @input="emit('update:thumbprints', eventInputValue($event))"
              rows="2"
              :placeholder="t('留空则不生成证书黑名单；仅填入你从真实签名文件提取并核验过的指纹')"
              class="w-full rounded-lg border border-input bg-background px-3 py-2 font-mono text-xs text-foreground placeholder:text-muted-foreground selectable focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
            />
          </div>
        </div>
      </Collapsible>
    </div>

    <Alert v-if="preview && previewStale" variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
    </Alert>

    <div class="flex flex-wrap items-center justify-between gap-2 border-t pt-4">
      <div class="flex flex-wrap items-center gap-2">
        <Button variant="outline" :disabled="busy" @click="emit('preview')">{{ t('生成策略 XML 预览') }}</Button>
        <Button
          :variant="mode === 'enforce' ? 'destructive' : 'default'"
          :disabled="busy || (!!preview && previewStale)"
          @click="emit('apply')"
        >
          {{ t('应用策略防护 (UAC)') }}
        </Button>
      </div>
      <Button v-if="preview" variant="ghost" size="sm" @click="showXml = !showXml">
        <span>{{ showXml ? t('隐藏 XML') : t('查看 XML') }}</span>
        <ChevronDown class="h-3.5 w-3.5 transition-transform duration-150" :class="showXml && 'rotate-180'" />
      </Button>
    </div>

    <Collapsible v-if="preview" :open="showXml" @update:open="showXml = $event">
      <template #trigger>
        <div class="hidden" aria-hidden="true" />
      </template>
      <div class="space-y-3 pt-1">
        <div v-if="preview.applocker_xml" class="space-y-2">
          <div class="text-xs font-medium text-muted-foreground">{{ t('AppLocker Policy XML') }}</div>
          <ScrollArea horizontal viewport-class="max-h-56">
            <pre class="rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.applocker_xml }}</pre>
          </ScrollArea>
        </div>
        <div v-if="preview.wdac_xml" class="space-y-2">
          <div class="text-xs font-medium text-muted-foreground">{{ t('WDAC Supplemental Policy XML') }}</div>
          <ScrollArea horizontal viewport-class="max-h-56">
            <pre class="rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.wdac_xml }}</pre>
          </ScrollArea>
        </div>
      </div>
    </Collapsible>
  </Card>
</template>
