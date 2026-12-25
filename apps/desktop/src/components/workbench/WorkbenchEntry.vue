<script setup lang="ts">
import { FileSearch, FolderOpen, List, ScanSearch, X } from 'lucide-vue-next'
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
</script>

<template>
  <Card class="mx-auto max-w-3xl space-y-5 p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="inline-flex rounded-lg border bg-muted/40 p-1">
        <button
          type="button"
          class="rounded-md px-3 py-1.5 text-sm font-medium transition-colors cursor-pointer"
          :class="entryMode === 'target' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'target')"
        >
          {{ t('指定目标分析（拖入 / 粘贴）') }}
        </button>
        <button
          type="button"
          class="rounded-md px-3 py-1.5 text-sm font-medium transition-colors cursor-pointer"
          :class="entryMode === 'rulepack' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
          @click="emit('switch-mode', 'rulepack')"
        >
          {{ t('规则包扫描（内置规则）') }}
        </button>
      </div>
    </div>

    <template v-if="entryMode === 'target'">
      <div
        class="rounded-xl border-2 border-dashed p-8 text-center transition-colors"
        :class="dragActive ? 'border-primary bg-primary/5' : 'border-border'"
        @dragover.prevent="emit('update:dragActive', true)"
        @dragleave.prevent="emit('update:dragActive', false)"
        @drop.prevent="emit('browser-drop', $event)"
      >
        <div class="mx-auto flex h-11 w-11 items-center justify-center rounded-full bg-primary/10 text-primary">
          <FileSearch class="h-5 w-5" />
        </div>
        <div class="mt-3 text-base font-semibold">{{ t('把桌面快捷方式、.url、.exe 或文件夹拖到这里') }}</div>
        <p class="mx-auto mt-1.5 max-w-lg text-xs text-muted-foreground">
          {{ t('自动识别目标软件、关联痕迹、持久化机制与本地源头，并给出保守 / 标准 / 彻底三档清理方案。') }}
        </p>
        <div class="mx-auto mt-5 flex max-w-xl flex-col gap-2 sm:flex-row">
          <div class="relative flex flex-1 items-center">
            <input
              :value="targetPathInput"
              @input="emit('update:targetPathInput', eventInputValue($event))"
              type="text"
              :placeholder="t('例如 C:\\Users\\Alice\\Desktop\\某某软件.lnk')"
              class="h-10 w-full rounded-md border bg-background px-3 pr-8 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
              @keyup.enter="emit('analyze-target', targetPathInput)"
            />
            <button
              v-if="targetPathInput"
              type="button"
              :aria-label="t('清空')"
              :title="t('清空')"
              class="absolute right-2 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
              @click="emit('update:targetPathInput', '')"
            >
              <X class="h-3.5 w-3.5" />
            </button>
          </div>
          <Button :disabled="busy || !targetPathInput.trim()" @click="emit('analyze-target', targetPathInput)">
            <ScanSearch class="h-4 w-4" />
            {{ t('开始分析') }}
          </Button>
        </div>
        <div class="mt-4 flex flex-wrap items-center justify-center gap-2">
          <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'file')">
            <FolderOpen class="h-3.5 w-3.5" />
            {{ t('浏览文件') }}
          </Button>
          <Button variant="ghost" size="sm" :disabled="busy" @click="emit('browse-target', 'folder')">
            <FolderOpen class="h-3.5 w-3.5" />
            {{ t('浏览文件夹') }}
          </Button>
          <Button variant="secondary" size="sm" :disabled="busy" @click="emit('open-picker')">
            <List class="h-3.5 w-3.5" />
            {{ t('从本机选择') }}
          </Button>
        </div>
        <div v-if="isDemoMode" class="mt-4 border-t pt-4">
          <Button variant="outline" size="sm" :disabled="busy" @click="emit('use-example')">
            {{ t('使用示例：RogueBox 流氓软件') }}
          </Button>
        </div>
      </div>
    </template>

    <template v-else>
      <div class="flex flex-col items-center gap-4 rounded-xl border border-dashed p-8 text-center">
        <div class="flex h-11 w-11 items-center justify-center rounded-full bg-primary/10 text-primary">
          <ScanSearch class="h-5 w-5" />
        </div>
        <div class="max-w-md space-y-1">
          <div class="text-base font-semibold">{{ t('规则包扫描（内置规则）') }}</div>
          <p class="text-xs text-muted-foreground">
            {{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}
          </p>
        </div>
        <Button :disabled="busy" @click="emit('rule-scan')">
          <ScanSearch class="h-4 w-4" />
          {{ t('开始只读扫描') }}
        </Button>
      </div>
    </template>
  </Card>
</template>
