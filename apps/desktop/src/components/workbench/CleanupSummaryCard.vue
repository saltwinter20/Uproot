<script setup lang="ts">
import { CheckCircle2, ChevronRight, FileSearch, ShieldCheck } from 'lucide-vue-next'
import { Motion } from 'motion-v'
import { MOTION_FAST } from '@/lib/motion'
import Switch from '@/components/ui/Switch.vue'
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
  <Card class="space-y-5 rounded-2xl p-5">
    <div class="flex items-baseline justify-between gap-2" aria-live="polite">
      <h3 class="text-base font-semibold">{{ t('清理选项') }}</h3>
      <Motion :key="selectedCount" :initial="{ opacity: 0, y: 3 }" :animate="{ opacity: 1, y: 0 }" :transition="MOTION_FAST" class="text-sm font-medium text-brand tabular-nums">
        {{ t('已选 {count} 项', { count: selectedCount }) }}
      </Motion>
    </div>

    <div class="space-y-3 text-[13px] text-secondary-foreground">
      <div class="flex items-start gap-2.5">
        <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.9] text-success" />
        <span>{{ t('执行前会生成备份清单') }}</span>
      </div>
      <label class="flex cursor-pointer items-center justify-between gap-3 border-y py-3 text-[13px]">
        {{ t('优先调用软件自带卸载器') }}
        <Switch :model-value="runUninstallers" :disabled="busy" @update:model-value="emit('toggle-uninstallers')" />
      </label>
      <div class="flex items-start gap-2.5">
        <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.9] text-success" />
        <span>
          {{
            protectedCount > 0
              ? t('{count} 项受保护数据已自动跳过', { count: protectedCount })
              : t('请取消勾选不确定的项目')
          }}
        </span>
      </div>
    </div>

    <div class="space-y-2">
      <Button
        size="lg"
        class="h-11 w-full"
        :disabled="busy || selectedCount === 0"
        @click="hasPreview ? emit('open-preview') : emit('preview')"
      >
        {{ t('预览清理方案') }} <ChevronRight class="size-4" />
      </Button>
      <p class="text-center text-xs text-muted-foreground">
        {{ selectedCount ? t('预览不会删除任何内容') : t('请先勾选要清理的项目') }}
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
