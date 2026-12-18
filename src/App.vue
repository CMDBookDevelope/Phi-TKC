<i18n>
en:
  render: Render
  rpe: RPE
  tasks: Tasks
  about: About
  batch-render: Batch Render
  setting: Settings
  more: More

zh-CN:
  render: 渲染
  rpe: RPE
  tasks: 任务列表
  about: 关于
  batch-render: 批量渲染
  setting: 设置
  more: 更多
</i18n>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import { useTheme } from 'vuetify';
import ToastHost from './components/ToastHost.vue';
import RenderSteps from './components/RenderSteps.vue';
import MobileCrashAlert from './components/MobileCrashAlert.vue';
import TitleGlintEasterEgg from './components/TitleGlintEasterEgg.vue';

import { mainColor, bgColor, subColor } from './colorStore';
import './glassSettings';
import { routeComponent, renderStepIndex, renderWorkbenchActive } from './appState';
import { loadMobileLoggingStatus } from './logging';
import { isAndroid, isMobile } from './platform';
import { API_BACKGROUND_URL, backgroundUrl, initializeBackground, refreshApiBackground, fixCurrentBackground } from './background';

const { t } = useI18n();
const route = useRoute();
const router = useRouter();
const vuetifyTheme = useTheme();

// Mobile (iOS/iPadOS/Android): the nav rail becomes a temporary overlay drawer
// opened from the app bar.
const mobile = isMobile();
// Android ships the NDK MediaCodec renderer, so its render routes stay enabled.
const android = isAndroid();
const mobileTopInset = ref(android ? 26 : 0);
const mobileBottomInset = ref(android ? 32 : 0);

function updateMobileInsets() {
  if (!mobile) return;
  const probe = document.createElement('div');
  probe.style.cssText = 'position:fixed;visibility:hidden;pointer-events:none;padding-top:env(safe-area-inset-top,0px);padding-bottom:env(safe-area-inset-bottom,0px)';
  document.body.appendChild(probe);
  const style = getComputedStyle(probe);
  mobileTopInset.value = Math.max(android ? 26 : 0, parseFloat(style.paddingTop) || 0);
  // Android WebViews often report zero for the gesture area. Reserve its usual
  // 24px plus 8px of breathing room; iOS uses its reported home-indicator inset.
  mobileBottomInset.value = android
    ? Math.max(24, parseFloat(style.paddingBottom) || 0) + 8
    : parseFloat(style.paddingBottom) || 0;
  probe.remove();
}

updateMobileInsets();
// The desktop rail is permanent, but Vuetify still honours `v-model`; starting closed
// left the desktop app with no navigation at all (the app bar is mobile-only).
const navOpen = ref(!mobile);
// Keep the icons available without letting hover cover the wheel.
const navRailLocked = computed(() => route.name === 'render' && renderWorkbenchActive.value);

const navItems = [
  { key: 'render', icon: 'mdi-play-circle-outline', activeIcon: 'mdi-play-circle' },
  { key: 'rpe', icon: 'mdi-book-open-page-variant-outline', activeIcon: 'mdi-book-open-page-variant' },
  { key: 'tasks', icon: 'mdi-server-network-outline', activeIcon: 'mdi-server-network' },
  { key: 'batch-render', icon: 'mdi-timeline-clock-outline', activeIcon: 'mdi-timeline-clock' },
  { key: 'about', icon: 'mdi-information-outline', activeIcon: 'mdi-information' },
];

// RPE folder binding and batch rendering are desktop-only.
const mobileNavItems = [
  { key: 'render', icon: 'mdi-play-circle-outline', activeIcon: 'mdi-play-circle' },
  { key: 'tasks', icon: 'mdi-server-network-outline', activeIcon: 'mdi-server-network' },
  { key: 'about', icon: 'mdi-information-outline', activeIcon: 'mdi-information' },
  { key: 'setting', icon: 'mdi-cog-outline', activeIcon: 'mdi-cog' },
];

const navigateTo = (name: string) => {
  router.push({ name });
  // The permanent desktop rail must stay open; only the mobile overlay closes.
  if (mobile) navOpen.value = false;
};

// ===== Custom background =====
const backgroundStyle = computed(() => ({
  backgroundImage: `url("${backgroundUrl.value ?? API_BACKGROUND_URL}")`,
  backgroundSize: 'cover',
  backgroundPosition: 'center',
  backgroundRepeat: 'no-repeat',
  backgroundAttachment: 'fixed',
}));

window.refreshApiBackground = refreshApiBackground;
window.fixCurrentBackground = fixCurrentBackground;

// ===== Theme colours =====
function hexToRgb(hex: string): string {
  let clean = hex.replace(/^#/, '').trim();
  if (!clean) return '255, 255, 255';
  if (clean.length === 3) {
    clean = clean
      .split('')
      .map((c) => c + c)
      .join('');
  }
  if (clean.length >= 6) {
    clean = clean.slice(0, 6);
  }
  const r = parseInt(clean.substring(0, 2), 16);
  const g = parseInt(clean.substring(2, 4), 16);
  const b = parseInt(clean.substring(4, 6), 16);
  if ([r, g, b].some((v) => isNaN(v))) {
    return '255, 255, 255';
  }
  return `${r}, ${g}, ${b}`;
}

// Shifts a #rrggbb colour towards white (amount > 0) or black (amount < 0).
function shade(hex: string, amount: number): string {
  const [r, g, b] = hexToRgb(hex)
    .split(',')
    .map((v) => parseInt(v.trim(), 10));
  const mix = (c: number) => Math.round(amount >= 0 ? c + (255 - c) * amount : c * (1 + amount));
  return `#${[mix(r), mix(g), mix(b)].map((c) => Math.max(0, Math.min(255, c)).toString(16).padStart(2, '0')).join('')}`;
}

function updateCssVariables() {
  const root = document.documentElement;
  root.style.setProperty('--main-color', mainColor.value);
  root.style.setProperty('--bg-color', bgColor.value);
  root.style.setProperty('--sub-color', subColor.value);
  root.style.setProperty('--main-color-rgb', hexToRgb(mainColor.value));
  root.style.setProperty('--bg-color-rgb', hexToRgb(bgColor.value));
  root.style.setProperty('--sub-color-rgb', hexToRgb(subColor.value));
}

// Keep Vuetify's palette in step with the CSS variables so Vuetify components
// (buttons, switches, sliders, …) follow the user's custom colours too.
function updateVuetifyTheme() {
  const colors = vuetifyTheme.themes.value.customTheme.colors;
  colors.primary = mainColor.value;
  colors.secondary = subColor.value;
  colors.tertiary = subColor.value;
  colors.info = mainColor.value;
  colors.background = bgColor.value;
  colors.surface = shade(bgColor.value, 0.04);
  colors['surface-variant'] = shade(bgColor.value, 0.1);
  colors['surface-bright'] = shade(bgColor.value, 0.16);
  colors['surface-container'] = shade(bgColor.value, 0.07);
  colors['surface-container-lowest'] = shade(bgColor.value, -0.06);
  colors['surface-container-low'] = shade(bgColor.value, 0.03);
  colors['surface-container-high'] = shade(bgColor.value, 0.14);
  colors['surface-container-highest'] = shade(bgColor.value, 0.2);
}

function applyThemeColors() {
  updateCssVariables();
  updateVuetifyTheme();
}

// ===== Lifecycle =====
onMounted(() => {
  void initializeBackground();
  if (mobile) {
    window.addEventListener('resize', updateMobileInsets, { passive: true });
    // Settings can retry and show an IPC error if this startup check fails.
    void loadMobileLoggingStatus().catch(() => {});
  }
});

onUnmounted(() => window.removeEventListener('resize', updateMobileInsets));

// `immediate` so the stored colours are applied on first paint.
watch([mainColor, bgColor, subColor], applyThemeColors, { immediate: true });
</script>

<template>
  <v-app id="phi-tkc">
    <div class="custom-bg-layer" :style="backgroundStyle"></div>
    <div class="custom-bg-overlay"></div>

    <Teleport to="body">
      <ToastHost :offset="mobile ? 16 + mobileTopInset : 24" />
    </Teleport>

    <MobileCrashAlert v-if="mobile" />

    <v-app-bar
      class="glass blur-glass tk-appbar"
      :height="(mobile ? 64 : 56) + mobileTopInset"
      :style="{ '--mobile-top-inset': `${mobileTopInset}px` }"
      density="compact"
      flat
    >
      <v-app-bar-title class="tk-appbar-title">Phi-TKC</v-app-bar-title>
      <Transition name="render-steps-presence">
        <RenderSteps v-if="route.name === 'render' && renderStepIndex !== null" :step="renderStepIndex" class="appbar-render-steps" />
      </Transition>
      <TitleGlintEasterEgg />
    </v-app-bar>

    <v-navigation-drawer
      v-if="!mobile"
      v-model="navOpen"
      permanent
      class="glass fluent-glass tk-nav"
      width="250"
      :rail-width="64"
      rail
      :expand-on-hover="!navRailLocked"
    >
      <div class="nav-logo">
        <img src="/phi-tklogo.png" alt="Phi-TKC" class="tklogo" />
      </div>

      <v-list nav density="compact" class="nav-list">
        <v-list-item
          v-for="item in navItems"
          :key="item.key"
          :prepend-icon="route.name === item.key ? item.activeIcon : item.icon"
          :title="t(item.key)"
          :active="route.name === item.key"
          variant="text"
          class="nav-item"
          @click="navigateTo(item.key)"
        />
      </v-list>

      <template #append>
        <v-list nav density="compact" class="nav-list">
          <v-list-item
            :prepend-icon="route.name === 'setting' ? 'mdi-cog' : 'mdi-cog-outline'"
            :title="t('setting')"
            :active="route.name === 'setting'"
            variant="text"
            class="nav-item"
            @click="navigateTo('setting')"
          />
        </v-list>
      </template>
    </v-navigation-drawer>

    <v-main class="tk-main">
      <div class="route-viewport">
        <router-view v-slot="{ Component }">
          <Suspense timeout="0">
            <template #default>
              <component :is="Component" ref="routeComponent" class="page-view" />
            </template>
            <template #fallback>
              <div class="loading-container">
                <v-progress-circular indeterminate size="48" color="primary" />
              </div>
            </template>
          </Suspense>
        </router-view>
      </div>
    </v-main>

    <!-- Phones get a bottom bar: all primary destinations live in the thumb
         zone instead of a hamburger drawer at the top of the screen. -->
    <v-bottom-navigation
      v-if="mobile"
      tag="nav"
      :model-value="String(route.name)"
      class="glass fluent-glass tk-bottomnav"
      :height="58 + mobileBottomInset"
      :style="{ paddingBottom: `${mobileBottomInset}px` }"
      grow
      flat
    >
      <button
        v-for="item in mobileNavItems"
        :key="item.key"
        type="button"
        class="tk-bottomnav-btn"
        :class="{ 'is-active': route.name === item.key }"
        :aria-current="route.name === item.key ? 'page' : undefined"
        @click="navigateTo(item.key)"
      >
        <v-icon :icon="route.name === item.key ? item.activeIcon : item.icon" size="22" />
        <span>{{ t(item.key) }}</span>
      </button>
    </v-bottom-navigation>
  </v-app>
</template>

<style>
* {
  box-sizing: border-box;
}
</style>

<style scoped>
.custom-bg-layer {
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 0;
  transition: background-image 0.3s ease;
}
.custom-bg-overlay {
  position: fixed;
  inset: 0;
  background: radial-gradient(ellipse at center, transparent 0%, rgba(13, 13, 13, 0.4) 40%, rgba(13, 13, 13, 0.92) 100%);
  pointer-events: none;
  z-index: 0;
}

/* ===== Navigation ===== */
.tk-nav {
  background: rgba(var(--bg-color-rgb), clamp(0, calc(0.2 * var(--glass-tint-strength, 1)), 1)) !important;
  border-right: 1px solid rgba(var(--main-color-rgb), 0.12) !important;
  z-index: 10;
  /* The shared glass transition replaces Vuetify's width transition. */
  transition:
    width 0.25s var(--md3-ease-standard),
    transform 0.25s var(--md3-ease-standard),
    box-shadow 0.2s ease-in-out,
    backdrop-filter 0.2s ease-in-out !important;
}

.nav-logo {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 12px 8px;
  min-height: 56px;
}
.tklogo {
  width: 28px;
  height: auto;
  transition: all 0.2s ease-in-out;
}

.nav-list {
  padding: 4px 8px;
}
.nav-item {
  border-radius: 12px;
  margin: 2px 0 !important;
  background: rgba(var(--bg-color-rgb), clamp(0, calc(0.2 * var(--glass-tint-strength, 1)), 1)) !important;
  color: var(--main-color) !important;
  transition: background-color 0.2s ease, color 0.2s ease;
}
.nav-item:hover {
  background: rgba(var(--main-color-rgb), 0.1) !important;
  box-shadow: inset 0 0 0 1px rgba(var(--main-color-rgb), 0.4);
}
.nav-item.v-list-item--active,
.nav-item.v-list-item--active:hover {
  color: var(--bg-color) !important;
  background: var(--main-color) !important;
}
.nav-item :deep(.v-icon),
.nav-item :deep(.v-list-item-title) {
  color: inherit !important;
  opacity: 1;
}
.nav-item :deep(.v-list-item__overlay),
.nav-item :deep(.v-list-item__underlay) {
  opacity: 0 !important;
}

/* ===== Main content ===== */
.tk-main {
  background: transparent !important;
  position: fixed;
  inset: 0;
  height: 100dvh;
  overflow: hidden;
  z-index: 1;
}

.route-viewport {
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.page-view {
  width: 100%;
  height: 100% !important;
  min-height: 0 !important;
  overflow: hidden;
  animation: pageEnter 0.35s cubic-bezier(0.2, 0, 0, 1) both;
}

@keyframes pageEnter {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.loading-container {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100%;
}

/* ===== Mobile (iOS/iPadOS/Android) ===== */
.tk-appbar {
  top: 0 !important;
  background: rgba(var(--bg-color-rgb), clamp(0, calc(0.2 * var(--glass-tint-strength, 1)), 1)) !important;
  border-radius: 0 0 16px 16px !important;
  border: 0 !important;
  box-shadow: inset 0 -1px 0 rgba(var(--main-color-rgb), 0.12) !important;
  -webkit-touch-callout: none;
  -webkit-user-select: none;
  user-select: none;
  touch-action: none;
}
.tk-appbar :deep(.v-toolbar__content) {
  padding-top: var(--mobile-top-inset);
}
/* Bottom navigation: thumb-reachable primary destinations on phones. */
.tk-bottomnav {
  border: 0 !important;
  border-radius: 16px 16px 0 0 !important;
  box-shadow: inset 0 1px 0 rgba(var(--main-color-rgb), 0.14) !important;
  background: rgba(var(--bg-color-rgb), clamp(0, calc(0.2 * var(--glass-tint-strength, 1)), 1)) !important;
  z-index: 10;
}
.tk-bottomnav-btn {
  display: flex;
  flex: 1 1 0;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  min-width: 0;
  height: 50px;
  margin: 4px 3px;
  border: 1px solid transparent;
  border-radius: 12px;
  background: rgba(var(--bg-color-rgb), 0.2);
  color: rgba(var(--main-color-rgb), 0.75);
  cursor: pointer;
  transition: background 0.2s ease, border-color 0.2s ease, color 0.2s ease;
}
.tk-bottomnav-btn.is-active {
  background: rgba(var(--main-color-rgb), 0.16);
  border-color: rgba(var(--main-color-rgb), 0.35);
  color: var(--main-color);
}
.tk-bottomnav-btn:hover {
  background: rgba(var(--main-color-rgb), 0.12);
}
.tk-bottomnav-btn:focus-visible {
  outline: 2px solid var(--main-color);
  outline-offset: -3px;
}
.tk-bottomnav-btn span {
  font-size: 11px;
  font-weight: 600;
}

@media (pointer: coarse) {
  /* Keep content clear of the notch / home indicator. */
  .nav-logo {
    padding-top: max(12px, env(safe-area-inset-top));
  }
  .nav-item {
    min-height: 48px; /* 44px+ touch target */
  }
}

@media (prefers-reduced-motion: reduce) {
  .tk-nav,
  .nav-item,
  .tk-bottomnav-btn {
    transition: none !important;
  }
}

.tk-appbar-title { flex: 1 1 auto; min-width: 0; }
.appbar-render-steps { margin-right: 20px; }
.render-steps-presence-enter-active,
.render-steps-presence-leave-active { transition: opacity 0.5s cubic-bezier(0.65, 0, 0.35, 1); }
.render-steps-presence-enter-from,
.render-steps-presence-leave-to { opacity: 0; }
@media (max-width: 600px) {
  .appbar-render-steps { margin-right: 12px; }
  .tk-appbar-title { margin-inline-start: 16px; }
}
@media (prefers-reduced-motion: reduce) {
  .render-steps-presence-enter-active,
  .render-steps-presence-leave-active { transition: none; }
}
</style>
