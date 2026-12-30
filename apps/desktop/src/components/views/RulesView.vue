<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { BookOpen, Boxes, Cog, Cpu, CalendarClock, Globe, Search, ShieldCheck, ScanSearch, Fingerprint, Bookmark, Building } from 'lucide-vue-next'
import Mole from '@/components/ui/Mole.vue'
import Select from '@/components/ui/Select.vue'
import Button from '@/components/ui/Button.vue'
import SafeModeView from '@/components/views/SafeModeView.vue'
import { t } from '@/lib/i18n'
import type { Finding, RulePackSummary } from '@/types/uproot'

const props = defineProps<{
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

const packId = ref('')
const pack = computed(() => props.rulePacks.find(p => p.id === packId.value) ?? props.rulePacks[0])
const showSafe = ref(false)
watch(() => props.safeBootArmed || props.deferredItems.length > 0 || !!props.safeModeResult, active => {
  if (active) showSafe.value = true
}, { immediate: true })
const query = ref('')
const topic = ref(6)
const chapters = computed(() => {
  const p = pack.value
  if (!p) return []
  return [
    { name: t('产品规则'), icon: Boxes, items: p.product_names, count: p.products_count },
    { name: t('服务规则'), icon: Cog, items: p.services, count: p.services_count },
    { name: t('驱动规则'), icon: Cpu, items: p.drivers, count: p.drivers_count },
    { name: t('发布者'), icon: Building, items: p.publishers },
    { name: t('计划任务'), icon: CalendarClock, items: p.task_patterns },
    { name: t('推广域名特征'), icon: Globe, items: p.shortcut_ad_patterns },
    { name: t('防误报排除'), icon: ShieldCheck, items: [...(p.exclude_patterns ?? []), ...(p.global_excludes ?? [])] },
    { name: t('已配阻断指纹'), icon: Fingerprint, count: p.blocked_thumbprints_count },
  ]
})
const chapter = computed(() => chapters.value[topic.value])
watch([pack, topic], () => { query.value = '' })
const sections = computed(() => (topic.value === 6
  ? [{ name: t('规则包排除'), items: pack.value?.exclude_patterns }, { name: t('全局排除'), items: pack.value?.global_excludes }]
  : [{ name: '', items: chapter.value?.items }])
  .map(section => ({ ...section, items: section.items?.filter(item => item.toLowerCase().includes(query.value.trim().toLowerCase())) }))
  .filter(section => section.items?.length))
</script>

<template>
  <section class="mx-auto max-w-[1140px]">
    <header class="desk-heading flex-wrap">
      <BookOpen class="size-6" /><h1>{{ t('高级规则') }}</h1>
      <Select v-if="pack" v-model="packId" :placeholder="pack.name" trigger-class="w-52" :options="rulePacks.map(p => ({ label:p.name, value:p.id }))" />
      <span v-if="pack" class="font-mono text-xs">v{{ pack.version }}</span>
      <Button class="ml-auto" variant="outline" @click="showSafe = !showSafe">{{ showSafe ? t('返回规则手册') : t('安全模式') }}</Button>
      <Button :disabled="busy || !pack" @click="emit('scan-with-pack')"><ScanSearch class="size-4" />{{ rulePacks.length > 1 ? t('扫描全部规则包') : t('只读扫描') }}</Button>
    </header>
      <SafeModeView v-if="showSafe"
        :deferred-items="deferredItems"
        :boot-state="bootState"
        :safe-boot-armed="safeBootArmed"
        :busy="busy"
        :result="safeModeResult"
        @prepare="emit('prepare-safemode', $event)"
        @cancel="emit('cancel-safemode')"
      />
    <div v-else-if="pack && chapter" class="manual">
      <aside>
        <h2>{{ t('匹配哪些内容') }}</h2>
        <button v-for="(ch,i) in chapters" :key="i" :aria-pressed="topic === i" @click="topic = i">
          <component :is="ch.icon" class="size-4" />{{ ch.name }}<i />{{ ch.count ?? ch.items?.length ?? 0 }}
          <Bookmark v-if="topic === i" class="absolute -left-4 size-5 -rotate-90 fill-current" />
        </button>
        <div class="mt-auto flex items-end gap-2 pt-3">
          <Mole pose="book" class="w-[clamp(68px,11vh,116px)]" />
          <p class="min-w-0 pb-1 text-xs leading-5 [overflow-wrap:anywhere] text-muted-foreground">{{ pack.description }}</p>
        </div>
      </aside>
      <div class="spine"><i v-for="i in 6" :key="i" /></div>
      <article>
        <div :key="pack.id + topic" class="sheet-turn flex min-h-0 flex-1 flex-col">
          <h2>{{ chapter.name }}</h2>
          <label v-if="chapter.items?.length" class="my-3 flex items-center gap-2 rounded-lg border border-input px-3 py-2">
            <Search class="size-4" /><input v-model="query" type="search" class="min-w-0 flex-1 outline-none" :placeholder="t('搜索本页规则')" />
          </label>
          <div class="selectable min-h-0 overflow-auto pr-2">
            <div v-for="section in sections" :key="section.name">
              <h3 v-if="section.name" class="mt-3 font-bold text-brand">{{ section.name }}</h3>
              <div v-for="(item,i) in section.items" :key="i" class="break-all border-b py-2 font-mono">{{ item }}</div>
            </div>
            <p v-if="!sections.length" class="mt-5 text-muted-foreground">{{ query ? t('没有匹配的规则') : chapter.count ? t('仅提供数量：{count}', { count: chapter.count }) : t('本章暂无规则') }}</p>
          </div>
        </div>
        <p v-if="topic === 6 && pack.id === 'qihoo-360'" class="mt-2 shrink-0 border-t pt-3 text-xs">{{ t('名称中带有 360，不代表属于该软件。') }}</p>
      </article>
      <nav>
        <button v-for="(ch,i) in chapters" :key="i" :title="ch.name" :aria-label="ch.name" :aria-pressed="topic === i" @click="topic = i"><component :is="ch.icon" class="size-4" /></button>
      </nav>
    </div>
    <p v-else>{{ t('未加载规则包') }}</p>
  </section>
</template>

<style scoped>
.manual { display:grid; grid-template-columns:39% 61%; position:relative; margin:26px 42px 14px 6px; border-radius:14px; border:2px solid; box-shadow:0 4px var(--card),0 6px,0 8px #8860dd,0 10px; background:var(--card); font-size:13px; height:clamp(450px,calc(100cqh - 157px),740px) }
aside,article { padding:clamp(16px,3vh,36px) clamp(26px,3vw,44px); display:flex; flex-direction:column; overflow:auto; border-radius:12px }
aside { box-shadow:inset -16px 0 18px -17px #4c326961 }
article { box-shadow:inset 16px 0 18px -17px #4c326961 }
h2 { font-size:17px; border-bottom:1.5px solid; padding-bottom:9px; margin-bottom:6px; font-weight:700 }
button { position:relative; display:flex; gap:10px; align-items:center; cursor:pointer; padding:clamp(7px,1.25vh,12px) 10px; border-radius:6px; transition:.16s }
button:hover { background:var(--chart) }
button[aria-pressed=true] { font-weight:700; color:var(--brand); background:var(--brand-soft) }
aside i { flex:1; border-bottom:2px dotted var(--paper-rule) }
.spine { position:absolute; left:39%; top:0; height:100%; border-left:1px solid var(--paper-rule); display:flex; flex-direction:column; justify-content:space-around; z-index:1 }
.spine i { width:34px; height:10px; margin-left:-17px; border:1.5px solid #21192b; border-radius:10px; background:linear-gradient(#aca5ba,white,#958ba8); box-shadow:0 2px #372f55 }
nav { position:absolute; left:100%; top:5%; display:grid; gap:4px }
nav button { background:var(--background); border:1.5px solid var(--foreground); border-radius:0 8px 8px 0; padding:clamp(9px,1.65vh,17px) 8px }
nav button[aria-pressed=true] { padding-right:14px }
</style>
