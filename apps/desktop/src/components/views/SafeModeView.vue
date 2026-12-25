<script setup lang="ts">
import { RotateCcw, ShieldAlert } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { t } from '@/lib/i18n'

defineProps<{
  pendingCount: number
  busy: boolean
  result: string | null
}>()

const emit = defineEmits<{
  prepare: [armBoot: boolean]
  cancel: []
}>()
</script>

<template>
  <Card class="space-y-4 p-6">
    <div>
      <h2 class="text-base font-semibold">{{ t('安全模式一次性编排（无 GUI 执行保障）') }}</h2>
      <p class="mt-1 text-sm text-muted-foreground">
        {{ t('Windows 最小安全模式下 WebView2 常无法启动。因此由本界面生成阶段任务，重启进入安全模式后由纯单文件') }}
        <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli.exe</code>
        {{ t('执行清理，并无论成败都会强制清除') }}
        <code class="rounded bg-muted px-1 py-0.5 text-xs">safeboot</code>
        {{ t('标志以恢复正常启动。') }}
      </p>
    </div>
    <Alert variant="warning">
      <ShieldAlert class="mt-0.5 h-4 w-4 shrink-0" />
      <span>
        {{ t('当前待处理锁定项：') }}<strong>{{ pendingCount }}</strong>{{ t(' 项。修改启动项需要管理员权限。') }}
      </span>
    </Alert>
    <div class="flex flex-wrap gap-2">
      <Button variant="outline" :disabled="busy" @click="emit('prepare', false)">{{ t('仅生成阶段任务文件') }}</Button>
      <Button variant="destructive" :disabled="busy" @click="emit('prepare', true)">{{ t('写入一次性 safeboot 启动项') }}</Button>
      <Button variant="secondary" :disabled="busy" @click="emit('cancel')">
        <RotateCcw class="h-4 w-4" />
        {{ t('取消安全模式恢复正常启动') }}
      </Button>
    </div>
    <div v-if="result" class="rounded-lg border bg-muted/40 p-3 font-mono text-xs selectable">
      {{ result }}
    </div>
  </Card>
</template>
