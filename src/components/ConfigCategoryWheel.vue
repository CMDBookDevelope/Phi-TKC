<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { cyclicIndex, normalizedWheelDelta, shortestCategoryStep } from './workbenchSettings';

const props = defineProps<{
  categories: { key: string; icon: string; label: string }[];
  enabled: boolean;
  current: string;
  controls: string;
  label: string;
  expandLabel: string;
  collapseLabel: string;
}>();
const emit = defineEmits<{ select: [key: string]; expanded: [expanded: boolean] }>();

const wheel = ref<HTMLElement>();
const toggle = ref<HTMLButtonElement>();
const hovered = ref(false);
const keyboardFocus = ref(false);
const pinned = ref(false);
const dismissed = ref(false);
const expanded = computed(() => props.enabled && !dismissed.value && (hovered.value || keyboardFocus.value || pinned.value));
watch(expanded, (value) => emit('expanded', value));
watch(() => props.enabled, (enabled) => {
  if (enabled) return;
  hovered.value = false;
  keyboardFocus.value = false;
  pinned.value = false;
  dismissed.value = false;
});

const selectedIndex = computed(() => props.categories.findIndex(({ key }) => key === props.current));
const cursor = ref(Math.max(0, selectedIndex.value));
watch(selectedIndex, (next) => {
  if (next >= 0) cursor.value += shortestCategoryStep(cursor.value, next, props.categories.length);
});
const selectedLabel = computed(() => props.categories[selectedIndex.value]?.label ?? '');
const entries = computed(() => {
  const count = props.categories.length;
  if (!count) return [];
  const before = Math.floor((count - 1) / 2);
  const after = count - before - 1;
  // Keep a hidden slot at each seam. A rapid reversal can then bring a
  // departing item back from its partially faded position, using the same node.
  return Array.from({ length: count + 2 }, (_, index) => {
    const offset = index - before - 1;
    const position = cursor.value + offset;
    const category = props.categories[cyclicIndex(position, count)];
    const curve = 1 - Math.cos(offset * Math.PI / 10);
    return {
      category, position, offset, hidden: offset < -before || offset > after,
      style: {
        '--wheel-slot': offset,
        '--wheel-inset': `${44 * curve}px`,
        '--dot-inset': `${22 * curve}px`,
        '--wheel-seam': offset < 0 ? -before - 1 : after + .5,
      },
    };
  });
});

function onPointerEnter(event: PointerEvent) {
  if (event.pointerType === 'touch') return;
  dismissed.value = false;
  hovered.value = true;
}

function onFocusIn(event: FocusEvent) {
  if (!(event.target instanceof HTMLElement)) return;
  keyboardFocus.value = event.target.matches(':focus-visible');
  if (keyboardFocus.value && !wheel.value?.contains(event.relatedTarget as Node)) dismissed.value = false;
}

function onFocusOut(event: FocusEvent) {
  if (!event.relatedTarget || !wheel.value?.contains(event.relatedTarget as Node)) keyboardFocus.value = false;
}

function close() {
  pinned.value = false;
  dismissed.value = true;
}

function onOutsidePointer(event: PointerEvent) {
  if (!wheel.value?.contains(event.target as Node) && expanded.value) {
    keyboardFocus.value = false;
    close();
  }
}

function toggleExpanded() {
  if (expanded.value) close();
  else {
    dismissed.value = false;
    pinned.value = true;
  }
}

function choose(key: string) {
  if (pinned.value && !hovered.value && !keyboardFocus.value) {
    toggle.value?.focus({ preventScroll: true });
    close();
  }
  emit('select', key);
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && expanded.value) {
    event.preventDefault();
    event.stopPropagation();
    toggle.value?.focus({ preventScroll: true });
    close();
    return;
  }
  const count = props.categories.length;
  let index: number;
  switch (event.key) {
    case 'ArrowUp': index = cyclicIndex(selectedIndex.value - 1, count); break;
    case 'ArrowDown': index = cyclicIndex(selectedIndex.value + 1, count); break;
    case 'Home': index = 0; break;
    case 'End': index = count - 1; break;
    default: return;
  }
  const category = props.categories[index];
  if (!category) return;
  event.preventDefault();
  dismissed.value = false;
  keyboardFocus.value = true;
  toggle.value?.focus({ preventScroll: true });
  emit('select', category.key);
  void nextTick(() => {
    wheel.value?.querySelector<HTMLButtonElement>('[aria-current="location"]')?.focus({ preventScroll: true });
  });
}

let wheelDelta = 0;
let lastWheelTime = -Infinity;
function onWheel(event: WheelEvent) {
  if (event.ctrlKey || Math.abs(event.deltaX) > Math.abs(event.deltaY) || !event.deltaY) return;
  event.preventDefault();
  const delta = normalizedWheelDelta(event, 80);
  if (event.timeStamp - lastWheelTime > 160 || Math.sign(delta) !== Math.sign(wheelDelta)) wheelDelta = 0;
  lastWheelTime = event.timeStamp;
  wheelDelta += delta;
  if (Math.abs(wheelDelta) < 72) return;
  const index = cyclicIndex(selectedIndex.value + Math.sign(wheelDelta), props.categories.length);
  wheelDelta = 0;
  const category = props.categories[index];
  if (category) emit('select', category.key);
}

function hideLeavingSlot(element: Element) {
  element.setAttribute('inert', '');
}

onMounted(() => document.addEventListener('pointerdown', onOutsidePointer, true));
onUnmounted(() => {
  document.removeEventListener('pointerdown', onOutsidePointer, true);
  if (expanded.value) emit('expanded', false);
});
</script>

<template>
  <nav ref="wheel" class="category-wheel" :class="{ 'is-expanded': expanded }" :aria-label="label"
    @pointerenter="onPointerEnter" @pointerleave="hovered = false"
    @focusin="onFocusIn" @focusout="onFocusOut" @keydown="onKeydown" @wheel="onWheel">
    <div class="category-wheel__arc" aria-hidden="true" />
    <button ref="toggle" type="button" class="category-wheel__toggle"
      :aria-label="`${expanded ? collapseLabel : expandLabel} · ${selectedLabel}`"
      :aria-expanded="expanded" :aria-controls="`${controls}-wheel-items`" @click="toggleExpanded">
      <v-icon :icon="expanded ? 'mdi-chevron-left' : 'mdi-chevron-right'" size="18" aria-hidden="true" />
    </button>
    <TransitionGroup :id="`${controls}-wheel-items`" name="wheel-slot" tag="div" class="category-wheel__entries"
      @before-leave="hideLeavingSlot">
      <div v-for="entry in entries" :key="entry.position" class="category-wheel__slot"
        :class="{ 'is-current': entry.offset === 0, 'is-hidden': entry.hidden }" :style="entry.style">
        <span class="category-wheel__dot" aria-hidden="true" />
        <button type="button" class="category-wheel__item glass fluent-glass" v-glass
          :inert="!expanded || entry.hidden" :tabindex="entry.offset === 0 ? 0 : -1"
          :aria-current="entry.offset === 0 ? 'location' : undefined" :aria-controls="controls"
          @click="choose(entry.category.key)">
          <v-icon :icon="entry.category.icon" size="19" aria-hidden="true" />
          <span>{{ entry.category.label }}</span>
        </button>
      </div>
    </TransitionGroup>
  </nav>
</template>

<style scoped>
.category-wheel {
  --wheel-ease: cubic-bezier(.65, 0, .35, 1);
  --wheel-duration: 340ms;
  --wheel-step: 10%;
  position: relative;
  block-size: min(100%, 470px);
  align-self: center;
  z-index: 1;
  isolation: isolate;
}
.category-wheel__arc {
  position: absolute;
  inset: 3% auto 3% -94px;
  inline-size: 132px;
  border: 1px solid rgba(var(--main-color-rgb), .27);
  border-radius: 50%;
  background: rgba(var(--bg-color-rgb), .17);
  box-shadow: 0 0 22px rgba(var(--bg-color-rgb), .08);
  transform-origin: left center;
  transition: transform var(--wheel-duration) var(--wheel-ease), background var(--wheel-duration) var(--wheel-ease);
  pointer-events: none;
}
.is-expanded .category-wheel__arc {
  transform: scaleX(1.62);
  background: rgba(var(--bg-color-rgb), .24);
}
.category-wheel__toggle {
  position: absolute;
  z-index: 2;
  inset: 50% auto auto 0;
  inline-size: 32px;
  block-size: 44px;
  transform: translateY(-50%);
  display: grid;
  place-items: center;
  color: var(--main-color);
  cursor: pointer;
  border-radius: 11px;
  touch-action: manipulation;
}
.category-wheel__toggle:hover { background: rgba(var(--main-color-rgb), .08); }
.category-wheel__entries { position: absolute; inset: 0; pointer-events: none; }
.category-wheel__slot {
  position: absolute;
  display: grid;
  align-items: center;
  inset: calc(50% + var(--wheel-slot) * var(--wheel-step)) 0 auto 0;
  transform: translateY(-50%);
  block-size: min(9.7%, 42px);
  transition:
    top var(--wheel-duration) var(--wheel-ease),
    opacity var(--wheel-duration) var(--wheel-ease),
    filter var(--wheel-duration) var(--wheel-ease);
}
.category-wheel__dot {
  position: absolute;
  inset-inline-start: calc(33px - var(--dot-inset));
  border-radius: 50%;
  inline-size: 5px;
  block-size: 5px;
  background: rgba(var(--main-color-rgb), .49);
  transform: translateX(-50%);
  transition:
    opacity var(--wheel-duration) var(--wheel-ease),
    left var(--wheel-duration) var(--wheel-ease),
    transform var(--wheel-duration) var(--wheel-ease),
    background var(--wheel-duration) var(--wheel-ease);
}
.is-current .category-wheel__dot {
  transform: translateX(-50%) scale(1.65);
  background: var(--main-color);
}
.is-expanded .category-wheel__dot { opacity: 0; }
.category-wheel__item {
  justify-self: start;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 9px;
  min-block-size: 100%;
  max-inline-size: calc(100% - 37px + var(--wheel-inset));
  margin-inline-start: calc(36px - var(--wheel-inset));
  opacity: 0;
  transform: translateX(-20px) scale(.87);
  transform-origin: left center;
  color: rgba(var(--main-color-rgb), .85);
  font-family: inherit;
  font-size: 13px;
  font-weight: 600;
  line-height: 1.15;
  text-align: start;
  cursor: pointer;
  touch-action: manipulation;
  transition:
    transform var(--wheel-duration) var(--wheel-ease),
    margin-inline-start var(--wheel-duration) var(--wheel-ease),
    opacity var(--wheel-duration) var(--wheel-ease),
    background var(--wheel-duration) var(--wheel-ease),
    border-color var(--wheel-duration) var(--wheel-ease),
    box-shadow var(--wheel-duration) var(--wheel-ease) !important;
}
.category-wheel__item span { min-width: 0; overflow-wrap: anywhere; }
.category-wheel__item .v-icon { flex: none; }
.is-expanded .category-wheel__item {
  opacity: .88;
  transform: none;
  pointer-events: auto;
}
.is-expanded .category-wheel__item:is(:hover, :focus-visible),
.is-expanded .is-current .category-wheel__item {
  opacity: 1;
  color: var(--main-color);
  background: rgba(var(--main-color-rgb), .12);
  border-color: rgba(var(--main-color-rgb), .26);
}
.category-wheel button:focus-visible { outline: 2px solid var(--main-color); outline-offset: -2px; }
.category-wheel__slot.is-hidden,
.wheel-slot-enter-from,
.wheel-slot-leave-to {
  top: calc(50% + var(--wheel-seam) * var(--wheel-step));
  opacity: 0;
  filter: blur(5px);
}
.wheel-slot-leave-active .category-wheel__item { pointer-events: none; }
@media (prefers-reduced-motion: reduce) {
  .category-wheel__arc, .category-wheel__slot, .category-wheel__dot, .category-wheel__item { transition: none !important; }
}
</style>
