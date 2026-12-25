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
  <div class="grid gap-4">
    <Card v-for="pack in rulePacks" :key="pack.id" class="space-y-3 p-5">
      <div class="flex items-center justify-between">
        <div>
          <div class="text-base font-semibold">{{ pack.name }}</div>
          <div class="font-mono text-xs text-muted-foreground">{{ pack.id }} · v{{ pack.version }}</div>
        </div>
        <Badge variant="info">{{ t('TOML 可扩展') }}</Badge>
      </div>
      <p class="text-sm text-muted-foreground">{{ pack.description }}</p>
      <div class="flex flex-wrap gap-2">
        <Badge variant="outline">{{ t('产品规则:') }} {{ pack.products_count }}</Badge>
        <Badge variant="outline">{{ t('服务:') }} {{ pack.services_count }}</Badge>
        <Badge variant="outline">{{ t('驱动:') }} {{ pack.drivers_count }}</Badge>
        <Badge variant="outline">{{ t('已配阻断指纹:') }} {{ pack.blocked_thumbprints_count }}</Badge>
      </div>
      <div class="text-xs text-muted-foreground">
        {{ t('发布者匹配规则:') }} <span class="font-mono">{{ pack.publishers.join(' · ') }}</span>
      </div>
    </Card>
  </div>
</template>
