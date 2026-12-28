<script setup lang="ts">
import { computed } from 'vue'
import { Motion } from 'motion-v'
import {
  AlertTriangle,
  Check,
  ChevronRight,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
} from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
import { MOTION_SPRING_GENTLE, MOTION_SPRING_SNAPPY } from '@/lib/motion'
import {
  ARTIFACT_KIND_LABELS,
  type CleanupPlan,
  type Finding,
  type RemoveReport,
  type ScanReport,
  type VerifyReport,
} from '@/types/uproot'
import type { CleanupResultGroup, RemoveSummary } from '@/types/view'

const props = defineProps<{
  removeReport: RemoveReport
  scanReport: ScanReport | null
  cleanupPlan: CleanupPlan | null
  summary: RemoveSummary
  resultGroups: CleanupResultGroup[]
  failedCount: number
  protectedCount: number
  targetName: string | null
  targetModeActive: boolean
  verifyReport: VerifyReport | null
  showDetails: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:showDetails': [value: boolean]
  'retry-failed': []
  verify: []
  'open-safemode': []
  'open-immunize': []
  'open-watch': []
  'open-verify': []
  'open-backups': []
  'restore-backup': []
  'new-task': []
}>()

const itemLookup = computed(() => {
  const map = new Map<string, Finding>()
  for (const f of props.scanReport?.findings ?? []) map.set(f.id, f)
  for (const f of props.cleanupPlan?.items ?? []) map.set(f.id, f)
  return map
})

const processedTotal = computed(() => props.summary.succeeded + props.summary.alreadyGone)
const needsActionFirst = computed(
  () => props.failedCount > 0 || props.removeReport.deferred_items.length > 0,
)

const heroHeadline = computed(() => {
  if (needsActionFirst.value) return props.summary.headline
  if (props.targetName) {
    return t('已清理 {name} 的 {count} 项残留', {
      name: props.targetName,
      count: processedTotal.value,
    })
  }
  return props.summary.headline
})

const middleStat = computed(() => {
  if (props.summary.deferred > 0) {
    return { value: String(props.summary.deferred), label: t('需安全模式'), tone: 'text-warning' }
  }
  if (props.summary.failed > 0) {
    return { value: String(props.summary.failed), label: t('失败'), tone: 'text-destructive' }
  }
  return { value: String(props.protectedCount), label: t('已保护跳过'), tone: 'text-foreground' }
})
</script>

<template>
  <Motion
    :initial="{ opacity: 0, y: 12, scale: 0.99 }"
    :animate="{ opacity: 1, y: 0, scale: 1 }"
    :transition="MOTION_SPRING_GENTLE"
    class="mx-auto flex w-full max-w-[780px] flex-col gap-6 py-4"
  >
    <!-- Hero completion card -->
    <Card class="rounded-2xl px-6 py-9 text-center">
      <div class="mx-auto flex max-w-lg flex-col items-center gap-4">
        <Motion
          :initial="{ scale: 0.65, opacity: 0 }"
          :animate="{ scale: 1, opacity: 1 }"
          :transition="MOTION_SPRING_SNAPPY"
          class="flex h-16 w-16 items-center justify-center rounded-full"
          :class="
            summary.tone === 'destructive'
              ? 'bg-destructive/12 text-destructive'
              : summary.tone === 'warning'
                ? 'bg-warning/12 text-warning'
                : 'bg-success/12 text-success'
          "
        >
          <div
            class="flex h-10 w-10 items-center justify-center rounded-full text-white"
            :class="
              summary.tone === 'destructive'
                ? 'bg-destructive'
                : summary.tone === 'warning'
                  ? 'bg-warning'
                  : 'bg-success'
            "
          >
            <AlertTriangle v-if="summary.tone === 'destructive'" class="h-5 w-5 stroke-[2.2]" />
            <ShieldAlert v-else-if="summary.tone === 'warning'" class="h-5 w-5 stroke-[2.2]" />
            <Check v-else class="h-5 w-5 stroke-[2.6]" />
          </div>
        </Motion>

        <div class="space-y-1.5">
          <h2 class="text-[22px] font-bold tracking-tight text-foreground">{{ heroHeadline }}</h2>
          <p class="text-sm text-muted-foreground">
            {{ t('本次清理前已自动生成备份，若发现误删可随时在「恢复备份」一键还原。') }}
          </p>
        </div>

        <div class="mt-2 grid w-full max-w-md grid-cols-3 divide-x divide-border pt-2">
          <div class="px-3">
            <div class="font-mono text-2xl font-bold text-foreground tabular-nums">{{ processedTotal }}</div>
            <div class="mt-0.5 text-xs text-muted-foreground">{{ t('已清理项目') }}</div>
          </div>
          <div class="px-3">
            <div class="font-mono text-2xl font-bold tabular-nums" :class="middleStat.tone">{{ middleStat.value }}</div>
            <div class="mt-0.5 text-xs text-muted-foreground">{{ middleStat.label }}</div>
          </div>
          <div class="px-3">
            <div class="font-mono text-2xl font-bold text-foreground tabular-nums">
              {{ removeReport.backup_manifest_path ? '100%' : '—' }}
            </div>
            <div class="mt-0.5 text-xs text-muted-foreground">{{ t('已自动备份') }}</div>
          </div>
        </div>
      </div>
    </Card>

    <!-- Verify banner when already verified -->
    <div
      v-if="verifyReport"
      class="flex flex-wrap items-center justify-between gap-2 rounded-xl border px-4 py-3 text-xs"
      :class="verifyReport.summary_clean ? 'border-success/30 bg-success/8 text-success' : 'border-warning/30 bg-warning/8 text-warning'"
    >
      <span>
        {{
          verifyReport.summary_clean
            ? t('复检通过：未发现残留或复活项。')
            : t('复检未完全通过：仍存在残留或新出现项。')
        }}
      </span>
      <button type="button" class="cursor-pointer font-medium underline underline-offset-2" @click="emit('open-verify')">
        {{ t('查看复检明细') }}
      </button>
    </div>

    <!-- Two clear equal next-step cards — ALWAYS includes direct Verify entry! -->
    <section class="space-y-3">
      <h3 class="px-1 text-xs font-medium text-muted-foreground">{{ t('建议的下一步') }}</h3>
      <div class="grid gap-4 sm:grid-cols-2">
        <!-- When locked items or failures exist: urgent action left, Verify right -->
        <template v-if="needsActionFirst">
          <Card class="flex flex-col justify-between gap-5 rounded-2xl border-warning/35 p-6">
            <div class="space-y-2.5">
              <div class="flex items-center justify-between gap-2">
                <AlertTriangle v-if="failedCount > 0" class="h-6 w-6 stroke-[1.7] text-destructive" />
                <ShieldAlert v-else class="h-6 w-6 stroke-[1.7] text-warning" />
                <Badge :variant="failedCount > 0 ? 'destructive' : 'warning'" class="rounded-full px-2.5 py-0.5 text-[11px] font-semibold">
                  {{ failedCount > 0 ? t('失败') : t('需重启处理') }}
                </Badge>
              </div>
              <div class="space-y-1">
                <div class="text-base font-semibold text-foreground">
                  {{
                    failedCount > 0
                      ? t('发现 {count} 项清理失败', { count: failedCount })
                      : t('还有 {count} 项被系统锁定', { count: removeReport.deferred_items.length })
                  }}
                </div>
                <p class="text-xs leading-relaxed text-muted-foreground">
                  {{
                    failedCount > 0
                      ? t('你可以一键重新勾选失败项并重试，或直接复检查看当前残留状态。')
                      : t('这些驱动或文件被占用，需重启进入安全模式后自动清理。')
                  }}
                </p>
              </div>
            </div>

            <Button
              v-if="failedCount > 0"
              variant="destructive"
              size="lg"
              class="w-full rounded-xl"
              :disabled="busy"
              @click="emit('retry-failed')"
            >
              {{ t('重试失败项 ({count})', { count: failedCount }) }}
            </Button>
            <Button
              v-else
              size="lg"
              class="w-full rounded-xl"
              @click="emit('open-safemode')"
            >
              {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
            </Button>
          </Card>

          <Card class="flex flex-col justify-between gap-5 rounded-2xl border-brand/30 p-6">
            <div class="space-y-2.5">
              <RefreshCw class="h-6 w-6 stroke-[1.7] text-brand" />
              <div class="space-y-1">
                <div class="text-base font-semibold text-foreground">{{ t('已经重启完？直接复检') }}</div>
                <p class="text-xs leading-relaxed text-muted-foreground">
                  {{ t('随时可重新扫描对比，确认驱动、服务和桌面图标是否已彻底清除。') }}
                </p>
              </div>
            </div>
            <Button
              variant="outline"
              size="lg"
              class="w-full rounded-xl border-brand/30 text-brand hover:bg-brand-soft"
              :disabled="busy"
              @click="emit('verify')"
            >
              {{ verifyReport ? t('重新复检') : t('立即复检') }}
            </Button>
          </Card>
        </template>

        <!-- Clean completion: Verify left (Recommended), Protect right -->
        <template v-else>
          <Card class="flex flex-col justify-between gap-5 rounded-2xl border-brand/30 p-6">
            <div class="space-y-2.5">
              <div class="flex items-center justify-between gap-2">
                <RefreshCw class="h-6 w-6 stroke-[1.7] text-brand" />
                <Badge variant="info" class="rounded-full px-2.5 py-0.5 text-[11px] font-semibold">
                  {{ t('推荐') }}
                </Badge>
              </div>
              <div class="space-y-1">
                <div class="text-base font-semibold text-foreground">{{ t('重启后复检一下') }}</div>
                <p class="text-xs leading-relaxed text-muted-foreground">
                  {{ t('重启后再点一次，确认后台服务和桌面图标没有恢复。') }}
                </p>
              </div>
            </div>
            <Button
              size="lg"
              class="w-full rounded-xl"
              :disabled="busy"
              @click="emit('verify')"
            >
              {{ verifyReport ? t('重新复检') : t('立即复检') }}
            </Button>
          </Card>

          <Card class="flex flex-col justify-between gap-5 rounded-2xl p-6">
            <div class="space-y-2.5">
              <ShieldCheck class="h-6 w-6 stroke-[1.7] text-secondary-foreground" />
              <div class="space-y-1">
                <div class="text-base font-semibold text-foreground">{{ t('防止它偷偷装回来') }}</div>
                <p class="text-xs leading-relaxed text-muted-foreground">
                  {{ t('开启拦截规则阻止该软件再次启动，默认先记录不误伤，随时可撤销。') }}
                </p>
              </div>
            </div>
            <Button
              variant="outline"
              size="lg"
              class="w-full rounded-xl"
              :disabled="busy"
              @click="emit('open-immunize')"
            >
              {{ t('开启防复活保护') }}
            </Button>
          </Card>
        </template>
      </div>
    </section>

    <!-- Quiet minimal footer row -->
    <div class="flex flex-wrap items-center justify-between gap-3 border-t pt-4 text-xs">
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1 font-medium text-brand hover:underline underline-offset-2"
        @click="emit('update:showDetails', !showDetails)"
      >
        <span>{{ showDetails ? t('收起明细') : t('查看本次清理明细（{count} 项）', { count: removeReport.outcomes.length }) }}</span>
        <ChevronRight
          class="h-3.5 w-3.5 stroke-[2] transition-transform duration-150"
          :class="showDetails && 'rotate-90'"
        />
      </button>

      <div class="flex flex-wrap items-center gap-3 text-muted-foreground">
        <button
          v-if="failedCount > 0 && removeReport.deferred_items.length > 0"
          type="button"
          class="cursor-pointer transition-colors hover:text-foreground"
          @click="emit('open-safemode')"
        >
          {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
        </button>
        <button
          v-if="needsActionFirst"
          type="button"
          class="cursor-pointer transition-colors hover:text-foreground"
          :disabled="busy"
          @click="emit('open-immunize')"
        >
          {{ t('开启防复活保护') }}
        </button>
        <span v-if="needsActionFirst && removeReport.backup_manifest_path" class="text-border" aria-hidden="true">·</span>
        <button
          v-if="removeReport.backup_manifest_path"
          type="button"
          class="cursor-pointer transition-colors hover:text-foreground"
          :disabled="busy"
          @click="emit('restore-backup')"
        >
          {{ t('恢复这次备份') }}
        </button>
        <span v-if="removeReport.backup_manifest_path" class="text-border" aria-hidden="true">·</span>
        <button
          type="button"
          class="cursor-pointer transition-colors hover:text-foreground"
          @click="emit('new-task')"
        >
          {{ t('清理其他软件') }}
        </button>
      </div>
    </div>

    <Collapsible :open="showDetails" @update:open="emit('update:showDetails', $event)">
      <template #trigger>
        <div class="hidden" aria-hidden="true" />
      </template>
      <Card class="overflow-hidden rounded-2xl">
        <ScrollArea viewport-class="max-h-72 p-4">
          <div class="space-y-3">
            <div v-if="removeReport.backup_manifest_path" class="break-all font-mono text-[11px] text-muted-foreground selectable">
              {{ t('备份清单:') }} {{ removeReport.backup_manifest_path }}
            </div>
            <div v-for="group in resultGroups" :key="group.status" class="space-y-1.5">
              <Badge :variant="group.variant">{{ group.label }} {{ group.outcomes.length }}</Badge>
              <div
                v-for="o in group.outcomes"
                :key="o.finding_id"
                class="space-y-0.5 rounded-lg bg-muted/40 px-3 py-2 text-xs"
              >
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate font-medium text-foreground">
                      {{ itemLookup.get(o.finding_id)?.display_name || o.target }}
                    </span>
                    <span class="shrink-0 text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
                  </div>
                  <span class="shrink-0 text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</span>
                </div>
                <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ o.target }}</div>
              </div>
            </div>
          </div>
        </ScrollArea>
      </Card>
    </Collapsible>
  </Motion>
</template>
