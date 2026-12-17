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
  --title-glint-max-opacity: 0;
  position: fixed;
  z-index: 1005;
  overflow: hidden;
  pointer-events: none;
  animation: title-glint-lifetime 3s linear both;
}

.title-glint-easter-egg__overlay::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 0;
  left: calc(-1 * var(--title-glint-width));
  width: var(--title-glint-width);
  transform: skewX(20deg);
  background: linear-gradient(90deg,
    transparent 0%,
    rgb(111 195 255 / 0%) 18%,
    rgb(164 218 255 / 12%) 36%,
    rgb(255 255 255 / 30%) 50%,
    rgb(255 216 236 / 12%) 64%,
    rgb(255 176 216 / 0%) 82%,
    transparent 100%);
  mix-blend-mode: screen;
  animation: title-glint-sweep 3s cubic-bezier(0.16, 1, 0.3, 1) both;
}

@supports (color: color(rec2100-pq 0.7518 0.7518 0.7518)) {
  .title-glint-easter-egg__overlay::before {
    background: linear-gradient(90deg,
      transparent 0%,
      color(rec2100-pq 0.55 0.66 0.78 / 0) 18%,
      color(rec2100-pq 0.69 0.77 0.88 / 0.4) 36%,
      color(rec2100-pq 0.7518 0.7518 0.7518 / 1) 50%,
      color(rec2100-pq 0.82 0.72 0.76 / 0.4) 64%,
      color(rec2100-pq 0.78 0.58 0.68 / 0) 82%,
      transparent 100%);
  }

  @media (dynamic-range: high) {
    .title-glint-easter-egg__overlay {
      --title-glint-max-opacity: 0.3;
    }
  }
}

@keyframes title-glint-sweep {
  0% {
    left: calc(-1 * var(--title-glint-width));
  }
  100% {
    left: calc(100% + var(--title-glint-width));
  }
}

@keyframes title-glint-lifetime {
  from { opacity: 0; }
  15%, 75% { opacity: var(--title-glint-max-opacity, 0); }
  to { opacity: 0; }
}

@keyframes title-glint-reduced {
  0%, 100% { opacity: 0; }
  20%, 80% { opacity: var(--title-glint-max-opacity, 0); }
}

@media (prefers-reduced-motion: reduce) {
  .title-glint-easter-egg__overlay::before {
    left: calc(50% - var(--title-glint-width) / 2);
    animation: none;
  }

  .title-glint-easter-egg__overlay {
    animation-name: title-glint-reduced;
    animation-duration: 1.5s;
  }
}
</style>
