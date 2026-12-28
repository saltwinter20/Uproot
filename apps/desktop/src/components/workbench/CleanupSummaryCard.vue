<script setup lang="ts">
import { CheckCircle2, ChevronRight, FileSearch, ShieldCheck } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Separator from '@/components/ui/Separator.vue'
import { t } from '@/lib/i18n'

defineProps<{
  selectedCount: number
  protectedCount: number
  hasPreview: boolean
  runUninstallers: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  preview: []
  'open-preview': []
  'open-audit': []
  'toggle-uninstallers': []
}>()
</script>

<template>
  <Card class="sticky top-0 space-y-5 rounded-2xl p-6">
    <div class="space-y-2">
      <div class="text-sm font-semibold text-foreground">{{ t('准备清理') }}</div>
      <div class="flex items-baseline gap-2">
        <span class="font-mono text-[40px] font-bold leading-none tracking-tight text-foreground tabular-nums">
          {{ selectedCount }}
        </span>
        <span class="text-sm text-muted-foreground">{{ t('项已勾选') }}</span>
      </div>
    </div>

    <div class="space-y-2.5 text-xs text-secondary-foreground">
      <div class="flex items-start gap-2.5">
        <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.9] text-success" />
        <span>{{ t('清理前自动生成备份，随时可还原') }}</span>
      </div>
      <button
        type="button"
        class="flex w-full cursor-pointer items-start gap-2.5 text-left transition-opacity hover:opacity-85"
        @click="emit('toggle-uninstallers')"
      >
        <CheckCircle2
          class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.9] transition-colors"
          :class="runUninstallers ? 'text-success' : 'text-muted-foreground/45'"
        />
        <span :class="!runUninstallers && 'line-through opacity-60'">
          {{ t('优先调用软件自带卸载器') }}
        </span>
      </button>
      <div class="flex items-start gap-2.5">
        <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.9] text-success" />
        <span>
          {{
            protectedCount > 0
              ? t('{count} 项受保护数据已自动跳过', { count: protectedCount })
              : t('删除过程仅处理所选软件项')
          }}
        </span>
      </div>
    </div>

    <div class="space-y-2">
      <Button
        v-if="hasPreview"
        size="lg"
        class="h-12 w-full rounded-xl text-sm font-semibold"
        :disabled="busy || selectedCount === 0"
        @click="emit('open-preview')"
      >
        {{ t('预览并开始清理') }}
      </Button>
      <Button
        v-else
        size="lg"
        class="h-12 w-full rounded-xl text-sm font-semibold"
        :disabled="busy || selectedCount === 0"
        @click="emit('preview')"
      >
        {{ t('预览并开始清理') }}
      </Button>
      <p class="text-center text-xs text-muted-foreground">
        {{ t('点击后先预览步骤，暂不修改系统') }}
      </p>
    </div>

    <Separator />

    <button
      type="button"
      class="group flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg py-0.5 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
      @click="emit('open-audit')"
    >
      <span class="inline-flex items-center gap-2">
        <FileSearch class="h-4 w-4 stroke-[1.6]" />
        <span>{{ t('查看技术路径与证据详情') }}</span>
      </span>
      <ChevronRight class="h-3.5 w-3.5 stroke-[1.8] transition-transform duration-150 group-hover:translate-x-0.5" />
    </button>
  </Card>
</template>
