<script setup lang="ts">
import { AlertTriangle, FolderOpen, RotateCcw, ShieldCheck } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type {
  CertInfo,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  RulePackSummary,
} from '@/types/uproot'

defineProps<{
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
  apply: []
  rollback: []
}>()

function modeLabel(mode: ImmunizationMode): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}
</script>

<template>
  <Card class="space-y-5 p-6">
    <div class="space-y-1">
      <h2 class="text-base font-semibold text-foreground">{{ t('可逆策略防护（AppLocker / WDAC）') }}</h2>
      <p class="max-w-3xl text-sm text-muted-foreground">
        {{ t('默认使用') }} <strong class="font-medium text-foreground">Audit</strong> {{ t('模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用') }}
        <code class="rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground">uproot-cli immunize extract-cert</code> {{ t('提取真实指纹。') }}
      </p>
    </div>

    <div v-if="rulePacks.length > 0" class="space-y-2 text-sm">
      <label class="block text-xs font-medium text-secondary-foreground">{{ t('请选择规则包') }}</label>
      <select
        :value="rulePackId"
        @change="emit('update:rulePackId', eventInputValue($event))"
        class="h-9 w-full max-w-md rounded-lg border border-input bg-background px-3 text-sm text-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
      >
        <option v-for="pack in rulePacks" :key="pack.id" :value="pack.id">
          {{ pack.name }} ({{ pack.id }} · v{{ pack.version }})
        </option>
      </select>
    </div>

    <div class="grid gap-5 sm:grid-cols-2">
      <div class="space-y-2">
        <label class="block text-xs font-medium text-secondary-foreground">{{ t('执行模式') }}</label>
        <div class="inline-flex rounded-lg border bg-muted/60 p-1">
          <button
            type="button"
            class="h-8 cursor-pointer rounded-md px-3 text-xs font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            :class="mode === 'audit' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
            @click="emit('update:mode', 'audit')"
          >
            {{ t('Audit 审计模式 (推荐先测)') }}
          </button>
          <button
            type="button"
            class="h-8 cursor-pointer rounded-md px-3 text-xs font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            :class="mode === 'enforce' ? 'bg-destructive text-destructive-foreground' : 'text-muted-foreground hover:text-foreground'"
            @click="emit('update:mode', 'enforce')"
          >
            {{ t('Enforce 强制拦截') }}
          </button>
        </div>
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

    <div class="space-y-2 rounded-lg border bg-muted/35 p-4">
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

    <Alert v-if="preview && previewStale" variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
    </Alert>

    <div class="flex flex-wrap items-center gap-2 border-t pt-4">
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
        <RotateCcw class="h-4 w-4 stroke-[1.6]" />
        {{ t('一键回滚策略防护 (UAC)') }}
      </Button>
    </div>

    <Alert v-if="stateInfo" :variant="stateInfo.state.active ? 'success' : 'default'">
      <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <div class="space-y-1 text-xs selectable">
        <div>
          {{ t('状态:') }} {{ stateInfo.state.active ? t('已启用') : t('已回滚停用') }} ·
          {{ t('模式:') }} {{ modeLabel(stateInfo.state.mode) }} ·
          AppLocker: {{ t(stateInfo.state.applocker_applied ? '已启用' : '未启用') }} ·
          WDAC: {{ t(stateInfo.state.wdac_applied ? '已启用' : '未启用') }}
        </div>
        <div v-if="stateInfo.state_path" class="break-all font-mono text-xs text-muted-foreground">
          {{ t('策略状态文件:') }} {{ stateInfo.state_path }}
        </div>
      </div>
    </Alert>

    <div v-if="preview" class="space-y-3">
      <div v-if="preview.applocker_xml" class="space-y-2">
        <div class="text-xs font-medium text-muted-foreground">{{ t('AppLocker Policy XML') }}</div>
        <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.applocker_xml }}</pre>
      </div>
      <div v-if="preview.wdac_xml" class="space-y-2">
        <div class="text-xs font-medium text-muted-foreground">{{ t('WDAC Supplemental Policy XML') }}</div>
        <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/45 p-3 font-mono text-xs text-foreground selectable">{{ preview.wdac_xml }}</pre>
      </div>
    </div>
  </Card>
</template>
