<script setup lang="ts">
import { ref } from 'vue'
import { ChevronDown, ScanSearch } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Collapsible from '@/components/ui/Collapsible.vue'
import SafeModeView from '@/components/views/SafeModeView.vue'
import { t } from '@/lib/i18n'
import type { Finding, RulePackSummary } from '@/types/uproot'

defineProps<{
  rulePacks: RulePackSummary[]
  deferredItems: Finding[]
  bootState: string
  safeBootArmed: boolean
  safeModeResult: string | null
  busy: boolean
}>()

const emit = defineEmits<{
  'scan-with-pack': []
  'prepare-safemode': [armBoot: boolean]
  'cancel-safemode': []
}>()

const expandedIds = ref<Set<string>>(new Set())

function setExpanded(id: string, open: boolean) {
  const next = new Set(expandedIds.value)
  if (open) next.add(id)
  else next.delete(id)
  expandedIds.value = next
}
</script>

<template>
  <div class="mx-auto max-w-[960px] space-y-5">
    <div class="space-y-1">
      <h2 class="text-base font-semibold text-foreground">{{ t('内置与可扩展规则包') }}</h2>
      <p class="text-xs text-muted-foreground">{{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}</p>
    </div>

    <div class="grid gap-4 md:grid-cols-2">
      <Card
        v-for="pack in rulePacks"
        :key="pack.id"
        class="space-y-4 p-5"
        :class="rulePacks.length === 1 && 'md:col-span-2'"
      >
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <div class="text-base font-semibold text-foreground">{{ pack.name }}</div>
              <Badge variant="info">{{ t('TOML 可扩展') }}</Badge>
            </div>
            <div class="font-mono text-xs text-muted-foreground tabular-nums">{{ pack.id }} · v{{ pack.version }}</div>
          </div>
          <Button size="sm" :disabled="busy" @click="emit('scan-with-pack')">
            <ScanSearch class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('用此规则包扫描') }}
          </Button>
        </div>
        <p class="max-w-3xl text-sm text-muted-foreground">{{ pack.description }}</p>

        <div class="grid grid-cols-2 gap-3 border-y py-3 sm:grid-cols-4">
          <div class="space-y-1">
            <div class="text-xs text-muted-foreground">{{ t('产品规则') }}</div>
            <div class="font-mono text-xl font-medium text-foreground tabular-nums">{{ pack.products_count }}</div>
          </div>
          <div class="space-y-1">
            <div class="text-xs text-muted-foreground">{{ t('服务规则') }}</div>
            <div class="font-mono text-xl font-medium text-foreground tabular-nums">{{ pack.services_count }}</div>
          </div>
          <div class="space-y-1">
            <div class="text-xs text-muted-foreground">{{ t('驱动规则') }}</div>
            <div class="font-mono text-xl font-medium text-foreground tabular-nums">{{ pack.drivers_count }}</div>
          </div>
          <div class="space-y-1">
            <div class="text-xs text-muted-foreground">{{ t('已配阻断指纹') }}</div>
            <div class="font-mono text-xl font-medium text-foreground tabular-nums">{{ pack.blocked_thumbprints_count }}</div>
          </div>
        </div>

        <Collapsible
          :open="expandedIds.has(pack.id)"
          @update:open="(open) => setExpanded(pack.id, open)"
        >
          <template #trigger>
            <button
              type="button"
              class="inline-flex cursor-pointer items-center gap-1.5 text-xs font-medium text-secondary-foreground transition-colors hover:text-foreground"
            >
              <span>{{ expandedIds.has(pack.id) ? t('收起规则详情') : t('展开规则与防误报清单') }}</span>
              <ChevronDown
                class="h-3.5 w-3.5 transition-transform duration-150"
                :class="expandedIds.has(pack.id) && 'rotate-180'"
              />
            </button>
          </template>
          <div class="mt-3 space-y-3 border-t pt-3 text-xs">
            <div v-if="pack.product_names?.length" class="space-y-1.5">
              <div class="font-medium text-muted-foreground">{{ t('覆盖产品') }}</div>
              <div class="flex flex-wrap gap-1.5">
                <Badge v-for="name in pack.product_names" :key="name" variant="secondary">{{ name }}</Badge>
              </div>
            </div>
            <div class="space-y-1">
              <div class="font-medium text-muted-foreground">{{ t('发布者匹配规则') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.publishers.join(' · ') }}</div>
            </div>
            <div v-if="pack.exclude_patterns?.length" class="space-y-1">
              <div class="font-medium text-success">{{ t('防误报排除（发布者）') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.exclude_patterns.join(' · ') }}</div>
            </div>
            <div v-if="pack.global_excludes?.length" class="space-y-1">
              <div class="font-medium text-success">{{ t('防误报排除（路径/关键词）') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.global_excludes.join(' · ') }}</div>
            </div>
            <div v-if="pack.services?.length" class="space-y-1">
              <div class="font-medium text-muted-foreground">{{ t('监控服务') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.services.join(', ') }}</div>
            </div>
            <div v-if="pack.drivers?.length" class="space-y-1">
              <div class="font-medium text-muted-foreground">{{ t('监控驱动') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.drivers.join(', ') }}</div>
            </div>
            <div v-if="pack.shortcut_ad_patterns?.length" class="space-y-1">
              <div class="font-medium text-muted-foreground">{{ t('推广域名特征') }}</div>
              <div class="font-mono text-secondary-foreground selectable">{{ pack.shortcut_ad_patterns.join(', ') }}</div>
            </div>
          </div>
        </Collapsible>
      </Card>
    </div>

    <!-- Safe Mode recovery & status tool always reachable even after resetting task -->
    <div class="pt-2">
      <SafeModeView
        :deferred-items="deferredItems"
        :boot-state="bootState"
        :safe-boot-armed="safeBootArmed"
        :busy="busy"
        :result="safeModeResult"
        @prepare="emit('prepare-safemode', $event)"
        @cancel="emit('cancel-safemode')"
      />
    </div>
  </div>
</template>
