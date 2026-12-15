<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';

const isPlaying = ref(false);
const animationKey = ref(0);
let holdTimer: ReturnType<typeof setTimeout> | undefined;
let activePointer: number | undefined;

function cancelHold() {
  clearTimeout(holdTimer);
  holdTimer = undefined;
  activePointer = undefined;
}

function startHold(event: PointerEvent) {
  if (!event.isPrimary || event.button !== 0 || activePointer !== undefined) return;

  activePointer = event.pointerId;
  holdTimer = setTimeout(() => {
    holdTimer = undefined;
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
  document.addEventListener('visibilitychange', handleVisibilityChange);
});

onBeforeUnmount(() => {
  cancelHold();
  window.removeEventListener('pointerup', endHold);
  window.removeEventListener('pointercancel', endHold);
  window.removeEventListener('blur', cancelHold);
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
    <span
      v-if="isPlaying"
      :key="animationKey"
      class="title-glint-easter-egg__band"
      aria-hidden="true"
      @animationend="isPlaying = false" />
  </span>
</template>

<style scoped>
.title-glint-easter-egg {
  --title-glint-width: 10vw;
  position: relative;
  display: inline-flex;
  align-items: center;
  overflow: hidden;
  vertical-align: middle;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
  touch-action: manipulation;
}

.title-glint-easter-egg__band {
  position: absolute;
  top: -50%;
  bottom: -50%;
  left: calc(-1 * var(--title-glint-width));
  width: var(--title-glint-width);
  pointer-events: none;
  opacity: 0;
  transform: skewX(20deg);
  background: linear-gradient(
    90deg,
    transparent 0%,
    rgb(107 190 255 / 30%) 18%,
    rgb(185 226 255 / 75%) 37%,
    white 50%,
    rgb(255 231 210 / 80%) 63%,
    rgb(255 184 221 / 30%) 82%,
    transparent 100%
  );
  mix-blend-mode: screen;
  animation: title-glint-sweep 3s cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes title-glint-sweep {
  0% {
    left: calc(-1 * var(--title-glint-width));
    opacity: 0;
  }
  15%, 75% { opacity: 0.3; }
  100% {
    left: calc(100% + var(--title-glint-width));
    opacity: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .title-glint-easter-egg__band {
    left: 50%;
    transform: translateX(-50%) skewX(20deg);
    animation-name: title-glint-fade;
  }

  @keyframes title-glint-fade {
    0%, 100% { opacity: 0; }
    25%, 75% { opacity: 0.3; }
  }
}
</style>
