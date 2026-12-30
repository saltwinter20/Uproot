<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowRight, Package, ClipboardCheck, Ban, AlertTriangle, ChevronDown, FolderOpen, RotateCcw, ShieldCheck } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Mole from '@/components/ui/Mole.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import Select, { type SelectOption } from '@/components/ui/Select.vue'
import { hasValidImmunizeSelection, parseThumbprints } from '@/lib/workbench'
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

const validSelection = computed(() =>
  hasValidImmunizeSelection(props.applocker, props.wdac, parseThumbprints(props.thumbprints)),
)
const modeItems = computed<SegmentedTabItem[]>(() => [
  { value: 'audit', disabled: props.busy, label: t('仅记录（推荐）') },
  { value: 'enforce', disabled: props.busy, label: t('直接拦截'), danger: true },
])

function modeLabel(mode: ImmunizationMode): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}

function handleModeChange(val: string) {
  if (val === 'audit' || val === 'enforce') emit('update:mode', val)
}
</script>

<template>
  <div class="space-y-4 [overflow-wrap:anywhere]">
    <Alert v-if="stateInfo?.state.active" variant="success">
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

    <div class="checkpoint" :class="{ blocked: mode === 'enforce' }">
      <div class="briefcase">
        <Package class="size-7" />
        <Select :model-value="rulePackId" :options="packOptions" :placeholder="t('请选择规则包')" :disabled="busy" @update:model-value="emit('update:rulePackId', $event)" />
      </div>
      <div class="route"><ArrowRight /></div>
      <div class="gate"><Mole pose="guard" class="w-[54%]" /><i /></div>
      <div class="route"><ArrowRight /></div>
      <div class="note">
        <Ban v-if="mode === 'enforce'" class="size-8 text-destructive" />
        <ClipboardCheck v-else class="size-8 text-brand" />
        {{ mode === 'enforce' ? t('阻止启动') : t('允许启动并记录') }}
      </div>
    </div>
    <div class="mx-auto w-fit text-center">
      <SegmentedTabs :model-value="mode" :items="modeItems" layout-id="immunize-mode" @update:model-value="handleModeChange" />
      <p class="mt-3 text-sm text-muted-foreground">{{ mode === 'audit' ? t('只记录匹配行为，不会拦截程序。') : t('启用后，匹配规则的程序将无法启动。') }}</p>
    </div>

    <Alert v-if="mode === 'enforce'" variant="warning" class="py-2 text-xs">
      <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
      <span>{{ t('当前未处于「只记录」模式的防护可能拦截同发布者软件，操作前请仔细核对。') }}</span>
    </Alert>

    <!-- Collapsible advanced cert thumbprint & XML tools (reka-ui Collapsible + motion-v) -->
    <div class="overflow-hidden rounded-lg border bg-muted/25">
      <Collapsible reveal :open="showAdvanced" @update:open="showAdvanced = $event">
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
            <label class="block text-xs font-medium text-secondary-foreground">{{ t('策略模块') }}</label>
            <div class="flex flex-wrap items-center gap-5 pt-2 text-sm text-foreground">
              <label class="flex cursor-pointer items-center gap-2">
                <Checkbox :disabled="busy" :model-value="applocker" @update:model-value="(v) => emit('update:applocker', v)" />
                <span class="font-mono text-xs">AppLocker XML</span>
              </label>
              <label class="flex cursor-pointer items-center gap-2">
                <Checkbox :disabled="busy" :model-value="wdac" @update:model-value="(v) => emit('update:wdac', v)" />
                <span class="font-mono text-xs">WDAC Supplemental XML</span>
              </label>
            </div>
          </div>

          <div class="space-y-2">
            <label class="block text-xs font-medium text-secondary-foreground">{{ t('从真实已签名样本提取证书指纹') }}</label>
            <div class="flex flex-wrap gap-2 sm:flex-nowrap">
              <input
                :value="certFilePath"
                @input="emit('update:certFilePath', eventInputValue($event))"
                type="text"
                :placeholder="t('例如 C:\\Downloads\\360se_setup.exe')"
                class="h-9 min-w-0 flex-1 rounded-lg border border-input bg-card px-3 font-mono text-xs text-foreground placeholder:text-muted-foreground selectable focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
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
              :disabled="busy"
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

    <div class="action-strip">
      <p v-if="!preview || previewStale">{{ !validSelection ? t('请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。') : t('当前为草稿，预览后再决定是否启用。') }}</p>
      <div class="flex flex-wrap items-center gap-2">
        <Button :variant="preview && !previewStale ? 'outline' : 'default'" :disabled="busy || !rulePackId || !validSelection" @click="emit('preview')">{{ t('预览防护策略') }}<ArrowRight class="size-4" /></Button>
        <Button
          v-if="preview && !previewStale"
          :variant="mode === 'enforce' ? 'destructive' : 'default'"
          :disabled="busy || (!!preview && previewStale)"
          @click="emit('apply')"
        >
          {{ t('应用策略防护 (UAC)') }}
        </Button>
      </div>
      <Button v-if="preview" variant="ghost" size="sm" :aria-expanded="showXml" @click="showXml = !showXml">
        <span>{{ showXml ? t('隐藏 XML') : t('查看 XML') }}</span>
        <ChevronDown class="h-3.5 w-3.5 transition-transform duration-150" :class="showXml && 'rotate-180'" />
      </Button>
    </div>

    <Collapsible v-if="preview" reveal :open="showXml" @update:open="showXml = $event">
      <template #trigger>
        <div class="hidden" aria-hidden="true" />
      </template>
      <div class="space-y-3 pt-1">
        <div v-if="preview.applocker_xml" class="space-y-2">
          <div class="text-xs font-medium text-muted-foreground">{{ t('AppLocker Policy XML') }}</div>
          <ScrollArea viewport-class="max-h-56">
            <pre class="whitespace-pre-wrap break-all rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.applocker_xml }}</pre>
          </ScrollArea>
        </div>
        <div v-if="preview.wdac_xml" class="space-y-2">
          <div class="text-xs font-medium text-muted-foreground">{{ t('WDAC Supplemental Policy XML') }}</div>
          <ScrollArea viewport-class="max-h-56">
            <pre class="whitespace-pre-wrap break-all rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.wdac_xml }}</pre>
          </ScrollArea>
        </div>
      </div>
    </Collapsible>
  </div>
</template>
<style scoped>
.checkpoint { display:flex; align-items:center; justify-content:center; padding:clamp(36px,7vh,84px) 4% clamp(24px,5vh,56px); font-size:14px; font-weight:600; background:radial-gradient(color-mix(in srgb,var(--paper-rule) 42%,transparent) .8px, transparent 1px) 50%/16px 16px; }
.briefcase,.note { width:27%; min-width:0; display:grid; justify-items:center; grid-template-columns:minmax(0,1fr); gap:10px; position:relative; padding:14px; border:2px solid; border-radius:12px; background:var(--brand-soft); box-shadow:0 3px var(--foreground) }
.note { width:20%; background:var(--card); transform:rotate(3deg); padding:22px 8px }
.briefcase:before,.note:before { content:''; position:absolute; bottom:100%; width:36%; height:16px; border:2px solid; border-radius:6px 6px 0 0 }
.note:before { bottom:calc(100% - 6px); border-radius:4px; background:#ffda77 }
.route { flex:1; border-top:2px dashed var(--brand); position:relative; margin:0 14px; color:var(--brand) }
.route svg { position:absolute; top:-13px; right:-4px }
.gate { position:relative; width:25%; max-width:255px; border-bottom:2px solid }
.gate i { position:absolute; left:42%; bottom:0; height:53%; width:11%; border:2px solid; background:#ffd56f; border-radius:6px 6px 0 0 }
.gate i:before { content:''; position:absolute; left:10%; top:6px; width:540%; height:16px; background:repeating-linear-gradient(-55deg,#6944d9 0 12px,#fff 12px 22px); border:2px solid; border-radius:5px; transform-origin:8px 50%; transform:rotate(-50deg); transition:transform .42s cubic-bezier(.3,.8,.3,1.12) }
.blocked i:before { transform:rotate(0) }
</style>
