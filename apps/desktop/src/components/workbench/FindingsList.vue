<script setup lang="ts">
import { ChevronRight, Lock } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { t } from '@/lib/i18n'
import { ARTIFACT_KIND_LABELS, type Finding } from '@/types/uproot'
import type { FindingGroup } from '@/types/view'

defineProps<{
  groups: FindingGroup[]
  expandedGroups: Set<string>
  selectedIds: Set<string>
  activeFindingId: string | null
  readOnly: boolean
}>()

const emit = defineEmits<{
  'toggle-group': [productName: string]
  'select-group': [productName: string, select: boolean]
  'toggle-finding': [finding: Finding, checked: boolean]
  'select-finding': [finding: Finding]
  'reset-filters': []
}>()
</script>

<template>
  <div class="space-y-3">
    <Card v-if="!groups.length" class="space-y-2 p-6 text-center">
      <div class="text-sm text-muted-foreground">{{ t('没有符合当前搜索或筛选条件的条目。') }}</div>
      <Button variant="outline" size="sm" @click="emit('reset-filters')">{{ t('清除筛选') }}</Button>
    </Card>

    <Card v-for="group in groups" :key="group.productName" class="overflow-hidden">
      <button
        type="button"
        class="flex w-full flex-wrap items-center justify-between gap-2 bg-muted/30 px-4 py-2.5 text-left transition-colors hover:bg-muted/60 cursor-pointer"
        @click="emit('toggle-group', group.productName)"
      >
        <div class="flex min-w-0 items-center gap-2 text-sm font-medium">
          <ChevronRight
            class="h-4 w-4 shrink-0 text-muted-foreground transition-transform duration-200"
            :class="expandedGroups.has(group.productName) && 'rotate-90'"
          />
          <span class="truncate">{{ group.productName }}</span>
          <span class="text-xs font-normal text-muted-foreground tabular-nums">{{ group.items.length }}</span>
        </div>
        <div class="flex flex-wrap items-center gap-1.5">
          <template v-if="!readOnly && groups.length > 1 && group.removableCount > 0">
            <span
              role="button"
              tabindex="0"
              class="rounded px-1.5 py-0.5 text-[11px] font-normal text-muted-foreground hover:bg-accent hover:text-foreground"
              @click.stop="emit('select-group', group.productName, true)"
              @keyup.enter.stop="emit('select-group', group.productName, true)"
            >{{ t('全选本组') }}</span>
            <span
              v-if="group.selectedRemovableCount > 0"
              role="button"
              tabindex="0"
              class="rounded px-1.5 py-0.5 text-[11px] font-normal text-muted-foreground hover:bg-accent hover:text-foreground"
              @click.stop="emit('select-group', group.productName, false)"
              @keyup.enter.stop="emit('select-group', group.productName, false)"
            >{{ t('清空本组') }}</span>
          </template>
          <Badge v-if="group.protectedCount" variant="success">{{ t('保护 {count}', { count: group.protectedCount }) }}</Badge>
          <Badge v-if="group.safemodeCount" variant="destructive">{{ t('安全模式 {count}', { count: group.safemodeCount }) }}</Badge>
        </div>
      </button>

      <div class="accordion" :data-open="expandedGroups.has(group.productName)">
        <div class="accordion-inner divide-y">
          <div
            v-for="f in group.items"
            :key="f.id"
            @click="emit('select-finding', f)"
            :class="[
              'flex items-start gap-3 px-4 py-2.5 text-sm transition-colors duration-150 cursor-pointer hover:bg-accent/40',
              activeFindingId === f.id && 'bg-accent/55',
            ]"
          >
            <div class="pt-0.5" @click.stop>
              <Checkbox
                :model-value="selectedIds.has(f.id)"
                :disabled="!f.removable || readOnly"
                @update:model-value="(v) => emit('toggle-finding', f, v)"
              />
            </div>
            <div class="min-w-0 flex-1 space-y-0.5">
              <div class="flex flex-wrap items-center gap-2">
                <span class="truncate text-[13px] font-medium">{{ f.display_name }}</span>
                <span class="text-[11px] text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[f.kind]) }}</span>
                <Badge v-if="f.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
                <Badge v-else-if="!f.removable" variant="success">
                  <Lock class="h-3 w-3" />
                  {{ t('受保护') }}
                </Badge>
                <Badge v-else-if="f.confidence === 'low'" variant="secondary">{{ t('低(疑似)') }}</Badge>
              </div>
              <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ f.target }}</div>
            </div>
          </div>
        </div>
      </div>
    </Card>
  </div>
</template>
