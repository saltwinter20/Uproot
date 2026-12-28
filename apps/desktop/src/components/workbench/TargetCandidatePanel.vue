<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle, ChevronRight, RefreshCw } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import { t } from '@/lib/i18n'
import { buildUnifiedCandidates } from '@/lib/plainFindings'
import type { TargetCandidateList, TargetSeed } from '@/types/uproot'

const props = defineProps<{
  filterType: 'all' | 'shortcuts' | 'installed' | 'processes'
  query: string
  loading: boolean
  data: TargetCandidateList | null
  maxHeightClass?: string
  showRefresh?: boolean
}>()

const emit = defineEmits<{
  refresh: []
  select: [seed: TargetSeed, labelPath: string]
}>()

const candidates = computed(() =>
  buildUnifiedCandidates(props.data, props.query, props.filterType),
)

function localizedSubtitle(subtitle: string): string {
  return subtitle
    .split(' · ')
    .map((part) => t(part))
    .join(' · ')
}
</script>

<template>
  <div class="flex flex-col">
    <div v-if="data?.warnings?.length" class="border-b px-4 py-2.5">
      <Alert variant="warning" class="py-2 text-xs">
        <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
        <div class="space-y-0.5">
          <div class="font-medium">{{ t('读取本机列表时出现提示（{count} 条）', { count: data.warnings.length }) }}</div>
          <div v-for="(w, idx) in data.warnings" :key="idx" class="selectable">{{ w }}</div>
        </div>
      </Alert>
    </div>

    <ScrollArea :viewport-class="maxHeightClass ?? 'max-h-[380px]'">
      <div v-if="loading" class="flex items-center justify-center gap-2 py-12 text-sm text-muted-foreground">
        <RefreshCw class="h-4 w-4 animate-spin stroke-[1.6]" />
        <span>{{ t('正在读取本机快捷方式、已安装程序与进程列表…') }}</span>
      </div>
      <div v-else-if="!candidates.length" class="py-12 text-center text-sm text-muted-foreground">
        {{ t('未找到匹配项。') }}
      </div>
      <div v-else class="divide-y divide-border">
        <button
          v-for="(item, idx) in candidates"
          :key="item.key"
          type="button"
          class="group flex w-full cursor-pointer items-center justify-between gap-4 px-5 py-3.5 text-left transition-colors duration-150 hover:bg-accent/55 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
          @click="emit('select', item.seed, item.labelPath)"
        >
          <div class="flex min-w-0 flex-1 items-center gap-3.5">
            <div
              class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl text-xs font-bold shadow-[0_1px_2px_rgba(0,0,0,0.08)]"
              :class="item.colorClass"
              aria-hidden="true"
            >
              {{ item.monogram }}
            </div>
            <div class="min-w-0 flex-1 space-y-0.5">
              <div class="flex flex-wrap items-center gap-2">
                <span class="truncate text-sm font-semibold text-foreground">{{ item.name }}</span>
                <Badge
                  v-if="item.badge"
                  :variant="item.badgeTone === 'warning' ? 'warning' : 'secondary'"
                  class="rounded-full px-2 py-0.5 text-[11px] font-medium"
                >
                  {{ t(item.badge) }}
                </Badge>
              </div>
              <div class="truncate text-xs text-muted-foreground">{{ localizedSubtitle(item.subtitle) }}</div>
            </div>
          </div>

          <span
            class="inline-flex shrink-0 items-center gap-0.5 rounded-lg px-3 py-1.5 text-xs font-medium transition-all duration-150"
            :class="
              idx === 0
                ? 'bg-brand-soft text-brand group-hover:bg-brand group-hover:text-brand-foreground'
                : 'text-muted-foreground group-hover:bg-accent group-hover:text-foreground'
            "
          >
            <span>{{ t('查看残留') }}</span>
            <ChevronRight class="h-3.5 w-3.5 stroke-[1.9] transition-transform duration-150 group-hover:translate-x-0.5" />
          </span>
        </button>
      </div>
    </ScrollArea>
  </div>
</template>
