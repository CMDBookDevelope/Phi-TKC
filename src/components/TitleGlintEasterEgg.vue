<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useAttrs } from 'vue';

defineOptions({ inheritAttrs: false });

const attrs = useAttrs();
const overlay = ref<HTMLElement>();
let holdTimer: ReturnType<typeof setTimeout> | undefined;
let activePointer: number | undefined;
let activeBar: HTMLElement | undefined;
let frame = 0;

function stopGlint() {
  cancelAnimationFrame(frame);
  frame = 0;
  if (overlay.value) overlay.value.hidden = true;
}

function playGlint(bar: HTMLElement) {
  stopGlint();
  const element = overlay.value;
  if (!element) return;
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const duration = reduced ? 1500 : 3000;
  const start = performance.now();
  const tick = (now: number) => {
    const elapsed = Math.min(1, (now - start) / duration);
    if (elapsed === 1 || !bar.isConnected) return stopGlint();
    const bounds = bar.getBoundingClientRect();
    const width = window.innerWidth * 0.1;
    const progress = 1 - (1 - elapsed) ** 3;
    const left = reduced ? (bounds.width - width) / 2 : (bounds.width + width) * progress - width;
    const level = reduced ? 1 - elapsed : Math.min(1, elapsed * 6, (1 - elapsed) * 6);
    // Use ordinary computed CSS values so older WebViews do not have to
    // interpolate registered custom properties to display the animation.
    element.style.cssText = `top:${bounds.top}px;left:${bounds.left}px;width:${bounds.width}px;height:${bounds.height}px;`
      + `--title-glint-x:${left}px;--title-glint-alpha:${0.3 * level};--title-glint-shoulder:${0.12 * level};`
      + `--title-glint-peak:${(100 + 900 * level) / 203};--title-glint-mid:${(100 + 360 * level) / 203};`;
    element.hidden = false;
    frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
}

function cancelHold() {
  clearTimeout(holdTimer);
  holdTimer = undefined;
  activePointer = undefined;
  activeBar = undefined;
}

function startHold(event: PointerEvent) {
  if (!event.isPrimary || (event.pointerType === 'mouse' && event.button !== 0) || activePointer !== undefined) return;

  const bar = (event.currentTarget as HTMLElement).closest<HTMLElement>('.tk-appbar');
  if (!bar) return;
  activePointer = event.pointerId;
  activeBar = bar;
  holdTimer = setTimeout(() => {
    holdTimer = undefined;
    playGlint(bar);
  }, 1500);
}

function endHold(event: PointerEvent) {
  if (event.pointerId === activePointer) cancelHold();
}

function moveHold(event: PointerEvent) {
  if (event.pointerId !== activePointer) return;

  // Keep the hold active across the title slot, but cancel when the pointer
  // leaves the app bar. Touch pointers may retain implicit capture after that.
  const bounds = activeBar?.getBoundingClientRect();
  if (!bounds) return cancelHold();
  if (
    event.clientX < bounds.left || event.clientX > bounds.right ||
    event.clientY < bounds.top || event.clientY > bounds.bottom
  ) cancelHold();
}

function handleVisibilityChange() {
  if (document.hidden) {
    cancelHold();
    stopGlint();
  }
}

onMounted(() => {
  window.addEventListener('pointerup', endHold);
  window.addEventListener('pointercancel', endHold);
  window.addEventListener('pointermove', moveHold);
  window.addEventListener('blur', cancelHold);
  document.addEventListener('visibilitychange', handleVisibilityChange);
});

onBeforeUnmount(() => {
  cancelHold();
  stopGlint();
  window.removeEventListener('pointerup', endHold);
  window.removeEventListener('pointercancel', endHold);
  window.removeEventListener('pointermove', moveHold);
  window.removeEventListener('blur', cancelHold);
  document.removeEventListener('visibilitychange', handleVisibilityChange);
});
</script>

<template>
  <span
    v-bind="attrs"
    class="title-glint-easter-egg"
    @pointerdown="startHold"
    @pointerup="endHold"
    @pointercancel="endHold"
    @contextmenu.prevent
    @selectstart.prevent>
    <slot />
  </span>
  <Teleport to="body">
    <span ref="overlay" class="title-glint-easter-egg__overlay" aria-hidden="true" hidden />
  </Teleport>
</template>

<style scoped>
.title-glint-easter-egg {
  display: inline-flex;
  align-items: center;
  vertical-align: middle;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
  touch-action: none;
}

.title-glint-easter-egg__overlay {
  position: fixed;
  z-index: 1005;
  overflow: hidden;
  border-radius: 0 0 16px 16px;
  pointer-events: none;
}

.title-glint-easter-egg__overlay::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 0;
  left: var(--title-glint-x);
  width: 10vw;
  transform: skewX(20deg);
  background: linear-gradient(90deg,
    transparent 0%,
    rgba(255, 255, 255, var(--title-glint-shoulder)) 36%,
    rgba(255, 255, 255, var(--title-glint-alpha)) 50%,
    rgba(255, 255, 255, var(--title-glint-shoulder)) 64%,
    transparent 100%);
}

@media (dynamic-range: high) {
  @supports (color: color(srgb-linear 2 2 2)) {
    .title-glint-easter-egg__overlay::before {
      background: linear-gradient(90deg,
        transparent 0%,
        color(srgb-linear var(--title-glint-mid) var(--title-glint-mid) var(--title-glint-mid) / var(--title-glint-shoulder)) 36%,
        color(srgb-linear var(--title-glint-peak) var(--title-glint-peak) var(--title-glint-peak) / var(--title-glint-alpha)) 50%,
        color(srgb-linear var(--title-glint-mid) var(--title-glint-mid) var(--title-glint-mid) / var(--title-glint-shoulder)) 64%,
        transparent 100%);
      dynamic-range-limit: no-limit;
    }
  }
}
</style>
