<script setup lang="ts">
import Badge from '@/components/ui/Badge.vue'
import Card from '@/components/ui/Card.vue'
import { t } from '@/lib/i18n'
import type { RulePackSummary } from '@/types/uproot'

defineProps<{
  rulePacks: RulePackSummary[]
}>()
</script>

<template>
  <div class="grid gap-4 md:grid-cols-2">
    <Card
      v-for="pack in rulePacks"
      :key="pack.id"
      class="space-y-4 p-5"
      :class="rulePacks.length === 1 && 'md:col-span-2'"
    >
      <div class="flex items-start justify-between gap-3">
        <div class="min-w-0 space-y-1">
          <div class="text-base font-semibold text-foreground">{{ pack.name }}</div>
          <div class="font-mono text-xs text-muted-foreground tabular-nums">{{ pack.id }} · v{{ pack.version }}</div>
        </div>
        <Badge variant="info">{{ t('TOML 可扩展') }}</Badge>
      </div>
      <p class="max-w-3xl text-sm text-muted-foreground">{{ pack.description }}</p>

      <!-- Structured hairline metric row instead of outline pill spam -->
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

      <div class="space-y-1 text-xs">
        <div class="text-muted-foreground">{{ t('发布者匹配规则') }}</div>
        <div class="font-mono text-secondary-foreground selectable">{{ pack.publishers.join(' · ') }}</div>
      </div>
    </Card>
  </div>
</template>
