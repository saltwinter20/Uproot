<script setup lang="ts">
import { computed } from 'vue'
import { FileSearch, FileUp, FolderOpen, ScanSearch, X } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import TargetCandidatePanel from '@/components/workbench/TargetCandidatePanel.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { RulePackSummary, TargetCandidateList, TargetSeed } from '@/types/uproot'
import type { EntryMode, PickerTab } from '@/types/view'

const props = defineProps<{
  entryMode: EntryMode
  targetPathInput: string
  dragActive: boolean
  busy: boolean
  isDemoMode: boolean
  rulePacks: RulePackSummary[]
  pickerTab: PickerTab
  pickerQuery: string
  pickerLoading: boolean
  pickerData: TargetCandidateList | null
}>()

const emit = defineEmits<{
  'switch-mode': [mode: EntryMode]
  'update:targetPathInput': [value: string]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'analyze-target': [path: string]
  'browse-target': [kind: 'file' | 'folder']
  'use-example': []
  'rule-scan': []
  'update:pickerTab': [value: PickerTab]
  'update:pickerQuery': [value: string]
  'refresh-picker': []
  'select-seed': [seed: TargetSeed, labelPath: string]
}>()

const rulePackLabel = computed(() => {
  const first = props.rulePacks.at(0)
  if (!first) return t('规则包扫描')
  if (props.rulePacks.length === 1) return t('规则包扫描（{name}）', { name: first.name })
  return t('规则包扫描（{name}）', { name: `${first.name} +${props.rulePacks.length - 1}` })
})

const coveredProducts = computed(() =>
  props.rulePacks.flatMap((p) => p.product_names ?? []),
)
</script>

<template>
  <div class="mx-auto flex w-full max-w-4xl flex-col gap-5 py-2">
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h2 class="text-lg font-semibold text-foreground">{{ t('选择要清理或排查的目标') }}</h2>
        <p class="text-sm text-muted-foreground">
          {{ t('选一个想卸载或老弹出图标的软件，先只读扫描并预览，备份后再删。') }}
        </p>
      </div>
      <div class="inline-flex rounded-lg border bg-muted/60 p-1">
        <button
          type="button"
          class="h-8 cursor-pointer rounded-md px-3.5 text-xs font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="entryMode === 'target' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'target')"
        >
          {{ t('目标分析') }}
        </button>
        <button
          type="button"
          class="h-8 cursor-pointer rounded-md px-3.5 text-xs font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="entryMode === 'rulepack' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'rulepack')"
        >
          {{ rulePackLabel }}
        </button>
      </div>
    </div>

    <template v-if="entryMode === 'target'">
      <!-- Compact drop & paste bar -->
      <Card class="overflow-hidden p-2">
        <div
          class="flex flex-col gap-3 rounded-lg border border-dashed px-5 py-4 transition-[border-color,background-color] duration-150"
          :class="dragActive ? 'border-brand bg-brand-soft' : 'border-input bg-muted/20'"
          @dragover.prevent="emit('update:dragActive', true)"
          @dragleave.prevent="emit('update:dragActive', false)"
          @drop.prevent="emit('browser-drop', $event)"
        >
          <div class="flex flex-wrap items-center gap-3">
            <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-brand/20 bg-brand-soft text-brand">
              <FileSearch class="h-4 w-4 stroke-[1.6]" />
            </div>
            <div class="min-w-0 flex-1">
              <div class="text-sm font-medium text-foreground">{{ t('拖拽或粘贴软件路径') }}</div>
              <div class="text-xs text-muted-foreground">{{ t('支持 .lnk / .url / .exe / 目录') }}</div>
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
              <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'file')">
                <FileUp class="h-3.5 w-3.5 stroke-[1.6]" />
                {{ t('浏览文件') }}
              </Button>
              <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'folder')">
                <FolderOpen class="h-3.5 w-3.5 stroke-[1.6]" />
                {{ t('浏览文件夹') }}
              </Button>
              <Button v-if="isDemoMode" variant="outline" size="sm" :disabled="busy" @click="emit('use-example')">
                {{ t('使用示例：RogueBox 流氓软件') }}
              </Button>
            </div>
          </div>

          <div class="flex flex-col gap-2 sm:flex-row">
            <div class="relative flex flex-1 items-center">
              <input
                :value="targetPathInput"
                @input="emit('update:targetPathInput', eventInputValue($event))"
                type="text"
                :placeholder="t('C:\\Users\\Alice\\Desktop\\应用.lnk')"
                class="h-9 w-full rounded-lg border border-input bg-card px-3 pr-8 font-mono text-xs text-foreground placeholder:text-muted-foreground/80 selectable focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
                @keyup.enter="emit('analyze-target', targetPathInput)"
              />
              <button
                v-if="targetPathInput"
                type="button"
                :aria-label="t('清空')"
                :title="t('清空')"
                class="absolute right-2 cursor-pointer rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground"
                @click="emit('update:targetPathInput', '')"
              >
                <X class="h-3.5 w-3.5 stroke-[1.75]" />
              </button>
            </div>
            <Button class="shrink-0" :disabled="busy || !targetPathInput.trim()" @click="emit('analyze-target', targetPathInput)">
              <ScanSearch class="h-4 w-4 stroke-[1.6]" />
              {{ t('开始分析') }}
            </Button>
          </div>
        </div>
      </Card>

      <!-- Inline local candidate picker: immediate first-glance usability -->
      <Card class="overflow-hidden">
        <div class="flex items-center justify-between border-b bg-muted/30 px-4 py-2.5">
          <div class="text-xs font-semibold text-foreground">{{ t('或直接从本机选择') }}</div>
          <span class="text-xs text-muted-foreground">{{ t('识别软件本体、持久化痕迹与本地源头，提供保守、标准、彻底三档清理方案。') }}</span>
        </div>
        <TargetCandidatePanel
          :tab="pickerTab"
          :query="pickerQuery"
          :loading="pickerLoading"
          :data="pickerData"
          max-height-class="max-h-80"
          @update:tab="emit('update:pickerTab', $event)"
          @update:query="emit('update:pickerQuery', $event)"
          @refresh="emit('refresh-picker')"
          @select="(seed, label) => emit('select-seed', seed, label)"
        />
      </Card>
    </template>

    <template v-else>
      <Card class="overflow-hidden p-2">
        <div class="flex flex-col items-center gap-4 rounded-lg border border-dashed border-input bg-muted/20 px-8 py-10 text-center">
          <div class="flex h-12 w-12 items-center justify-center rounded-xl border border-brand/20 bg-brand-soft text-brand">
            <ScanSearch class="h-5 w-5 stroke-[1.6]" />
          </div>
          <div class="max-w-lg space-y-2">
            <h3 class="text-base font-semibold text-foreground">{{ rulePackLabel }}</h3>
            <p class="text-balance text-sm text-muted-foreground">
              {{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}
            </p>
          </div>
          <div v-if="coveredProducts.length" class="flex max-w-2xl flex-wrap justify-center gap-1.5">
            <Badge v-for="prod in coveredProducts" :key="prod" variant="secondary">
              {{ prod }}
            </Badge>
          </div>
          <Button size="lg" class="mt-1" :disabled="busy" @click="emit('rule-scan')">
            <ScanSearch class="h-4 w-4 stroke-[1.6]" />
            {{ t('开始只读扫描') }}
          </Button>
        </div>
      </Card>
    </template>
  </div>
</template>
