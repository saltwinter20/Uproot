<script setup lang="ts">
import { computed, reactive } from 'vue'
import { LayoutGroup, Motion } from 'motion-v'
import { Activity, ChevronRight, Lock, Package, GitBranch } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import Tooltip from '@/components/ui/Tooltip.vue'
import { t } from '@/lib/i18n'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import {
  buildPlainGroups,
  plainFindingTitle,
  plainKindTag,
  type PlainCategoryId,
} from '@/lib/plainFindings'
import type { Finding, TargetAnalysis } from '@/types/uproot'

const props = defineProps<{
  findings: Finding[]
  targetAnalysis: TargetAnalysis | null
  selectedIds: Set<string>
  activeFindingId: string | null
  drawerOpen: boolean
  readOnly: boolean
}>()

const emit = defineEmits<{
  'toggle-finding': [finding: Finding, checked: boolean]
  'toggle-category': [items: Finding[], select: boolean]
  'inspect-finding': [finding: Finding]
}>()

const grouped = computed(() =>
  buildPlainGroups(props.findings, props.selectedIds, props.targetAnalysis),
)

function categoryIcon(id: PlainCategoryId) {
  if (id === 'background') return Activity
  if (id === 'sources') return GitBranch
  return Package
}

function isSourceFinding(f: Finding): boolean {
  return (
    f.extra?.['source_candidate'] === true ||
    f.kind === 'wmi_subscription' ||
    grouped.value.sourceTargets.has(f.target.toLowerCase())
  )
}

function inspectFirstProtected() {
  const first = grouped.value.protectedItems.at(0)
  if (first) emit('inspect-finding', first)
}
const collapsed = reactive(new Set<PlainCategoryId>())
</script>

<template>
  <div>
    <LayoutGroup id="plain-findings-list">
      <div class="divide-y divide-border">
        <section
          v-for="group in grouped.groups"
          :key="group.id"
          class="space-y-1 px-4 py-2"
        >
          <div class="sticky top-0 z-10 -mx-4 -mt-2 flex items-center justify-between gap-2 bg-brand-soft px-4 py-2">
            <button class="flex min-w-0 cursor-pointer items-center gap-2" :aria-expanded="!collapsed.has(group.id)" @click="collapsed.has(group.id) ? collapsed.delete(group.id) : collapsed.add(group.id)">
              <ChevronRight class="size-4 transition-transform" :class="!collapsed.has(group.id) && 'rotate-90'" />
              <component
                :is="categoryIcon(group.id)"
                class="h-4 w-4 shrink-0 stroke-[1.8]"
                :class="group.id === 'sources' ? 'text-warning' : 'text-brand'"
              />
              <span class="truncate text-sm font-semibold text-foreground">{{ t(group.titleKey) }}</span>
              <Badge
                v-if="group.recommendedBadge"
                variant="warning"
                class="rounded-full px-2 py-0.5 text-[11px] font-medium"
              >
                {{ t('建议清理') }}
              </Badge>
              <span class="font-mono text-xs text-muted-foreground tabular-nums">
                {{ t('{count} 项', { count: group.items.length }) }}
              </span>
            </button>

            <button
              v-if="!readOnly && group.removableCount"
              type="button"
              class="cursor-pointer rounded-md px-2 py-0.5 text-xs font-medium transition-colors hover:bg-accent"
              :class="group.selectedCount === group.removableCount ? 'text-muted-foreground' : 'text-brand'"
              @click="emit('toggle-category', group.items, group.selectedCount < group.removableCount)"
            >
              {{ group.selectedCount === group.removableCount ? t('取消本组全选') : t('全选本组') }}
            </button>
          </div>

          <div v-if="!collapsed.has(group.id)" class="sheet-turn divide-y">
            <div
              v-for="f in group.items"
              :key="f.id"
              class="group relative flex cursor-pointer items-center justify-between gap-3 rounded-lg px-2.5 py-2.5 transition-colors duration-150"
              :class="
                drawerOpen && activeFindingId === f.id
                  ? 'bg-brand-soft'
                  : selectedIds.has(f.id) ? 'bg-brand-soft/40 hover:bg-brand-soft/70' : 'hover:bg-accent/60'
              "
              @click="emit('inspect-finding', f)"
            >
              <Motion
                v-if="drawerOpen && activeFindingId === f.id"
                layout-id="plain-finding-rail"
                :transition="MOTION_SPRING_SNAPPY"
                class="pointer-events-none absolute left-0 top-2 bottom-2 w-[3px] rounded-full bg-brand"
                aria-hidden="true"
              />
              <div class="flex min-w-0 flex-1 items-center gap-3">
                <div class="shrink-0" @click.stop>
                  <Checkbox
                    :aria-label="plainFindingTitle(f, t)"
                    :model-value="selectedIds.has(f.id)"
                    :disabled="!f.removable || readOnly"
                    @update:model-value="(v) => emit('toggle-finding', f, v)"
                  />
                </div>
                <button type="button" class="min-w-0 truncate text-left text-sm font-medium hover:underline" :title="plainFindingTitle(f, t)">
                  {{ plainFindingTitle(f, t) }}
                </button>
              </div>

              <div class="flex shrink-0 items-center gap-2">
                <Badge
                  v-if="f.likely_needs_safemode"
                  variant="destructive"
                  class="rounded-full px-2 py-0.5 text-[11px]"
                >
                  {{ t('建议安全模式') }}
                </Badge>
                <Badge
                  v-else-if="f.confidence === 'low'"
                  variant="secondary"
                  class="rounded-full px-2 py-0.5 text-[11px]"
                >
                  {{ t('低(疑似)') }}
                </Badge>
                <Badge
                  v-else
                  :variant="isSourceFinding(f) ? 'warning' : 'outline'"
                  class="rounded-full px-2 py-0.5 text-[11px] font-medium"
                >
                  {{ plainKindTag(f.kind, isSourceFinding(f), t) }}
                </Badge>
                <ChevronRight class="h-3.5 w-3.5 text-muted-foreground/45 transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-foreground" />
              </div>
            </div>
          </div>
        </section>

        <!-- Calm protected data footer banner -->
        <div
          v-if="grouped.protectedItems.length > 0"
          class="p-3"
        >
          <Tooltip :text="t('点击查看该项的命中证据与审计信息')" side="top">
            <button
              type="button"
              class="flex w-full cursor-pointer items-center justify-between gap-3 rounded-xl border border-success/25 bg-success/8 px-4 py-3 text-left text-xs transition-colors hover:bg-success/12"
              @click="inspectFirstProtected"
            >
              <div class="flex min-w-0 items-center gap-2.5 text-success">
                <Lock class="h-4 w-4 shrink-0 stroke-[1.8]" />
                <span class="font-semibold">{{ t('已自动保护') }}</span>
                <span class="truncate text-success/90">{{ t('{count} 项不可清理，点击查看首项原因', { count: grouped.protectedItems.length }) }}</span>
              </div>
              <ChevronRight class="h-3.5 w-3.5 shrink-0 text-success/75" />
            </button>
          </Tooltip>
        </div>
      </div>
    </LayoutGroup>
  </div>
</template>
