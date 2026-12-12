import { ref, watch } from 'vue';
import { getSetting } from './settingsStore';

export const DEFAULT_GLASS_BLUR = 1;
export const DEFAULT_GLASS_TINT = 1;
export const GLASS_STRENGTH_MIN = 0;
export const GLASS_STRENGTH_MAX = 3;
export const GLASS_STRENGTH_STEP = 0.001;

function strength(value: number | null, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value)
    ? Math.min(GLASS_STRENGTH_MAX, Math.max(GLASS_STRENGTH_MIN, value))
    : fallback;
}

export const glassBlur = ref(strength(getSetting('glassBlur'), DEFAULT_GLASS_BLUR));
export const glassTint = ref(strength(getSetting('glassTint'), DEFAULT_GLASS_TINT));

function applyGlassSettings() {
  const root = document.documentElement;
  root.style.setProperty('--glass-blur-strength', String(glassBlur.value));
  root.style.setProperty('--glass-tint-strength', String(glassTint.value));
}

watch([glassBlur, glassTint], applyGlassSettings, { immediate: true });
