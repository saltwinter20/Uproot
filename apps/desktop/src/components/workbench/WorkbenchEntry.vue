<script setup lang="ts">
import { FileSearch, FileUp, FolderOpen, List, ScanSearch, X } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { EntryMode } from '@/types/view'

defineProps<{
  entryMode: EntryMode
  targetPathInput: string
  dragActive: boolean
  busy: boolean
  isDemoMode: boolean
}>()

const emit = defineEmits<{
  'switch-mode': [mode: EntryMode]
  'update:targetPathInput': [value: string]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'analyze-target': [path: string]
  'browse-target': [kind: 'file' | 'folder']
  'open-picker': []
  'use-example': []
  'rule-scan': []
}>()

const pipelineSteps = [
  { num: '01', labelKey: '目标', descKey: '识别快捷方式与签名' },
  { num: '02', labelKey: '选择', descKey: '关联进程与持久化项' },
  { num: '03', labelKey: '预览', descKey: '确认方案并自动备份' },
  { num: '04', labelKey: '复检', descKey: '重启核验防止复活' },
]
</script>

<template>
  <div class="mx-auto flex w-full max-w-3xl flex-col gap-5 py-6">
    <!-- Mode switch sits cleanly above the primary card -->
    <div class="flex items-center justify-between gap-4">
      <div class="inline-flex rounded-lg border bg-muted/60 p-1">
        <button
          type="button"
          class="h-8 cursor-pointer rounded-md px-4 text-sm font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="entryMode === 'target' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'target')"
        >
          {{ t('目标分析') }}
        </button>
        <button
          type="button"
          class="h-8 cursor-pointer rounded-md px-4 text-sm font-medium transition-[background-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          :class="entryMode === 'rulepack' ? 'surface-raised bg-card text-foreground shadow-[0_1px_2px_rgba(17,24,39,0.06)] dark:shadow-none' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'rulepack')"
        >
          {{ t('规则包扫描') }}
        </button>
      </div>
      <span class="hidden text-xs text-muted-foreground sm:inline">
        {{ entryMode === 'target' ? t('支持 .lnk / .url / .exe / 目录') : t('只读扫描，默认保护个人资料') }}
      </span>
    </div>

    <Card class="overflow-hidden p-2">
      <template v-if="entryMode === 'target'">
        <div
          class="rounded-lg border border-dashed px-8 py-10 text-center transition-[border-color,background-color] duration-150"
          :class="dragActive ? 'border-brand bg-brand-soft' : 'border-input bg-muted/20'"
          @dragover.prevent="emit('update:dragActive', true)"
          @dragleave.prevent="emit('update:dragActive', false)"
          @drop.prevent="emit('browser-drop', $event)"
        >
          <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-xl border border-brand/20 bg-brand-soft text-brand">
            <FileSearch class="h-5 w-5 stroke-[1.6]" />
          </div>
          <h2 class="text-balance mt-4 text-lg font-semibold text-foreground">
            {{ t('把桌面快捷方式、.url、.exe 或文件夹拖到这里') }}
          </h2>
          <p class="text-balance mx-auto mt-2 max-w-md text-sm text-muted-foreground">
            {{ t('识别软件本体、持久化痕迹与本地源头，提供保守、标准、彻底三档清理方案。') }}
          </p>

          <div class="mx-auto mt-6 flex max-w-xl flex-col gap-2 sm:flex-row">
            <div class="relative flex flex-1 items-center">
              <input
                :value="targetPathInput"
                @input="emit('update:targetPathInput', eventInputValue($event))"
                type="text"
                :placeholder="t('C:\\Users\\Alice\\Desktop\\应用.lnk')"
                class="h-10 w-full rounded-lg border border-input bg-card px-3 pr-8 font-mono text-xs text-foreground placeholder:text-muted-foreground/80 selectable focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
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
            <Button size="lg" class="shrink-0" :disabled="busy || !targetPathInput.trim()" @click="emit('analyze-target', targetPathInput)">
              <ScanSearch class="h-4 w-4 stroke-[1.6]" />
              {{ t('开始分析') }}
            </Button>
          </div>

          <div class="mt-4 flex flex-wrap items-center justify-center gap-2">
            <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'file')">
              <FileUp class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('浏览文件') }}
            </Button>
            <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'folder')">
              <FolderOpen class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('浏览文件夹') }}
            </Button>
            <Button variant="secondary" size="sm" :disabled="busy" @click="emit('open-picker')">
              <List class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('从本机选择') }}
            </Button>
          </div>

          <div v-if="isDemoMode" class="mt-6 flex items-center justify-center gap-2 border-t pt-5">
            <span class="text-xs text-muted-foreground">{{ t('预览模式') }}</span>
            <Button variant="outline" size="sm" :disabled="busy" @click="emit('use-example')">
              {{ t('使用示例：RogueBox 流氓软件') }}
            </Button>
          </div>
        </div>
      </template>

      <template v-else>
        <div class="flex flex-col items-center gap-4 rounded-lg border border-dashed border-input bg-muted/20 px-8 py-12 text-center">
          <div class="flex h-12 w-12 items-center justify-center rounded-xl border border-brand/20 bg-brand-soft text-brand">
            <ScanSearch class="h-5 w-5 stroke-[1.6]" />
          </div>
          <div class="max-w-md space-y-2">
            <h2 class="text-lg font-semibold text-foreground">{{ t('规则包扫描（内置规则）') }}</h2>
            <p class="text-balance text-sm text-muted-foreground">
              {{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}
            </p>
          </div>
          <Button size="lg" class="mt-2" :disabled="busy" @click="emit('rule-scan')">
            <ScanSearch class="h-4 w-4 stroke-[1.6]" />
            {{ t('开始只读扫描') }}
          </Button>
        </div>
      </template>
    </Card>

    <!-- Quiet product pipeline strip: communicates Uproot's forensic workflow -->
    <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <div
        v-for="step in pipelineSteps"
        :key="step.num"
        class="rounded-xl border bg-card px-4 py-3"
      >
        <div class="flex items-center gap-2">
          <span class="font-mono text-xs font-medium text-brand tabular-nums">{{ step.num }}</span>
          <span class="text-sm font-medium text-foreground">{{ t(step.labelKey) }}</span>
        </div>
        <div class="mt-1 text-xs text-muted-foreground">{{ t(step.descKey) }}</div>
      </div>
    </div>
  </div>
</template>
