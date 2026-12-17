<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';

const isPlaying = ref(false);
const animationKey = ref(0);
const overlayStyle = ref<Record<string, string>>({});
let holdTimer: ReturnType<typeof setTimeout> | undefined;
let activePointer: number | undefined;
let activeTitle: HTMLElement | undefined;

function updateOverlayBounds() {
  const appBar = activeTitle?.closest<HTMLElement>('.tk-appbar');
  if (!appBar) return;

  const bounds = appBar.getBoundingClientRect();
  overlayStyle.value = {
    top: `${bounds.top}px`,
    left: `${bounds.left}px`,
    width: `${bounds.width}px`,
    height: `${bounds.height}px`,
  };
}

function cancelHold() {
  clearTimeout(holdTimer);
  holdTimer = undefined;
  activePointer = undefined;
}

function startHold(event: PointerEvent) {
  if (!event.isPrimary || event.button !== 0 || activePointer !== undefined) return;

  activePointer = event.pointerId;
  const title = event.currentTarget as HTMLElement;
  holdTimer = setTimeout(() => {
    holdTimer = undefined;
    activeTitle = title;
    updateOverlayBounds();
    animationKey.value += 1;
    isPlaying.value = true;
  }, 1500);
}

function endHold(event: PointerEvent) {
  if (event.pointerId === activePointer) cancelHold();
}

function moveHold(event: PointerEvent) {
  if (event.pointerId !== activePointer) return;

  // Touch pointers may retain implicit capture after leaving the title.
  const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
  if (
    event.clientX < bounds.left || event.clientX > bounds.right ||
    event.clientY < bounds.top || event.clientY > bounds.bottom
  ) cancelHold();
}

function handleVisibilityChange() {
  if (document.hidden) cancelHold();
}

onMounted(() => {
  window.addEventListener('pointerup', endHold);
  window.addEventListener('pointercancel', endHold);
  window.addEventListener('blur', cancelHold);
  window.addEventListener('resize', updateOverlayBounds, { passive: true });
  document.addEventListener('visibilitychange', handleVisibilityChange);
});

onBeforeUnmount(() => {
  cancelHold();
  window.removeEventListener('pointerup', endHold);
  window.removeEventListener('pointercancel', endHold);
  window.removeEventListener('blur', cancelHold);
  window.removeEventListener('resize', updateOverlayBounds);
  document.removeEventListener('visibilitychange', handleVisibilityChange);
});
</script>

<template>
  <span
    class="title-glint-easter-egg"
    @pointerdown="startHold"
    @pointermove="moveHold"
    @pointerup="endHold"
    @pointercancel="endHold"
    @pointerleave="endHold"
    @contextmenu.prevent
    @selectstart.prevent>
    <slot />
  </span>
  <Teleport to="body">
    <span
      v-if="isPlaying"
      :key="animationKey"
      class="title-glint-easter-egg__overlay"
      :style="overlayStyle"
      aria-hidden="true"
      @animationend="isPlaying = false" />
  </Teleport>
</template>

<style scoped>
@property --title-glint-progress {
  syntax: '<number>';
  inherits: true;
  initial-value: 0;
}

.title-glint-easter-egg {
  display: inline-flex;
  align-items: center;
  vertical-align: middle;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
  touch-action: manipulation;
}

.title-glint-easter-egg__overlay {
  --title-glint-width: 10vw;
  --title-glint-progress: 0;
  --title-glint-level: min(
    calc(var(--title-glint-progress) * 2),
    calc((1 - var(--title-glint-progress)) * 2)
  );
  position: fixed;
  z-index: 1005;
  overflow: hidden;
  pointer-events: none;
  animation: title-glint-sweep 3s cubic-bezier(0.16, 1, 0.3, 1) both;
}

.title-glint-easter-egg__overlay::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 0;
  left: calc((100% + var(--title-glint-width)) * var(--title-glint-progress) - var(--title-glint-width));
  width: var(--title-glint-width);
  transform: skewX(20deg);
  background: linear-gradient(90deg,
    transparent 0%,
    rgb(255 255 255 / calc(12% * var(--title-glint-level))) 36%,
    rgb(255 255 255 / calc(30% * var(--title-glint-level))) 50%,
    rgb(255 255 255 / calc(12% * var(--title-glint-level))) 64%,
    transparent 100%);
  mix-blend-mode: screen;
}

@media (dynamic-range: high) {
  @supports (color: color(srgb-linear 2 2 2)) {
    .title-glint-easter-egg__overlay::before {
      background: linear-gradient(90deg,
        transparent 0%,
        color(srgb-linear
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          / calc(0.12 * var(--title-glint-level))) 36%,
        color(srgb-linear
          calc(0.492611 + 4.433497 * var(--title-glint-level))
          calc(0.492611 + 4.433497 * var(--title-glint-level))
          calc(0.492611 + 4.433497 * var(--title-glint-level))
          / calc(0.3 * var(--title-glint-level))) 50%,
        color(srgb-linear
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          calc(0.492611 + 4.433497 * var(--title-glint-level) * 0.4)
          / calc(0.12 * var(--title-glint-level))) 64%,
        transparent 100%);
    }

  }

  @supports (dynamic-range-limit: no-limit) {
    .title-glint-easter-egg__overlay::before {
      dynamic-range-limit: no-limit;
    }
  }
}

@keyframes title-glint-sweep {
  from { --title-glint-progress: 0; }
  to { --title-glint-progress: 1; }
}

@keyframes title-glint-reduced {
  from { --title-glint-progress: 0.5; }
  to { --title-glint-progress: 0; }
}

@media (prefers-reduced-motion: reduce) {
  .title-glint-easter-egg__overlay::before {
    left: calc(50% - var(--title-glint-width) / 2);
  }

  .title-glint-easter-egg__overlay {
    animation: title-glint-reduced 1.5s linear both;
  }
}
</style>
