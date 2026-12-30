<script setup lang="ts">
import { Activity, AppWindow, Globe, SquareArrowOutUpRight } from 'lucide-vue-next'
import type { UnifiedCandidate } from '@/lib/plainFindings'
defineProps<{ item: UnifiedCandidate; png?: string; demo: boolean }>()
</script>

<template>
  <img v-if="png" :src="'data:image/png;base64,' + png" class="object-contain" alt="" draggable="false" />
  <svg v-else-if="demo && item.sourceType === 'installed' && item.name.includes('RogueBox')" viewBox="0 0 64 64" fill="none" stroke="#191324" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
    <g v-if="item.name.includes('Notes')">
      <rect x="10" y="9" width="39" height="49" rx="5" fill="#ae8bf5"/>
      <rect x="7" y="6" width="39" height="49" rx="5" fill="#fff9ed"/>
      <path d="M14 3v8m9-8v8m9-8v8M15 21h17M15 29h10M15 37h6"/>
      <path d="M28 45l3-11 20-20q4-4 8 0t-1 8L38 42Z" fill="#cfa8ff"/><path d="M31 34l7 8-10 3Z" fill="#ffd897"/><path d="M47 18l8 7"/>
    </g>
    <g v-else>
      <path d="M21 20v-7q0-5 5-5h12q5 0 5 5v7h-6v-6H27v6Z" fill="#a179ee"/>
      <rect x="4" y="19" width="56" height="37" rx="6" fill="#bd91fb"/>
      <rect x="4" y="18" width="56" height="16" rx="5" fill="#ddc4ff"/>
      <path d="M12 29h7v10h-7zM45 29h7v10h-7z" fill="#fff9ed"/>
      <path d="M29 33h6l1 4 4-1 3 5-3 3 3 3-3 5-4-1-1 4h-6l-1-4-4 1-3-5 3-3-3-3 3-5 4 1Z" fill="#fff9ed"/><circle cx="32" cy="44" r="4" fill="#b494ff"/>
    </g>
  </svg>
  <span v-else class="grid place-items-center rounded-xl border border-input bg-brand-soft text-brand" aria-hidden="true">
    <component :is="item.sourceType === 'installed' ? AppWindow : item.sourceType === 'process' ? Activity : item.labelPath.toLowerCase().endsWith('.url') ? Globe : SquareArrowOutUpRight" class="size-3/5 stroke-[1.6]" />
  </span>
</template>
