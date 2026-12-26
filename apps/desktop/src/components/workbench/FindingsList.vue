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
    <Card v-if="!groups.length" class="space-y-3 p-6 text-center">
      <div class="text-sm text-muted-foreground">{{ t('没有符合当前搜索或筛选条件的条目。') }}</div>
      <Button variant="outline" size="sm" @click="emit('reset-filters')">{{ t('清除筛选') }}</Button>
    </Card>

    <Card v-for="group in groups" :key="group.productName" class="overflow-hidden">
      <button
        type="button"
        class="flex w-full cursor-pointer flex-wrap items-center justify-between gap-2 border-b bg-muted/40 px-4 py-3 text-left transition-colors hover:bg-muted/70"
        @click="emit('toggle-group', group.productName)"
      >
        <div class="flex min-w-0 items-center gap-2 text-sm font-semibold text-foreground">
          <ChevronRight
            class="h-4 w-4 shrink-0 stroke-[1.6] text-muted-foreground transition-transform duration-150"
            :class="expandedGroups.has(group.productName) && 'rotate-90'"
          />
          <span class="truncate">{{ group.productName }}</span>
          <span class="font-mono text-xs font-normal text-muted-foreground tabular-nums">{{ group.items.length }}</span>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <template v-if="!readOnly && groups.length > 1 && group.removableCount > 0">
            <span
              role="button"
              tabindex="0"
              class="rounded-md px-2 py-0.5 text-xs font-normal text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
              @click.stop="emit('select-group', group.productName, true)"
              @keyup.enter.stop="emit('select-group', group.productName, true)"
            >{{ t('全选本组') }}</span>
            <span
              v-if="group.selectedRemovableCount > 0"
              role="button"
              tabindex="0"
              class="rounded-md px-2 py-0.5 text-xs font-normal text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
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
              'relative flex cursor-pointer items-start gap-3 px-4 py-3 text-sm transition-[background-color] duration-150',
              activeFindingId === f.id
                ? 'bg-brand-soft'
                : 'hover:bg-accent/55',
            ]"
          >
            <!-- Signature cobalt active rail -->
            <span
              v-if="activeFindingId === f.id"
              class="absolute left-0 top-0 bottom-0 w-0.5 bg-brand"
              aria-hidden="true"
            />
            <div class="pt-0.5" @click.stop>
              <Checkbox
                :model-value="selectedIds.has(f.id)"
                :disabled="!f.removable || readOnly"
                @update:model-value="(v) => emit('toggle-finding', f, v)"
              />
            </div>
            <div class="min-w-0 flex-1 space-y-1">
              <div class="flex items-center justify-between gap-3">
                <span class="truncate text-sm font-medium text-foreground">{{ f.display_name }}</span>
                <div class="flex shrink-0 items-center gap-2">
                  <Badge v-if="f.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
                  <Badge v-else-if="!f.removable" variant="success">
                    <Lock class="h-3 w-3 stroke-[1.75]" />
                    {{ t('受保护') }}
                  </Badge>
                  <Badge v-else-if="f.confidence === 'low'" variant="secondary">{{ t('低(疑似)') }}</Badge>
                  <span class="hidden text-xs text-muted-foreground sm:inline">{{ t(ARTIFACT_KIND_LABELS[f.kind]) }}</span>
                </div>
              </div>
              <div class="truncate font-mono text-xs text-muted-foreground selectable">{{ f.target }}</div>
            </div>
          </div>
        </div>
      </div>
    </Card>
  </div>
</template>
