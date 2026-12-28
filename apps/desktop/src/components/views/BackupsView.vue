<script setup lang="ts">
import { ref } from 'vue'
import { Archive, ChevronDown, RefreshCw, RotateCcw } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import { t } from '@/lib/i18n'
import { ARTIFACT_KIND_LABELS, type BackupSummary } from '@/types/uproot'

defineProps<{
  backups: BackupSummary[]
  loading: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  refresh: []
  restore: [manifestPath: string]
}>()

const expandedIds = ref<Set<string>>(new Set())

function setExpanded(id: string, open: boolean) {
  const next = new Set(expandedIds.value)
  if (open) next.add(id)
  else next.delete(id)
  expandedIds.value = next
}

function formatDate(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleString()
}
</script>

<template>
  <Card class="mx-auto max-w-[960px] space-y-5 rounded-2xl p-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="space-y-1">
        <h2 class="text-base font-semibold text-foreground">{{ t('所有已保存的清理备份') }}</h2>
        <p class="max-w-2xl text-sm text-muted-foreground">
          {{ t('每次真实清理前都会在此保留恢复清单。即使开始了新任务，也可以随时回来查看和恢复。') }}
        </p>
      </div>
      <Button variant="outline" :disabled="loading || busy" @click="emit('refresh')">
        <RefreshCw :class="['h-4 w-4 stroke-[1.6]', loading && 'animate-spin']" />
        {{ t('刷新备份列表') }}
      </Button>
    </div>

    <div v-if="loading && !backups.length" class="flex items-center justify-center gap-2 py-12 text-xs text-muted-foreground">
      <RefreshCw class="h-4 w-4 animate-spin" />
      <span>{{ t('正在加载备份清单…') }}</span>
    </div>

    <div v-else-if="!backups.length" class="flex flex-col items-center gap-2 rounded-lg border border-dashed bg-muted/20 px-6 py-12 text-center">
      <Archive class="h-8 w-8 stroke-[1.4] text-muted-foreground" />
      <div class="text-sm font-medium text-foreground">{{ t('暂无备份记录') }}</div>
      <div class="max-w-md text-xs text-muted-foreground">{{ t('执行一次真实清理后，会自动生成可恢复的备份清单并显示在这里。') }}</div>
    </div>

    <div v-else class="space-y-3">
      <div
        v-for="b in backups"
        :key="b.manifest_id"
        class="overflow-hidden rounded-lg border bg-card"
      >
        <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
          <div class="min-w-0 flex-1 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-mono text-sm font-medium text-foreground tabular-nums">{{ formatDate(b.created_at) }}</span>
              <Badge variant="secondary">{{ t('{count} 项', { count: b.items_count }) }}</Badge>
              <Badge :variant="b.restore_point_created ? 'success' : 'outline'">
                {{ b.restore_point_created ? t('含系统还原点') : t('无系统还原点') }}
              </Badge>
            </div>
            <div class="truncate font-mono text-xs text-muted-foreground selectable">{{ b.manifest_path }}</div>
          </div>
          <div class="flex shrink-0 items-center gap-2">
            <Button variant="ghost" size="sm" @click="setExpanded(b.manifest_id, !expandedIds.has(b.manifest_id))">
              <span>{{ expandedIds.has(b.manifest_id) ? t('收起备份项') : t('查看备份项 ({count})', { count: b.items_count }) }}</span>
              <ChevronDown
                class="h-3.5 w-3.5 transition-transform duration-150"
                :class="expandedIds.has(b.manifest_id) && 'rotate-180'"
              />
            </Button>
            <Button variant="outline" size="sm" :disabled="busy" @click="emit('restore', b.manifest_path)">
              <RotateCcw class="h-3.5 w-3.5 stroke-[1.6]" />
              {{ t('恢复此备份') }}
            </Button>
          </div>
        </div>

        <Collapsible
          :open="expandedIds.has(b.manifest_id)"
          @update:open="(open) => setExpanded(b.manifest_id, open)"
        >
          <template #trigger>
            <div class="hidden" aria-hidden="true" />
          </template>
          <div class="divide-y border-t bg-muted/25">
            <div v-if="!b.items.length" class="px-4 py-3 text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <div v-for="(item, idx) in b.items" :key="idx" class="flex items-center justify-between gap-3 px-4 py-2 text-xs">
              <div class="min-w-0 flex-1 space-y-0.5">
                <div class="truncate font-medium text-foreground">{{ item.display_name || item.target }}</div>
                <div class="truncate font-mono text-muted-foreground selectable">{{ item.target }}</div>
              </div>
              <Badge variant="outline">{{ t(ARTIFACT_KIND_LABELS[item.kind]) }}</Badge>
            </div>
          </div>
        </Collapsible>
      </div>
    </div>
  </Card>
</template>
