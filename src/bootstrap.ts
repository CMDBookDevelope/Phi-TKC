import './assets/main.css';
import '@mdi/font/css/materialdesignicons.css';

import { createApp } from 'vue';

import { changeLocale, toastError } from './common';
import { getSetting } from './settingsStore';
import { i18n, SUPPORTED_LOCALES } from './i18n';
import { isMobile, isAndroid } from './platform';
import { installIosPageZoomGuard } from './uiGestures';

import App from './App.vue';
import router from './router';

import { createVuetify } from 'vuetify';
import * as components from 'vuetify/components';
import * as directives from 'vuetify/directives';
import { AppProgressCircular, AppProgressLinear, installInternalProgressPaint } from './components/AppProgress';
import { aliases, mdi } from 'vuetify/iconsets/mdi';
import 'vuetify/styles';

import theme from './theme';

function detectLocale(): string {
  const stored = getSetting('locale');
  if (stored) return stored;

  const languages = navigator.languages?.length ? navigator.languages : [navigator.language];
  for (const alt of languages) {
    if (!alt) continue;
    // zh-HK / zh-Hant etc. fall back to the Simplified Chinese message set.
    if (alt.toLowerCase().startsWith('zh')) return 'zh-CN';
    if (SUPPORTED_LOCALES.includes(alt)) return alt;
  }
  return 'en';
}

changeLocale(detectLocale());

const vuetify = createVuetify({
  components: {
    ...components,
    VProgressLinear: AppProgressLinear,
    VProgressCircular: AppProgressCircular,
  },
  directives,
  theme: {
    // Tauri authorizes the index's static style with a CSP nonce. Reuse it for
    // Vuetify's runtime theme so native WebViews receive its color/alpha vars.
    cspNonce: document.querySelector<HTMLStyleElement>('style[nonce]')?.nonce,
    defaultTheme: 'customTheme',
    themes: {
      customTheme: theme,
    },
  },
  icons: {
    defaultSet: 'mdi',
    aliases,
    sets: {
      mdi,
    },
  },
  defaults: {
    VCard: { rounded: 'lg', flat: true },
    VBtn: { rounded: 'xl' },
    VTextField: { variant: 'filled', rounded: 'lg', density: 'comfortable' },
    VSelect: { variant: 'filled', rounded: 'lg', density: 'comfortable', menuProps: { contentClass: 'blur-glass dropdown-panel' } },
    VCombobox: { variant: 'filled', rounded: 'lg', density: 'comfortable', menuProps: { contentClass: 'blur-glass dropdown-panel' } },
    VTextarea: { variant: 'filled', rounded: 'lg', density: 'comfortable' },
    VAutocomplete: { variant: 'filled', rounded: 'lg', density: 'comfortable', menuProps: { contentClass: 'blur-glass dropdown-panel' } },
    VChip: { rounded: 'lg' },
    VDialog: { scrollable: true },
    VList: { rounded: 'lg' },
    VSlider: { color: 'primary' },
    VSwitch: { color: 'primary', inset: true },
    VCheckboxBtn: { color: 'primary' },
    VProgressLinear: { rounded: true },
    VProgressCircular: { color: 'primary' },
  },
});

// Platform classes drive the Android status-bar inset and mobile ergonomics.
document.body.classList.add(isAndroid() ? 'is-android' : isMobile() ? 'is-ios' : 'is-desktop');
if (isMobile() && !isAndroid()) installIosPageZoomGuard();

const app = createApp(App);
installInternalProgressPaint(app);
app.use(i18n).use(router).use(vuetify);

// Registers the global v-glass directive: a pointer-following specular
// highlight. `.glass::after` in assets/main.css consumes the custom properties
// it writes.
//
// The highlight appears as soon as the pointer enters and, once the pointer
// leaves (mouse out / finger lifted), fades out over 1.5 s instead of snapping
// off. The fade is driven here rather than by a CSS transition so touch and
// mouse behave the same and re-entering can cancel it mid-flight.
const GLASS_FADE_IN = 200;
const GLASS_FADE_OUT = 1500;

app.directive('glass', {
  mounted(el: HTMLElement) {
    let raf = 0;
    let from = 0;
    let to = 0;
    let started = 0;
    let duration = 0;
    let active = false;

    const read = () => parseFloat(el.style.getPropertyValue('--highlight-opacity')) || 0;
    const write = (v: number) => el.style.setProperty('--highlight-opacity', v.toFixed(3));

    const animate = (target: number, ms: number) => {
      // Pointer moves can arrive faster than animation frames. Restarting the
      // fade on each move keeps its elapsed time near zero, so a moving mouse
      // never reveals the highlight. Only a change of target starts a fade.
      if (to === target && (raf || Math.abs(read() - target) < 0.001)) return;
      if (raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
      from = read();
      to = target;
      duration = ms;
      started = performance.now();
      if (Math.abs(to - from) < 0.001) {
        write(to);
        return;
      }
      const step = (now: number) => {
        const t = duration <= 0 ? 1 : Math.min((now - started) / duration, 1);
        const k = t * t * (3 - 2 * t); // smoothstep
        write(from + (to - from) * k);
        if (t < 1) {
          raf = requestAnimationFrame(step);
        } else {
          raf = 0;
          write(to);
        }
      };
      raf = requestAnimationFrame(step);
    };

    const updatePosition = (e: PointerEvent) => {
      const rect = el.getBoundingClientRect();
      el.style.setProperty('--highlight-x', `${e.clientX - rect.left}px`);
      el.style.setProperty('--highlight-y', `${e.clientY - rect.top}px`);
    };
    const handleEnter = (e: PointerEvent) => {
      active = true;
      updatePosition(e);
      animate(1, GLASS_FADE_IN);
    };
    const handleMove = (e: PointerEvent) => {
      updatePosition(e);
      if (!active) handleEnter(e);
    };
    const handleLeave = () => {
      active = false;
      animate(0, GLASS_FADE_OUT);
    };
    const handleUp = (e: PointerEvent) => {
      // Releasing a mouse button leaves the pointer hovering over the panel.
      // A touch has no hover state, so its release should still fade out.
      if (e.pointerType === 'touch') handleLeave();
    };

    // Enter shows the highlight even if the pointer stops immediately. Down
    // covers touch input, whose implicit capture can suppress further enters.
    el.addEventListener('pointerenter', handleEnter);
    el.addEventListener('pointermove', handleMove);
    el.addEventListener('pointerdown', handleEnter);
    el.addEventListener('pointerup', handleUp);
    el.addEventListener('pointerleave', handleLeave);
    el.addEventListener('pointercancel', handleLeave);

    // Stored on the element so `unmounted` can detach the exact handlers.
    (el as any).__glassHandlers = { handleEnter, handleMove, handleLeave, handleUp, cancel: () => raf && cancelAnimationFrame(raf) };
  },
  unmounted(el: HTMLElement) {
    const handlers = (el as any).__glassHandlers;
    if (handlers) {
      el.removeEventListener('pointerenter', handlers.handleEnter);
      el.removeEventListener('pointermove', handlers.handleMove);
      el.removeEventListener('pointerdown', handlers.handleEnter);
      el.removeEventListener('pointerup', handlers.handleUp);
      el.removeEventListener('pointerleave', handlers.handleLeave);
      el.removeEventListener('pointercancel', handlers.handleLeave);
      handlers.cancel?.();
      delete (el as any).__glassHandlers;
    }
  },
});

export async function mount(reportError: (error: unknown) => void, settingsError: unknown) {
  let mountError: unknown;
  let failed = false;
  let starting = true;
  app.config.errorHandler = (error, _instance, info) => {
    console.error(info, error);
    if (starting) {
      mountError = error;
      failed = true;
    } else {
      reportError(error);
    }
  };
  await router.isReady();
  app.mount('#app');
  starting = false;
  if (failed) throw mountError;
  if (settingsError) toastError(settingsError);
}

// Phi-TKC keeps the browser's default context menu and devtools shortcuts disabled.
// The context-menu block doubles as long-press-callout suppression on touch devices.
document.addEventListener('contextmenu', (e) => e.preventDefault());

// Devtools shortcuts only exist on desktop; skipping this on mobile avoids fighting
// the on-screen keyboard for Ctrl/Meta chords.
if (!isMobile()) {
  document.addEventListener('keydown', (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    const shift = e.shiftKey;
    const key = e.key.toUpperCase();

    if (e.key === 'F12') e.preventDefault();
    if (ctrl && shift && (key === 'I' || key === 'J')) e.preventDefault();
    if (ctrl && (key === 'U' || key === 'R')) e.preventDefault();
  });
}
