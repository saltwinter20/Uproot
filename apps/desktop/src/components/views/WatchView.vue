<script setup lang="ts">
import { Activity } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { eventNumberValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { ForensicEvent } from '@/types/uproot'

defineProps<{
  sinceMinutes: number
  events: ForensicEvent[]
  busy: boolean
}>()

const emit = defineEmits<{
  'update:sinceMinutes': [value: number]
  search: []
}>()
</script>

<template>
  <Card class="space-y-4 p-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="min-w-0 flex-1 space-y-1">
        <h2 class="text-base font-semibold text-foreground">{{ t('变更溯源与日志审计') }}</h2>
        <p class="max-w-2xl text-sm text-muted-foreground">
          {{ t('检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。') }}
        </p>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        <select
          :value="sinceMinutes"
          @change="emit('update:sinceMinutes', eventNumberValue($event, sinceMinutes))"
          class="h-9 rounded-lg border border-input bg-background px-3 text-sm text-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
        >
          <option :value="60">{{ t('最近 1 小时') }}</option>
          <option :value="1440">{{ t('最近 24 小时') }}</option>
          <option :value="10080">{{ t('最近 7 天') }}</option>
        </select>
        <Button :disabled="busy" @click="emit('search')">
          <Activity class="h-4 w-4 stroke-[1.6]" />
          {{ t('检索事件') }}
        </Button>
      </div>
    </div>
    <div v-if="events.length" class="space-y-3">
      <div v-for="(ev, idx) in events" :key="idx" class="space-y-2 rounded-lg border bg-muted/30 p-4 text-xs">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2">
            <Badge :variant="ev.suspicious_match ? 'destructive' : 'outline'">
              {{ ev.suspicious_match ? t('可疑复活/捆绑') : t('普通记录') }}
            </Badge>
            <span class="font-mono font-medium text-foreground">{{ ev.event_type }}</span>
          </div>
          <span class="font-mono text-muted-foreground tabular-nums">{{ ev.timestamp }}</span>
        </div>
        <div class="font-mono text-foreground selectable">{{ ev.path_or_name }}</div>
        <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
        <div v-if="ev.actor_name" class="rounded-lg border bg-card p-3 font-mono text-secondary-foreground selectable">
          {{ t('操作进程:') }} {{ ev.actor_name }} (PID {{ ev.actor_pid }}) | {{ t('父进程:') }} {{ ev.parent_name ?? t('未知') }} | {{ t('命令行:') }} {{ ev.actor_cmdline ?? '-' }}
        </div>
      </div>
    </div>
    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-6 py-12 text-center text-sm text-muted-foreground">
      {{ t('点击「检索事件」查看近期可疑桌面写入、计划任务注册或服务创建记录。') }}
    </div>
  </Card>
</template>
