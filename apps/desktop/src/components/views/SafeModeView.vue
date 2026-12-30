<script setup lang="ts">
import { AnimatePresence, Motion } from 'motion-v'
import { AlertTriangle, ArrowLeft, CheckCircle2, ChevronRight, RotateCcw, ShieldAlert } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import { t } from '@/lib/i18n'
import { MOTION_PANEL } from '@/lib/motion'
import { ARTIFACT_KIND_LABELS, type Finding } from '@/types/uproot'

defineProps<{
  deferredItems: Finding[]
  bootState: string
  safeBootArmed: boolean
  busy: boolean
  result: string | null
  showBackButton?: boolean
  showVerifyButton?: boolean
}>()

const emit = defineEmits<{
  prepare: [armBoot: boolean]
  cancel: []
  back: []
  'open-verify': []
}>()
</script>

<template>
  <Card class="mx-auto max-w-[960px] space-y-4 rounded-2xl p-6">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div class="space-y-1">
        <div v-if="showBackButton || showVerifyButton" class="mb-1 flex flex-wrap items-center gap-2">
          <Button v-if="showBackButton" variant="ghost" size="sm" class="-ml-2" @click="emit('back')">
            <ArrowLeft class="h-3.5 w-3.5 stroke-[1.6]" />
            {{ t('返回清理结果') }}
          </Button>
          <Button v-if="showVerifyButton" variant="outline" size="sm" :disabled="busy" @click="emit('open-verify')">
            <CheckCircle2 class="h-3.5 w-3.5 stroke-[1.6]" />
            <span>{{ t('去复检页面') }}</span>
            <ChevronRight class="h-3.5 w-3.5 stroke-[1.6]" />
          </Button>
        </div>
        <h2 class="text-base font-semibold text-foreground">{{ t('安全模式一次性编排（无 GUI 执行保障）') }}</h2>
        <p class="max-w-3xl text-sm text-muted-foreground">
          {{ t('Windows 最小安全模式下 WebView2 常无法启动。因此由本界面生成阶段任务，重启进入安全模式后由纯单文件') }}
          <code class="rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground">uproot-cli.exe</code>
          {{ t('执行清理，并无论成败都会强制清除') }}
          <code class="rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground">safeboot</code>
          {{ t('标志以恢复正常启动。') }}
        </p>
      </div>
      <Badge :variant="safeBootArmed ? 'warning' : 'success'">
        {{ t('当前启动配置：') }} {{ safeBootArmed ? t('已武装一次性安全模式') : t('正常启动') }}
      </Badge>
    </div>

    <!-- BitLocker safety reminder -->
    <Alert variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <div class="space-y-0.5 text-xs">
        <div class="font-medium">{{ t('BitLocker 重要提醒') }}</div>
        <div>{{ t('如果电脑开启了 BitLocker 磁盘加密，进入安全模式前请先确认手边有 48 位恢复密钥，以防系统要求解锁。') }}</div>
      </div>
    </Alert>

    <!-- Actual queued locked items -->
    <div v-if="deferredItems.length > 0" class="space-y-2">
      <div class="text-xs font-semibold text-foreground tabular-nums">
        {{ t('待交给安全模式处理的锁定项（{count} 项）', { count: deferredItems.length }) }}
      </div>
      <ScrollArea viewport-class="max-h-56" class="rounded-lg border">
        <div class="divide-y">
          <div v-for="item in deferredItems" :key="item.id" class="space-y-0.5 px-3 py-2 text-xs">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <span class="break-all font-medium text-foreground">{{ item.display_name }}</span>
              <Badge variant="outline">{{ t(ARTIFACT_KIND_LABELS[item.kind]) }}</Badge>
            </div>
            <div class="break-all font-mono text-muted-foreground selectable">{{ item.target }}</div>
          </div>
        </div>
      </ScrollArea>
    </div>
    <div v-else class="rounded-lg border border-dashed bg-muted/20 px-4 py-4 text-xs text-muted-foreground">
      {{ t('当前没有待处理的锁定项。如需取消之前写入的安全模式启动标志，仍可在下方操作。') }}
    </div>

    <div class="flex flex-wrap gap-2">
      <Button variant="outline" :disabled="busy || deferredItems.length === 0" @click="emit('prepare', false)">
        {{ t('仅生成阶段任务文件') }}
      </Button>
      <Button variant="destructive" :disabled="busy || deferredItems.length === 0" @click="emit('prepare', true)">
        <ShieldAlert class="h-4 w-4 stroke-[1.6]" />
        {{ t('写入一次性 safeboot 启动项') }}
      </Button>
      <Button variant="secondary" :disabled="busy" @click="emit('cancel')">
        <RotateCcw class="h-4 w-4 stroke-[1.6]" />
        {{ t('取消安全模式恢复正常启动') }}
      </Button>
    </div>

    <AnimatePresence>
      <Motion
        v-if="result || safeBootArmed"
        :initial="{ opacity: 0, y: 6 }"
        :animate="{ opacity: 1, y: 0 }"
        :exit="{ opacity: 0, y: -4 }"
        :transition="MOTION_PANEL"
        class="space-y-3 rounded-xl border bg-muted/35 p-4 text-xs"
      >
        <div v-if="result" class="break-all font-mono text-foreground selectable">{{ result }}</div>
        <div v-if="safeBootArmed" class="flex flex-wrap items-end justify-between gap-4 border-t pt-3 text-secondary-foreground">
          <div class="space-y-1">
            <div class="flex items-center gap-1.5 font-medium text-success">
              <CheckCircle2 class="h-3.5 w-3.5 stroke-[1.75]" />
              {{ t('写入后只需完成以下三步：') }}
            </div>
            <div>{{ t('1. 保存手头工作，关闭其他软件') }}</div>
            <div>{{ t('2. 手动重启电脑（启动后会自动执行清理并恢复正常启动）') }}</div>
            <div>{{ t('3. 回到桌面后重新打开 Uproot 点击「立即复检」') }}</div>
          </div>
          <Button v-if="showVerifyButton" size="sm" :disabled="busy" @click="emit('open-verify')">
            <CheckCircle2 class="h-3.5 w-3.5 stroke-[1.6]" />
            <span>{{ t('进入复检页面') }}</span>
            <ChevronRight class="h-3.5 w-3.5 stroke-[1.6]" />
          </Button>
        </div>
      </Motion>
    </AnimatePresence>
  </Card>
</template>
