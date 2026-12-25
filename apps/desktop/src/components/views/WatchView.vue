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
    <div class="flex items-center justify-between gap-4">
      <div>
        <h2 class="text-base font-semibold">{{ t('变更溯源与日志审计') }}</h2>
        <p class="mt-0.5 text-sm text-muted-foreground">
          {{ t('检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。') }}
        </p>
      </div>
      <div class="flex items-center gap-2">
        <select
          :value="sinceMinutes"
          @change="emit('update:sinceMinutes', eventNumberValue($event, sinceMinutes))"
          class="h-9 rounded-md border bg-background px-3 text-sm"
        >
          <option :value="60">{{ t('最近 1 小时') }}</option>
          <option :value="1440">{{ t('最近 24 小时') }}</option>
          <option :value="10080">{{ t('最近 7 天') }}</option>
        </select>
        <Button :disabled="busy" @click="emit('search')">
          <Activity class="h-4 w-4" />
          {{ t('检索事件') }}
        </Button>
      </div>
    </div>
    <div v-if="events.length" class="space-y-2.5">
      <div v-for="(ev, idx) in events" :key="idx" class="space-y-1.5 rounded-lg border bg-muted/30 p-3.5 text-xs">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2">
            <Badge :variant="ev.suspicious_match ? 'destructive' : 'outline'">
              {{ ev.suspicious_match ? t('可疑复活/捆绑') : t('普通记录') }}
            </Badge>
            <span class="font-mono font-medium">{{ ev.event_type }}</span>
          </div>
          <span class="text-muted-foreground">{{ ev.timestamp }}</span>
        </div>
        <div class="font-mono selectable">{{ ev.path_or_name }}</div>
        <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
        <div v-if="ev.actor_name" class="rounded bg-background/80 p-2 font-mono selectable">
          {{ t('操作进程:') }} {{ ev.actor_name }} (PID {{ ev.actor_pid }}) | {{ t('父进程:') }} {{ ev.parent_name ?? t('未知') }} | {{ t('命令行:') }} {{ ev.actor_cmdline ?? '-' }}
        </div>
      </div>
    </div>
    <div v-else class="py-10 text-center text-sm text-muted-foreground">
      {{ t('点击「检索事件」查看近期可疑桌面写入、计划任务注册或服务创建记录。') }}
    </div>
  </Card>
</template>
