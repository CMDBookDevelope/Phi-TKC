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
  ipad?: boolean;
}>();
const emit = defineEmits<{ select: [key: string]; expanded: [expanded: boolean] }>();

const wheel = ref<HTMLElement>();
const toggle = ref<HTMLButtonElement>();
const arc = ref<HTMLElement>();
const hovered = ref(false);
const keyboardFocus = ref(false);
const pinned = ref(false);
const dismissed = ref(false);
let touchPointer: { id: number; x: number; y: number; centerX: number; centerY: number; startIndex: number; index: number; dragged: boolean; opened: boolean } | undefined;
let suppressTouchClick = false;
const expanded = computed(() => props.enabled && !dismissed.value && (hovered.value || keyboardFocus.value || pinned.value));
watch(expanded, (value) => emit('expanded', value));
watch(() => props.enabled, (enabled) => {
  if (enabled) return;
  hovered.value = false;
  keyboardFocus.value = false;
  pinned.value = false;
  dismissed.value = false;
  touchPointer = undefined;
  suppressTouchClick = false;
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
    return {
      category, position, offset, hidden: offset < -before || offset > after,
      style: { '--wheel-slot': offset },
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

function onPointerDown(event: PointerEvent) {
  if (event.pointerType !== 'touch' || !props.enabled || touchPointer) return;
  const bounds = arc.value?.getBoundingClientRect();
  if (!bounds) return;
  suppressTouchClick = false;
  const opened = !expanded.value;
  dismissed.value = false;
  pinned.value = true;
  touchPointer = {
    id: event.pointerId,
    x: event.clientX,
    y: event.clientY,
    centerX: bounds.left + bounds.width / 2,
    centerY: bounds.top + bounds.height / 2,
    startIndex: Math.max(0, selectedIndex.value),
    index: Math.max(0, selectedIndex.value),
    dragged: false,
    opened,
  };
}

function onPointerMove(event: PointerEvent) {
  const gesture = touchPointer;
  const element = wheel.value;
  if (!gesture || gesture.id !== event.pointerId || !element) return;
  const dx = event.clientX - gesture.x;
  const dy = event.clientY - gesture.y;
  if (!gesture.dragged && Math.hypot(dx, dy) < 9) return;
  if (!gesture.dragged) {
    gesture.dragged = true;
    if (event.isTrusted) element.setPointerCapture(event.pointerId);
  }
  event.preventDefault();

  const startAngle = Math.atan2(gesture.y - gesture.centerY, gesture.x - gesture.centerX);
  const angle = Math.atan2(event.clientY - gesture.centerY, event.clientX - gesture.centerX) - startAngle;
  const degrees = Math.atan2(Math.sin(angle), Math.cos(angle)) * 180 / Math.PI;
  const before = Math.floor((props.categories.length - 1) / 2);
  const after = props.categories.length - before - 1;
  const offset = Math.max(-before, Math.min(after, Math.round(degrees / 10)));
  const index = cyclicIndex(gesture.startIndex + offset, props.categories.length);
  if (index === gesture.index) return;
  gesture.index = index;
  const category = props.categories[index];
  if (category) emit('select', category.key);
}

function onPointerUp(event: PointerEvent) {
  if (!touchPointer || touchPointer.id !== event.pointerId) return;
  suppressTouchClick = event.type === 'pointerup' && (touchPointer.dragged || touchPointer.opened);
  touchPointer = undefined;
}

function onClickCapture(event: MouseEvent) {
  if (!suppressTouchClick) return;
  suppressTouchClick = false;
  if (!event.detail) return;
  event.preventDefault();
  event.stopPropagation();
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

let labelObserver: ResizeObserver | undefined;
function observeCurrentLabel() {
  labelObserver?.disconnect();
  const label = wheel.value?.querySelector<HTMLElement>('[aria-current="location"] .category-wheel__label');
  if (!label || !labelObserver) return;
  const width = label.getBoundingClientRect().width;
  if (width > 0) wheel.value?.style.setProperty('--wheel-focus-label-width', `${width}px`);
  labelObserver.observe(label, { box: 'border-box' });
}
watch(selectedIndex, observeCurrentLabel, { flush: 'post' });
onMounted(() => {
  document.addEventListener('pointerdown', onOutsidePointer, true);
  labelObserver = new ResizeObserver(([entry]) => {
    const width = (entry.target as HTMLElement).getBoundingClientRect().width;
    if (width > 0) wheel.value?.style.setProperty('--wheel-focus-label-width', `${width}px`);
  });
  observeCurrentLabel();
});
onUnmounted(() => {
  labelObserver?.disconnect();
  document.removeEventListener('pointerdown', onOutsidePointer, true);
  if (expanded.value) emit('expanded', false);
});
</script>

<template>
  <nav ref="wheel" class="category-wheel" :class="{ 'is-expanded': expanded, 'is-ipad': ipad }" :aria-label="label"
    @pointerenter="onPointerEnter" @pointerleave="hovered = false"
    @pointerdown="onPointerDown" @pointermove="onPointerMove" @pointerup="onPointerUp" @pointercancel="onPointerUp"
    @click.capture="onClickCapture" @focusin="onFocusIn" @focusout="onFocusOut" @keydown="onKeydown" @wheel="onWheel">
    <div class="category-wheel__blur" aria-hidden="true" />
    <div ref="arc" class="category-wheel__arc blur-glass" aria-hidden="true" />
    <button ref="toggle" type="button" class="category-wheel__toggle"
      :aria-label="`${expanded ? collapseLabel : expandLabel} · ${selectedLabel}`"
      :aria-expanded="expanded" :aria-controls="`${controls}-wheel-items`" @click="toggleExpanded" />
    <TransitionGroup :id="`${controls}-wheel-items`" name="wheel-slot" tag="div" class="category-wheel__entries"
      @before-leave="hideLeavingSlot">
      <div v-for="entry in entries" :key="entry.position" class="category-wheel__slot"
        :class="{ 'is-current': entry.offset === 0, 'is-hidden': entry.hidden }" :style="entry.style">
         <span class="category-wheel__compact-icon" aria-hidden="true"><v-icon :icon="entry.category.icon" /></span>
        <button type="button" class="category-wheel__item"
          :inert="!expanded || entry.hidden" :tabindex="entry.offset === 0 ? 0 : -1"
          :aria-current="entry.offset === 0 ? 'location' : undefined" :aria-controls="controls"
          @click="choose(entry.category.key)">
          <span class="category-wheel__icon" aria-hidden="true"><v-icon :icon="entry.category.icon" /></span>
          <span class="category-wheel__label glass fluent-glass" v-glass>{{ entry.category.label }}</span>
        </button>
      </div>
    </TransitionGroup>
  </nav>
</template>

<style scoped src="./categoryWheel.css"></style>
