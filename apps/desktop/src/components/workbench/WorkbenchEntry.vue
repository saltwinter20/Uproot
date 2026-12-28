<script setup lang="ts">
import { computed, ref } from 'vue'
import { ChevronDown, ChevronRight, RefreshCw, Search, ShieldCheck, X } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Popover from '@/components/ui/Popover.vue'
import TargetCandidatePanel from '@/components/workbench/TargetCandidatePanel.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import { looksLikePath } from '@/lib/plainFindings'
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

const listFilter = ref<'all' | 'shortcuts' | 'installed' | 'processes'>('all')
const filterOpen = ref(false)

const filterOptions: { key: 'all' | 'shortcuts' | 'installed' | 'processes'; labelKey: string }[] = [
  { key: 'all', labelKey: '全部软件' },
  { key: 'shortcuts', labelKey: '桌面快捷方式' },
  { key: 'installed', labelKey: '已安装程序列表' },
  { key: 'processes', labelKey: '运行中进程列表' },
]

const isPathInput = computed(() => looksLikePath(props.targetPathInput))
const searchFilterText = computed(() => (isPathInput.value ? '' : props.targetPathInput))

const filterLabel = computed(() => {
  if (listFilter.value === 'shortcuts') return t('桌面快捷方式')
  if (listFilter.value === 'installed') return t('已安装程序列表')
  if (listFilter.value === 'processes') return t('运行中进程列表')
  return t('全部软件')
})

function handleInputSubmit() {
  if (isPathInput.value) {
    emit('analyze-target', props.targetPathInput)
  }
}

function selectListFilter(next: 'all' | 'shortcuts' | 'installed' | 'processes') {
  listFilter.value = next
  filterOpen.value = false
}
</script>

<template>
  <div class="mx-auto flex w-full max-w-[780px] flex-col gap-6 py-4 lg:py-8">
    <!-- Minimalist hero header -->
    <div class="space-y-2">
      <h2 class="text-[28px] font-bold tracking-tight text-foreground">
        {{ t('想彻底删掉哪个软件？') }}
      </h2>
      <p class="text-[15px] text-muted-foreground">
        {{ t('选一个软件，或把桌面图标拖进来。只看不删，确认后再清理。') }}
      </p>
    </div>

    <!-- Single unified search / drop / path bar -->
    <div
      class="flex h-[60px] items-center gap-3 rounded-2xl border border-dashed bg-card px-4 shadow-[0_1px_3px_rgba(17,24,39,0.04)] transition-[border-color,background-color,box-shadow] duration-150 focus-within:border-solid focus-within:border-brand focus-within:ring-4 focus-within:ring-ring/40 dark:shadow-none"
      :class="dragActive ? 'border-solid border-brand bg-brand-soft' : 'border-brand/35'"
      @dragover.prevent="emit('update:dragActive', true)"
      @dragleave.prevent="emit('update:dragActive', false)"
      @drop.prevent="emit('browser-drop', $event)"
    >
      <Search class="h-[18px] w-[18px] shrink-0 stroke-[1.8] text-muted-foreground" />
      <input
        :value="targetPathInput"
        type="text"
        :placeholder="t('搜索软件名称，或拖入桌面快捷方式 / 安装包…')"
        class="h-full min-w-0 flex-1 bg-transparent text-sm text-foreground placeholder:text-muted-foreground/85 selectable focus:outline-none"
        @input="emit('update:targetPathInput', eventInputValue($event))"
        @keyup.enter="handleInputSubmit"
      />
      <button
        v-if="targetPathInput"
        type="button"
        :aria-label="t('清空')"
        class="cursor-pointer rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground"
        @click="emit('update:targetPathInput', '')"
      >
        <X class="h-4 w-4 stroke-[1.75]" />
      </button>
      <Button
        v-if="isPathInput"
        size="sm"
        class="h-9 shrink-0 rounded-xl px-4"
        :disabled="busy"
        @click="handleInputSubmit"
      >
        <span>{{ t('查看残留') }}</span>
        <ChevronRight class="h-4 w-4 stroke-[2]" />
      </Button>
      <Button
        v-else
        variant="outline"
        size="sm"
        class="h-9 shrink-0 rounded-xl px-4"
        :disabled="busy"
        @click="emit('browse-target', 'file')"
      >
        {{ t('浏览文件') }}
      </Button>
    </div>

    <!-- Clean unified software list -->
    <section class="space-y-2.5">
      <div class="flex flex-wrap items-center justify-between gap-2 px-1">
        <div class="flex items-center gap-2">
          <h3 class="text-xs font-medium text-muted-foreground">{{ t('本机找到的软件') }}</h3>
          <Popover :open="filterOpen" align="start" content-class="w-40 space-y-0.5 p-1.5 text-xs" @update:open="filterOpen = $event">
            <template #trigger>
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1 rounded-md px-1.5 py-0.5 text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
              >
                <span>{{ filterLabel }}</span>
                <ChevronDown class="h-3 w-3 stroke-[1.75]" />
              </button>
            </template>
            <button
              v-for="opt in filterOptions"
              :key="opt.key"
              type="button"
              class="flex h-8 w-full cursor-pointer items-center rounded-lg px-2.5 text-left transition-colors hover:bg-accent"
              :class="listFilter === opt.key && 'bg-accent font-medium text-foreground'"
              @click="selectListFilter(opt.key)"
            >
              {{ t(opt.labelKey) }}
            </button>
            <div class="mt-0.5 border-t pt-1">
              <button
                type="button"
                class="flex h-8 w-full cursor-pointer items-center gap-1.5 rounded-lg px-2.5 text-left text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                @click="emit('refresh-picker'); filterOpen = false"
              >
                <RefreshCw class="h-3 w-3 stroke-[1.75]" />
                <span>{{ t('刷新列表') }}</span>
              </button>
            </div>
          </Popover>
        </div>
        <span class="text-xs text-muted-foreground">{{ t('点击即可查看残留') }}</span>
      </div>

      <Card class="overflow-hidden rounded-2xl">
        <TargetCandidatePanel
          :filter-type="listFilter"
          :query="searchFilterText"
          :loading="pickerLoading"
          :data="pickerData"
          max-height-class="max-h-[380px]"
          @refresh="emit('refresh-picker')"
          @select="(seed, label) => emit('select-seed', seed, label)"
        />
      </Card>
    </section>

    <!-- Understated secondary suite-scan banner -->
    <button
      type="button"
      class="group flex w-full cursor-pointer items-center justify-between gap-4 rounded-2xl border border-brand/20 bg-brand-soft/65 px-5 py-4 text-left transition-[background-color,border-color] duration-150 hover:border-brand/35 hover:bg-brand-soft disabled:pointer-events-none disabled:opacity-50"
      :disabled="busy"
      @click="emit('rule-scan')"
    >
      <div class="flex min-w-0 items-center gap-3.5">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-card text-brand shadow-[0_1px_2px_rgba(37,99,235,0.1)] dark:bg-[#1b2434] dark:shadow-none">
          <ShieldCheck class="h-5 w-5 stroke-[1.7]" />
        </div>
        <div class="min-w-0 space-y-0.5">
          <div class="text-sm font-semibold text-foreground">{{ t('不知道具体是哪个？') }}</div>
          <div class="truncate text-xs text-muted-foreground">{{ t('一键扫描常见全家桶残留（完全只读）') }}</div>
        </div>
      </div>
      <span class="inline-flex shrink-0 items-center gap-1 rounded-xl border border-brand/25 bg-card px-4 py-2 text-xs font-medium text-brand shadow-[0_1px_2px_rgba(17,24,39,0.04)] transition-all duration-150 group-hover:bg-brand group-hover:text-brand-foreground dark:bg-[#1c2536] dark:shadow-none">
        <span>{{ t('开始扫描') }}</span>
        <ChevronRight class="h-3.5 w-3.5 stroke-[2] transition-transform duration-150 group-hover:translate-x-0.5" />
      </span>
    </button>
  </div>
</template>
