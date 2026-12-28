import type { Transition } from 'motion-v'

/**
 * Calm, instrument-grade motion tokens shared across the desktop app.
 * Uses transform & opacity only; root <MotionConfig reduced-motion="user">
 * disables or simplifies transitions whenever the OS prefers reduced motion.
 */
export const MOTION_EASE: [number, number, number, number] = [0.22, 1, 0.36, 1]

export const MOTION_SPRING_SNAPPY: Transition = {
  type: 'spring',
  stiffness: 480,
  damping: 36,
  mass: 0.72,
}

export const MOTION_SPRING_GENTLE: Transition = {
  type: 'spring',
  stiffness: 340,
  damping: 32,
  mass: 0.88,
}

export const MOTION_FAST: Transition = {
  duration: 0.16,
  ease: MOTION_EASE,
}

export const MOTION_PAGE: Transition = {
  duration: 0.22,
  ease: MOTION_EASE,
}

export const MOTION_EXPAND: Transition = {
  duration: 0.22,
  ease: MOTION_EASE,
}

export const MOTION_PANEL: Transition = {
  duration: 0.2,
  ease: MOTION_EASE,
}
