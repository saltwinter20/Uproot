<script setup lang="ts">
import { AlertTriangle, FolderOpen, RotateCcw, ShieldCheck } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { t } from '@/lib/i18n'
import type {
  CertInfo,
  ImmunizationPreview,
  ImmunizationStateInfo,
  RulePackSummary,
} from '@/types/uproot'

defineProps<{
  rulePacks: RulePackSummary[]
  rulePackId: string
  mode: 'audit' | 'enforce'
  applocker: boolean
  wdac: boolean
  thumbprints: string
  certFilePath: string
  extractedCert: CertInfo | null
  preview: ImmunizationPreview | null
  previewStale: boolean
  stateInfo: ImmunizationStateInfo | null
  busy: boolean
}>()

const emit = defineEmits<{
  'update:rulePackId': [value: string]
  'update:mode': [value: 'audit' | 'enforce']
  'update:applocker': [value: boolean]
  'update:wdac': [value: boolean]
  'update:thumbprints': [value: string]
  'update:certFilePath': [value: string]
  'browse-cert': []
  'extract-cert': []
  preview: []
  apply: []
  rollback: []
}>()

function modeLabel(mode: 'audit' | 'enforce'): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}
</script>

<template>
  <Card class="space-y-4 p-6">
    <div>
      <h2 class="text-base font-semibold">{{ t('可逆策略防护（AppLocker / WDAC）') }}</h2>
      <p class="mt-1 text-sm text-muted-foreground">
        {{ t('默认使用') }} <strong>Audit</strong> {{ t('模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用') }}
        <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli immunize extract-cert</code> {{ t('提取真实指纹。') }}
      </p>
    </div>
    <div v-if="rulePacks.length > 0" class="space-y-1.5 text-sm">
      <label class="block font-medium">{{ t('请选择规则包') }}</label>
      <select
        :value="rulePackId"
        @change="emit('update:rulePackId', ($event.target as HTMLSelectElement).value)"
        class="h-9 w-full max-w-md rounded-md border bg-background px-3 text-sm"
      >
        <option v-for="pack in rulePacks" :key="pack.id" :value="pack.id">
          {{ pack.name }} ({{ pack.id }} · v{{ pack.version }})
        </option>
      </select>
    </div>
    <div class="grid grid-cols-2 gap-4 text-sm">
      <div class="space-y-2">
        <label class="block font-medium">{{ t('执行模式') }}</label>
        <div class="flex gap-2">
          <Button :variant="mode === 'audit' ? 'default' : 'outline'" size="sm" @click="emit('update:mode', 'audit')">
            {{ t('Audit 审计模式 (推荐先测)') }}
          </Button>
          <Button :variant="mode === 'enforce' ? 'destructive' : 'outline'" size="sm" @click="emit('update:mode', 'enforce')">
            {{ t('Enforce 强制拦截') }}
          </Button>
        </div>
      </div>
      <div class="space-y-2">
        <label class="block font-medium">{{ t('策略模块') }}</label>
        <div class="flex items-center gap-4 pt-1">
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox :model-value="applocker" @update:model-value="(v) => emit('update:applocker', v)" />
            AppLocker XML
          </label>
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox :model-value="wdac" @update:model-value="(v) => emit('update:wdac', v)" />
            WDAC Supplemental XML
          </label>
        </div>
      </div>
    </div>
    <div class="space-y-1.5 rounded-lg border bg-muted/30 p-3">
      <label class="block text-xs font-medium">{{ t('从真实已签名样本提取证书指纹') }}</label>
      <div class="flex gap-2">
        <input
          :value="certFilePath"
          @input="emit('update:certFilePath', ($event.target as HTMLInputElement).value)"
          type="text"
          :placeholder="t('例如 C:\\Downloads\\360se_setup.exe')"
          class="h-9 flex-1 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
        />
        <Button size="sm" variant="outline" :disabled="busy" @click="emit('browse-cert')">
          <FolderOpen class="h-3.5 w-3.5" />
          {{ t('浏览文件') }}
        </Button>
        <Button size="sm" variant="outline" :disabled="busy" @click="emit('extract-cert')">{{ t('提取指纹') }}</Button>
      </div>
      <div v-if="extractedCert" class="pt-1 font-mono text-[11px] text-muted-foreground selectable">
        Subject: {{ extractedCert.subject }} | Thumbprint: {{ extractedCert.thumbprint }}
      </div>
    </div>
    <div class="space-y-1.5">
      <label class="block text-sm font-medium">{{ t('已核验的证书指纹（SHA-1 / SHA-256，可选，逗号或换行分隔）') }}</label>
      <textarea
        :value="thumbprints"
        @input="emit('update:thumbprints', ($event.target as HTMLTextAreaElement).value)"
        rows="2"
        :placeholder="t('留空则不生成证书黑名单；仅填入你从真实签名文件提取并核验过的指纹')"
        class="w-full rounded-md border bg-background px-3 py-2 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
      />
    </div>
    <Alert v-if="preview && previewStale" variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
      <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
    </Alert>
    <div class="flex flex-wrap gap-2">
      <Button variant="outline" :disabled="busy" @click="emit('preview')">{{ t('生成策略 XML 预览') }}</Button>
      <Button
        :variant="mode === 'enforce' ? 'destructive' : 'default'"
        :disabled="busy || (!!preview && previewStale)"
        @click="emit('apply')"
      >
        {{ t('应用策略防护 (UAC)') }}
      </Button>
      <Button
        variant="secondary"
        :disabled="busy || !stateInfo?.state_path || !stateInfo?.state.active"
        @click="emit('rollback')"
      >
        <RotateCcw class="h-3.5 w-3.5" />
        {{ t('一键回滚策略防护 (UAC)') }}
      </Button>
    </div>
    <Alert v-if="stateInfo" :variant="stateInfo.state.active ? 'success' : 'default'">
      <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
      <div class="space-y-0.5 text-xs selectable">
        <div>
          {{ t('状态:') }} {{ stateInfo.state.active ? t('已启用') : t('已回滚停用') }} ·
          {{ t('模式:') }} {{ modeLabel(stateInfo.state.mode) }} ·
          AppLocker: {{ t(stateInfo.state.applocker_applied ? '已启用' : '未启用') }} ·
          WDAC: {{ t(stateInfo.state.wdac_applied ? '已启用' : '未启用') }}
        </div>
        <div v-if="stateInfo.state_path" class="break-all font-mono text-[11px] text-muted-foreground">
          {{ t('策略状态文件:') }} {{ stateInfo.state_path }}
        </div>
      </div>
    </Alert>
    <div v-if="preview" class="space-y-3">
      <div v-if="preview.applocker_xml" class="space-y-1">
        <div class="text-xs font-medium text-muted-foreground">{{ t('AppLocker Policy XML') }}</div>
        <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ preview.applocker_xml }}</pre>
      </div>
      <div v-if="preview.wdac_xml" class="space-y-1">
        <div class="text-xs font-medium text-muted-foreground">{{ t('WDAC Supplemental Policy XML') }}</div>
        <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ preview.wdac_xml }}</pre>
      </div>
    </div>
  </Card>
</template>
