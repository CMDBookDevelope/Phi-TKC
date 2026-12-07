import { onUnmounted, type Ref } from 'vue';

export function cyclicIndex(index: number, count: number) {
  return count > 0 ? ((index % count) + count) % count : 0;
}

export function shortestCategoryStep(from: number, to: number, count: number) {
  const forward = cyclicIndex(to - from, count);
  return forward > count / 2 ? forward - count : forward;
}

export function normalizedWheelDelta(event: WheelEvent, pageSize: number) {
  const mode = event.deltaMode;
  return event.deltaY * (mode === 1 ? 16 : mode === 2 ? pageSize : 1);
}

// Invert the x coordinate of cubic-bezier(.65, 0, .35, 1) to match the CSS easing.
function scrollEase(progress: number) {
  let lower = 0;
  let upper = 1;
  for (let i = 0; i < 12; i++) {
    const t = (lower + upper) / 2;
    const x = 3 * t * (1 - t) * (.65 * (1 - t) + .35 * t) + t ** 3;
    if (x < progress) lower = t;
    else upper = t;
  }
  const t = (lower + upper) / 2;
  return t * t * (3 - 2 * t);
}

export function useWorkbenchSettings(scroll: Ref<HTMLElement | undefined>, current: Ref<string>, keys: readonly string[]) {
  const edgeMargin = 2;
  const edgeResistance = 64;
  let animation: number | undefined;
  let lastTop = 0;

  const maxTop = (element: HTMLElement) => Math.max(0, element.scrollHeight - element.clientHeight);
  const atEdge = (element: HTMLElement, direction: number) => direction > 0
    ? element.scrollTop >= maxTop(element) - edgeMargin
    : element.scrollTop <= edgeMargin;
  const sections = (element: HTMLElement) => Array.from(element.querySelectorAll<HTMLElement>('[data-workbench-category]'));

  function cancelScroll() {
    if (animation !== undefined) cancelAnimationFrame(animation);
    animation = undefined;
  }
  onUnmounted(cancelScroll);

  function onScroll() {
    const element = scroll.value;
    if (!element) return;
    const top = element.scrollTop;
    const direction = Math.sign(top - lastTop);
    lastTop = top;
    if (!direction || animation !== undefined) return;

    const groups = sections(element);
    const active = keys.indexOf(current.value);
    let next = active;
    if (atEdge(element, -1)) next = 0;
    else if (atEdge(element, 1)) next = groups.length - 1;
    else {
      // Separate thresholds on each side of the guide keep small reversals
      // at a section boundary from oscillating the category wheel.
      const guide = top + Math.min(115, element.clientHeight * .24);
      const threshold = 20;
      if (direction > 0) {
        while (next + 1 < groups.length && groups[next + 1].offsetTop <= guide - threshold) next++;
      } else {
        while (next > 0 && groups[next].offsetTop > guide + threshold) next--;
      }
    }
    if (next !== active && keys[next]) current.value = keys[next];
  }

  function goToCategory(key: string) {
    const element = scroll.value;
    const group = element && sections(element).find((section) => section.dataset.workbenchCategory === key);
    if (!element || !group) return;
    cancelScroll();
    const first = keys[0];
    const last = keys[keys.length - 1];
    const wrapping = (current.value === first && key === last) || (current.value === last && key === first);
    current.value = key;
    const start = element.scrollTop;
    const destination = Math.min(maxTop(element), Math.max(0, group.offsetTop - 8));
    if (Math.abs(start - destination) <= 1 || wrapping || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      element.scrollTop = destination;
      lastTop = element.scrollTop;
      return;
    }
    const started = performance.now();
    const tick = (now: number) => {
      const progress = Math.min(1, (now - started) / 330);
      element.scrollTop = progress === 1 ? destination : start + (destination - start) * scrollEase(progress);
      lastTop = element.scrollTop;
      animation = progress === 1 ? undefined : requestAnimationFrame(tick);
    };
    animation = requestAnimationFrame(tick);
  }

  function wrap(element: HTMLElement, direction: number) {
    cancelScroll();
    element.scrollTop = direction > 0 ? 0 : maxTop(element);
    lastTop = element.scrollTop;
    current.value = direction > 0 ? keys[0] : keys[keys.length - 1];
  }

  let edgeWheel = 0;
  let lastWheelTime = -Infinity;
  let wrapWheelDirection = 0;
  let wrapWheelTime = -Infinity;
  function onWheel(event: WheelEvent) {
    const element = scroll.value;
    if (!element || event.ctrlKey || Math.abs(event.deltaX) > Math.abs(event.deltaY) || !event.deltaY) return;
    cancelScroll();
    const delta = normalizedWheelDelta(event, element.clientHeight);
    const direction = Math.sign(delta);
    if (event.timeStamp - wrapWheelTime < 180 && direction === wrapWheelDirection) {
      event.preventDefault();
      return;
    }
    if (!atEdge(element, direction)) {
      edgeWheel = 0;
      return;
    }
    if (event.timeStamp - lastWheelTime > 160 || direction !== Math.sign(edgeWheel)) edgeWheel = 0;
    lastWheelTime = event.timeStamp;
    edgeWheel += delta;
    if (Math.abs(edgeWheel) < edgeResistance) return;
    event.preventDefault();
    wrap(element, direction);
    edgeWheel = 0;
    wrapWheelDirection = direction;
    wrapWheelTime = event.timeStamp;
  }

  let lastTouchY: number | undefined;
  let edgeTouch = 0;
  function onTouchStart(event: TouchEvent) {
    cancelScroll();
    edgeTouch = 0;
    const slider = event.target instanceof Element && event.target.closest('.v-slider');
    lastTouchY = event.touches.length === 1 && !slider ? event.touches[0].clientY : undefined;
  }
  function onTouchMove(event: TouchEvent) {
    const element = scroll.value;
    if (!element || lastTouchY === undefined || event.touches.length !== 1) return;
    const y = event.touches[0].clientY;
    const delta = lastTouchY - y;
    lastTouchY = y;
    if (!delta) return;
    const direction = Math.sign(delta);
    const atBoundary = atEdge(element, direction);
    if (!atBoundary || direction !== Math.sign(edgeTouch)) edgeTouch = 0;
    if (atBoundary) edgeTouch += delta;
  }
  function onTouchEnd(event: TouchEvent) {
    const element = scroll.value;
    if (event.type === 'touchend' && element && Math.abs(edgeTouch) >= edgeResistance && atEdge(element, Math.sign(edgeTouch))) {
      wrap(element, Math.sign(edgeTouch));
    }
    lastTouchY = undefined;
    edgeTouch = 0;
  }

  function onKeydown(event: KeyboardEvent) {
    const element = scroll.value;
    if (!element || event.target !== element || event.altKey || event.ctrlKey || event.metaKey) return;
    const page = element.clientHeight * .85;
    let amount: number;
    switch (event.key) {
      case 'ArrowDown': amount = 40; break;
      case 'ArrowUp': amount = -40; break;
      case 'PageDown': amount = page; break;
      case 'PageUp': amount = -page; break;
      case ' ': amount = event.shiftKey ? -page : page; break;
      case 'Home': event.preventDefault(); goToCategory(keys[0]); return;
      case 'End': event.preventDefault(); goToCategory(keys[keys.length - 1]); return;
      default: return;
    }
    event.preventDefault();
    cancelScroll();
    if (atEdge(element, Math.sign(amount))) wrap(element, Math.sign(amount));
    else element.scrollTop += amount;
  }

  return { goToCategory, cancelScroll, onScroll, onWheel, onTouchStart, onTouchMove, onTouchEnd, onKeydown };
}
