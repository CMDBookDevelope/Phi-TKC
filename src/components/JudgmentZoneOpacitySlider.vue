<template>
  <div class="v-slider jz-opacity-slider" :class="{ 'is-dragging': activeThumb !== null }">
    <div class="jz-opacity-header">
      <span class="jz-opacity-title">{{ label }}</span>
      <span class="jz-opacity-readout">{{ minLabel }} {{ minValue }}% · {{ maxLabel }} {{ maxValue }}%</span>
    </div>
    <div
      ref="trackRef"
      class="jz-opacity-track-wrap"
      @pointerdown="onTrackPointerDown"
      @pointermove="onPointerMove"
      @pointerup="endDrag"
      @pointercancel="endDrag"
    >
      <div class="jz-opacity-track">
        <div class="jz-opacity-fill" :style="{ left: `${minValue}%`, width: `${maxValue - minValue}%` }" />
      </div>

      <div
        role="slider"
        tabindex="0"
        class="jz-opacity-thumb"
        :class="{ 'is-active': activeThumb === 'min' }"
        :style="{ left: `${minValue}%` }"
        :aria-label="`${label} - ${minLabel}`"
        :aria-valuemin="0"
        :aria-valuemax="100"
        :aria-valuenow="minValue"
        :aria-valuetext="`${minLabel} ${minValue}%`"
        @pointerdown="onThumbPointerDown('min', $event)"
        @pointermove="onPointerMove"
        @pointerup="endDrag"
        @pointercancel="endDrag"
        @keydown="onThumbKeydown('min', $event)"
      >
        <span class="jz-opacity-badge" :style="{ transform: minBadgeTransform }">{{ minLabel }} {{ minValue }}</span>
      </div>

      <div
        role="slider"
        tabindex="0"
        class="jz-opacity-thumb"
        :class="{ 'is-active': activeThumb === 'max' }"
        :style="{ left: `${maxValue}%` }"
        :aria-label="`${label} - ${maxLabel}`"
        :aria-valuemin="0"
        :aria-valuemax="100"
        :aria-valuenow="maxValue"
        :aria-valuetext="`${maxLabel} ${maxValue}%`"
        @pointerdown="onThumbPointerDown('max', $event)"
        @pointermove="onPointerMove"
        @pointerup="endDrag"
        @pointercancel="endDrag"
        @keydown="onThumbKeydown('max', $event)"
      >
        <span class="jz-opacity-badge" :style="{ transform: maxBadgeTransform }">{{ maxLabel }} {{ maxValue }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import {
  JUDGMENT_ZONE_OPACITY_MAX,
  JUDGMENT_ZONE_OPACITY_MIN,
  resolveJudgmentZoneOpacityRange,
} from '@/judgmentZoneConfig';

const props = defineProps<{
  minValue: number;
  maxValue: number;
  label: string;
  minLabel: string;
  maxLabel: string;
}>();

const emit = defineEmits<{
  'update:minValue': [value: number];
  'update:maxValue': [value: number];
}>();

const trackRef = ref<HTMLElement | null>(null);
const activeThumb = ref<'min' | 'max' | null>(null);
let activePointerId: number | null = null;

const minBadgeTransform = computed(() => {
  const gap = props.maxValue - props.minValue;
  if (props.minValue <= 10) return 'translateX(0%)';
  if (gap < 24) return 'translateX(-85%)';
  return 'translateX(-50%)';
});

const maxBadgeTransform = computed(() => {
  const gap = props.maxValue - props.minValue;
  if (props.maxValue >= 90) return 'translateX(-100%)';
  if (gap < 24) return 'translateX(-15%)';
  return 'translateX(-50%)';
});

function valueFromClientX(clientX: number): number {
  const rect = trackRef.value?.getBoundingClientRect();
  if (!rect || rect.width <= 0) return JUDGMENT_ZONE_OPACITY_MIN;
  const ratio = (clientX - rect.left) / rect.width;
  return JUDGMENT_ZONE_OPACITY_MIN + ratio * (JUDGMENT_ZONE_OPACITY_MAX - JUDGMENT_ZONE_OPACITY_MIN);
}

function applyThumb(thumb: 'min' | 'max', rawValue: number) {
  const [nextMin, nextMax] = resolveJudgmentZoneOpacityRange(
    [props.minValue, props.maxValue],
    rawValue,
    thumb,
  );
  if (nextMin !== props.minValue) emit('update:minValue', nextMin);
  if (nextMax !== props.maxValue) emit('update:maxValue', nextMax);
}

function onThumbPointerDown(thumb: 'min' | 'max', event: PointerEvent) {
  if (event.button !== 0 && event.pointerType === 'mouse') return;
  event.stopPropagation();
  event.preventDefault();
  activeThumb.value = thumb;
  activePointerId = event.pointerId;
  const el = event.currentTarget as HTMLElement | null;
  el?.focus();
  el?.setPointerCapture?.(event.pointerId);
  applyThumb(thumb, valueFromClientX(event.clientX));
}

function onTrackPointerDown(event: PointerEvent) {
  if (event.button !== 0 && event.pointerType === 'mouse') return;
  event.preventDefault();
  const raw = valueFromClientX(event.clientX);
  const distMin = Math.abs(raw - props.minValue);
  const distMax = Math.abs(raw - props.maxValue);
  const chosen: 'min' | 'max' =
    raw < props.minValue ? 'min'
      : raw > props.maxValue ? 'max'
        : distMin <= distMax ? 'min' : 'max';
  activeThumb.value = chosen;
  activePointerId = event.pointerId;
  trackRef.value?.setPointerCapture?.(event.pointerId);
  applyThumb(chosen, raw);
}

function onPointerMove(event: PointerEvent) {
  if (activeThumb.value === null || (activePointerId !== null && event.pointerId !== activePointerId)) return;
  applyThumb(activeThumb.value, valueFromClientX(event.clientX));
}

function endDrag(event: PointerEvent) {
  if (activePointerId !== null && event.pointerId !== activePointerId) return;
  activeThumb.value = null;
  activePointerId = null;
}

function onThumbKeydown(thumb: 'min' | 'max', event: KeyboardEvent) {
  const current = thumb === 'min' ? props.minValue : props.maxValue;
  let next: number | null = null;
  switch (event.key) {
    case 'ArrowLeft':
    case 'ArrowDown':
      next = current - 1;
      break;
    case 'ArrowRight':
    case 'ArrowUp':
      next = current + 1;
      break;
    case 'PageDown':
      next = current - 10;
      break;
    case 'PageUp':
      next = current + 10;
      break;
    case 'Home':
      next = JUDGMENT_ZONE_OPACITY_MIN;
      break;
    case 'End':
      next = JUDGMENT_ZONE_OPACITY_MAX;
      break;
    default:
      return;
  }
  event.preventDefault();
  applyThumb(thumb, next);
}
</script>

<style scoped>
.jz-opacity-slider {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
  user-select: none;
  -webkit-user-select: none;
}
.jz-opacity-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 13px;
}
.jz-opacity-title {
  color: rgba(var(--main-color-rgb), 0.75);
}
.jz-opacity-readout {
  font-size: 12px;
  font-weight: 600;
  color: var(--main-color);
  font-family: 'Consolas', monospace;
}
.jz-opacity-track-wrap {
  position: relative;
  height: 44px;
  padding-top: 22px;
  margin-inline: 10px;
  cursor: pointer;
  touch-action: none;
}
.jz-opacity-track {
  position: relative;
  height: 5px;
  border-radius: 999px;
  background: rgba(var(--main-color-rgb), 0.2);
}
.jz-opacity-fill {
  position: absolute;
  top: 0;
  bottom: 0;
  border-radius: 999px;
  background: rgb(var(--v-theme-primary));
}
.jz-opacity-thumb {
  position: absolute;
  top: 24.5px;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: rgb(var(--v-theme-primary));
  border: 2px solid rgba(var(--bg-color-rgb), 0.95);
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.35);
  transform: translate(-50%, -50%);
  cursor: grab;
  transition: box-shadow 0.15s ease, transform 0.15s ease;
}
.jz-opacity-thumb:hover,
.jz-opacity-thumb:focus-visible {
  box-shadow: 0 0 0 6px rgba(var(--v-theme-primary), 0.22);
  outline: none;
}
.jz-opacity-thumb.is-active {
  cursor: grabbing;
  transform: translate(-50%, -50%) scale(1.12);
  box-shadow: 0 0 0 8px rgba(var(--v-theme-primary), 0.28);
  z-index: 2;
}
.jz-opacity-badge {
  position: absolute;
  bottom: 22px;
  left: 50%;
  padding: 2px 6px;
  border-radius: 6px;
  background: rgba(var(--main-color-rgb), 0.14);
  color: var(--main-color);
  font-size: 11px;
  font-weight: 600;
  line-height: 1.25;
  white-space: nowrap;
  pointer-events: none;
  transition: transform 0.12s ease;
}
.jz-opacity-thumb.is-active .jz-opacity-badge {
  background: rgb(var(--v-theme-primary));
  color: rgb(var(--v-theme-on-primary));
}
</style>
