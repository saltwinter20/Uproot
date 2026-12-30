import type { Component } from 'vue'
import type { ActionOutcome, Finding } from '@/types/uproot'

export type NavTab = 'health' | 'scan' | 'guard' | 'backups' | 'rules'
export type WorkbenchSubView = 'main' | 'verify' | 'safemode'
export type GuardSubTab = 'policy' | 'watch'
export type EntryMode = 'target' | 'rulepack'
export type Strength = 'conservative' | 'standard' | 'thorough'
export type EffectiveStrength = Strength | 'custom'
export type FindingFilter = 'all' | 'removable' | 'protected' | 'safemode' | 'high' | 'selected'
export type PickerTab = 'shortcuts' | 'installed' | 'processes'
export type VerifyFilter = 'all' | 'removed' | 'still_present' | 'newly_appeared' | 'protected_kept' | 'unverified'

export interface NavItem {
  id: NavTab
  label: string
  icon: Component
}

export interface ConfirmDialogState {
  title: string
  message: string
  bullets?: string[]
  confirmLabel: string
  danger?: boolean
  action: () => Promise<void> | void
}

export interface FindingGroup {
  productName: string
  items: Finding[]
  removableCount: number
  protectedCount: number
  safemodeCount: number
  selectedRemovableCount: number
}

export interface CleanupResultGroup {
  status: string
  label: string
  variant: 'destructive' | 'warning' | 'success' | 'secondary' | 'outline'
  outcomes: ActionOutcome[]
}

export interface RemoveSummary {
  succeeded: number
  alreadyGone: number
  deferred: number
  failed: number
  skipped: number
  tone: 'success' | 'warning' | 'destructive'
  headline: string
}

export interface FindingStats {
  total: number
  removable: number
  protected: number
  safemode: number
  high: number
  lowRemovable: number
  selected: number
}

export interface PhaseBreakdownItem {
  phase: number
  label: string
  count: number
}

export interface VerifyStats {
  total: number
  removed: number
  stillPresent: number
  newlyAppeared: number
  protectedKept: number
  unverified: number
}

export interface SelectionSummaryResult {
  ids: string[]
  skippedLowCount: number
}
