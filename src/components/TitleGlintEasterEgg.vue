<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';

const anchor = ref<HTMLElement>();
const overlay = ref<HTMLElement>();
let appBar: HTMLElement | undefined;
let holdTimer: ReturnType<typeof setTimeout> | undefined;
let activePointer: number | undefined;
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
    const width = window.innerWidth / 8;
    const progress = 1 - (1 - elapsed) ** 3;
    const left = reduced ? (bounds.width - width) / 2 : (bounds.width + width) * progress - width;
    const level = reduced ? 1 - elapsed : Math.min(1, elapsed * 6, (1 - elapsed) * 6);
    // Use ordinary computed CSS values so older WebViews do not have to
    // interpolate registered custom properties to display the animation.
    element.style.cssText = `top:${bounds.top}px;left:${bounds.left}px;width:${bounds.width}px;height:${bounds.height}px;`
      + `--title-glint-x:${left}px;--title-glint-alpha:${0.65 * level};--title-glint-shoulder:${0.3 * level};`
      + `--title-glint-peak:${(100 + 1700 * level) / 203};--title-glint-mid:${(100 + 720 * level) / 203};`;
    element.hidden = false;
    frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
}

function cancelHold() {
  clearTimeout(holdTimer);
  holdTimer = undefined;
  activePointer = undefined;
}

function startHold(event: PointerEvent) {
  const bar = appBar;
  if (!bar || !event.isPrimary || event.button !== 0 || activePointer !== undefined) return;
  activePointer = event.pointerId;
  holdTimer = setTimeout(() => {
    holdTimer = undefined;
    playGlint(bar);
  }, 1500);
}

function endHold(event: PointerEvent) {
  if (event.pointerId === activePointer) cancelHold();
}

function moveHold(event: PointerEvent) {
  if (holdTimer === undefined || event.pointerId !== activePointer) return;

  const bounds = appBar?.getBoundingClientRect();
  if (!bounds) return cancelHold();
  if (
    (event.pointerType === 'mouse' && event.buttons !== 1) ||
    event.clientX < bounds.left || event.clientX > bounds.right ||
    event.clientY < bounds.top || event.clientY > bounds.bottom
  ) cancelHold();
}

function handleContextMenu(event: MouseEvent) {
  if (activePointer !== undefined && event.target instanceof Element &&
    !event.target.closest('a, button, input, select, textarea, [role="button"], [contenteditable]')) {
    event.preventDefault();
  }
}

function handleVisibilityChange() {
  if (document.hidden) {
    cancelHold();
    stopGlint();
  }
}

onMounted(() => {
  appBar = anchor.value?.closest<HTMLElement>('.tk-appbar') ?? undefined;
  appBar?.addEventListener('pointerdown', startHold, { capture: true, passive: true });
  appBar?.addEventListener('pointerleave', endHold);
  appBar?.addEventListener('contextmenu', handleContextMenu);
  window.addEventListener('pointerup', endHold, true);
  window.addEventListener('pointercancel', endHold, true);
  window.addEventListener('pointermove', moveHold, { capture: true, passive: true });
  window.addEventListener('blur', cancelHold);
  document.addEventListener('visibilitychange', handleVisibilityChange);
});

onBeforeUnmount(() => {
  cancelHold();
  stopGlint();
  appBar?.removeEventListener('pointerdown', startHold, true);
  appBar?.removeEventListener('pointerleave', endHold);
  appBar?.removeEventListener('contextmenu', handleContextMenu);
  window.removeEventListener('pointerup', endHold, true);
  window.removeEventListener('pointercancel', endHold, true);
  window.removeEventListener('pointermove', moveHold, true);
  window.removeEventListener('blur', cancelHold);
  document.removeEventListener('visibilitychange', handleVisibilityChange);
});
</script>

<template>
  <span ref="anchor" hidden />
  <Teleport to="body">
    <span ref="overlay" class="title-glint-easter-egg__overlay" aria-hidden="true" hidden />
  </Teleport>
</template>

<style scoped>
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
  width: 12.5vw;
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
