<i18n>
en:
  settings:
    outputPath:
      label: "Custom output path"
      aria: "Custom output path"
    selectFolder: "Select folder"
    save: "Save"
    copy: "Copy path"
    copied: "Path copied"
    clear: "Clear"
    saved: "Saved"
    language:
      label: "Language"
      hint: "The app reloads after switching languages"
      english: "English"
      chinese: "Simplified Chinese"
    glass:
      title: "Glass Transparency"
      blur: "Glass Transparency"
      tint: "Glass Tint Strength"
    logging:
      label: "Write diagnostic log"
      help: "Off by default. Turning it off keeps existing logs. Crash logs are saved even when this is off."
      mobileLabel: "Collect diagnostic logs"
      mobileHelp: "Off by default. Basic crash diagnostics are still saved on this device. Nothing is uploaded automatically."
      failed: "File logging: {error}"
      limit: "Maximum log size (KB)"
      limitSave: "Save log limit"
      limitSaved: "Log limit saved: {size} KB"
      limitInvalid: "Enter a whole number from {min} to {max} KB."
      limitFailed: "Could not save the log limit: {error}"
      share: "Share Log"
      shareCrash: "Share Previous Crash Log"
      shareFailed: "Could not share a log: {error}"
    server:
      label: "Render server"
      host: "Bind address"
      port: "Port"
      invalidPort: "Port must be a whole number from 0 to 65535."
      token: "Server access token"
      invalidToken: "Use an access token of 8–256 printable ASCII characters, without spaces."
      tokenHint: "Leave blank to generate a 16-character token in the startup log."
      start: "Start server"
      stop: "Stop server"
      running: "Running on {url}"
      stopped: "Not running"
      open: "Open WebUI"
      copy: "Copy link"
      copied: "Link copied"
      failed: "Could not start: {error}"
    remote:
      label: "Remote renderer"
      hint: "The phone renders locally by default. Connect to a render server to render there instead."
      address: "Server address"
      placeholder: "192.168.1.10:6787"
      token: "Server access token (if required)"
      tokenHint: "Use a trusted LAN or HTTPS. Re-enter the token after restarting the app."
      invalidAddress: "Enter an HTTP or HTTPS server address without credentials, a query, or a fragment."
      connect: "Connect"
      disconnect: "Disconnect"
      connected: "Connected · v{version}"
      offline: "Cannot connect: {error}"
      live: "Live (WebSocket)"
      fallback: "Polling"
      noJobs: "No tasks yet"
      download: "Download"
      statusQueued: "Queued"
      statusMixing: "Mixing"
      statusRunning: "Rendering"
      statusDone: "Done"
      statusFailed: "Failed"
      statusCanceled: "Canceled"
    selected:
      picked: "Selected folder: {name}"
      fallback: "Fallback selection: {count} files (root: {root})"
    warning:
      empty: "Path must not be empty"
      select_error: "Failed to select folder: {msg}"
      copy_error: "Copy failed: please copy manually"
    background:
      label: "Custom background"
      placeholder: "Click to select image file"
      hint: "Supports JPG, PNG, WEBP format"
      selectFile: "Select image"
      clear: "Clear background"
      saved: "Background saved!"
      fix: "Fix"
      refresh: "Refresh"
      autoColorOnRefresh: "Auto-pick color on refresh"
      fixed: "Background successfully fixed"
      fixFailed: "Failed to fix the background"
      refreshFailed: "Failed to refresh the background"
      noCustom: "No custom background to clear"
    colors:
      label: "Theme Color"
      main: "Main Color"
      bg: "Background Color"
      sub: "Sub Color"
      submit: "Apply"
      saved: "Color saved!"
      fromWallpaper: "Pick all 3 colors"
      auto: "Auto"
      autoAria: "Pick {color} from wallpaper"
      editAria: "Edit {color}"
      extractFailed: "Could not read the current wallpaper. Try another background."
zh-CN:
  settings:
    outputPath:
      label: "自定义输出路径"
      aria: "自定义输出路径"
    selectFolder: "选择文件夹"
    save: "保存路径"
    copy: "复制路径"
    copied: "路径已复制"
    clear: "清除"
    saved: "保存成功！"
    language:
      label: "语言"
      hint: "切换语言后应用会自动重新加载"
      english: "英语"
      chinese: "简体中文"
    glass:
      title: "玻璃透明度"
      blur: "玻璃透明度"
      tint: "玻璃染色强度"
    logging:
      label: "写入诊断日志"
      help: "默认关闭，关闭时保留已有日志。即使关闭，崩溃时也会自动保存本次日志。"
      mobileLabel: "收集诊断日志"
      mobileHelp: "默认关闭。基本崩溃诊断仍会保存到本机，不会自动上传。"
      failed: "文件日志：{error}"
      limit: "日志大小上限（KB）"
      limitSave: "保存日志上限"
      limitSaved: "已保存日志上限：{size} KB"
      limitInvalid: "请输入 {min} 到 {max} KB 之间的整数。"
      limitFailed: "无法保存日志上限：{error}"
      share: "分享日志"
      shareCrash: "分享上次崩溃日志"
      shareFailed: "无法分享日志：{error}"
    server:
      label: "渲染服务器"
      host: "监听地址"
      port: "端口"
      invalidPort: "端口必须是 0 到 65535 之间的整数。"
      token: "服务器访问令牌"
      invalidToken: "令牌须为 8–256 个不含空格的可打印 ASCII 字符。"
      tokenHint: "留空会生成 16 位随机令牌，可在启动日志中查看。"
      start: "启动服务器"
      stop: "停止服务器"
      running: "运行中：{url}"
      stopped: "未启动"
      open: "打开 WebUI"
      copy: "复制链接"
      copied: "链接已复制"
      failed: "启动失败：{error}"
    remote:
      label: "远程渲染器"
      hint: "默认用手机本地渲染；连接渲染服务器后改为在服务器上渲染"
      address: "服务器地址"
      placeholder: "192.168.1.10:6787"
      token: "服务器访问令牌（如需要）"
      tokenHint: "请使用可信局域网或 HTTPS。应用重启后需要重新输入令牌。"
      invalidAddress: "请输入不含凭据、查询参数或片段的 HTTP 或 HTTPS 服务器地址。"
      connect: "连接"
      disconnect: "断开"
      connected: "已连接 · v{version}"
      offline: "无法连接：{error}"
      live: "实时连接"
      fallback: "轮询模式"
      noJobs: "暂无任务"
      download: "下载"
      statusQueued: "排队中"
      statusMixing: "混音中"
      statusRunning: "渲染中"
      statusDone: "已完成"
      statusFailed: "失败"
      statusCanceled: "已取消"
    selected:
      picked: "已选择文件夹：{name}"
      fallback: "回退选择：{count} 个文件（根：{root})"
    warning:
      empty: "路径不能为空"
      select_error: "选择文件夹时出错：{msg}"
      copy_error: "复制失败：请手动复制"
    background:
      label: "自定义背景"
      placeholder: "点击选择图片文件"
      hint: "支持 JPG、PNG、WEBP 格式"
      selectFile: "选择图片"
      clear: "清除背景"
      saved: "背景已保存！"
      fix: "固定背景"
      refresh: "刷新背景"
      autoColorOnRefresh: "刷新自动取色"
      fixed: "背景成功固定!"
      fixFailed: "固定背景失败"
      refreshFailed: "刷新背景失败"
      noCustom: "当前没有自定义背景"
    colors:
      label: "主题色"
      main: "主色"
      bg: "背景色"
      sub: "辅色"
      submit: "应用"
      saved: "颜色已保存！"
      fromWallpaper: "一键取3个颜色"
      auto: "自动取色"
      autoAria: "从壁纸自动提取{color}"
      editAria: "编辑{color}"
      extractFailed: "无法读取当前壁纸，请尝试更换背景。"
</i18n>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { open } from '@tauri-apps/plugin-dialog';
import { appConfigDir } from '@tauri-apps/api/path';
import { invoke } from '@tauri-apps/api/core';
import { open as openUrl } from '@tauri-apps/plugin-shell';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';

defineOptions({ name: 'SettingsPanel' });
import { RULES as rules, toast, toastError } from './common';
import { i18n } from './i18n';
import { getSetting, saveSettings } from './settingsStore';
import { glassBlur, glassTint, GLASS_STRENGTH_MIN, GLASS_STRENGTH_MAX, GLASS_STRENGTH_STEP } from './glassSettings';
import {
  configuredRemoteBase, managedServerBase, normalizeServerBase, remoteAccessToken,
  setManagedCredential, setRemoteCredential, type ManagedServerStatus,
} from './renderServerConnection';
import { mainColor, bgColor, subColor, setThemeColors } from './colorStore';
import { isAndroid, isApple, isMobile } from './platform';
import { DEFAULT_LOG_LIMIT_KB, MIN_LOG_LIMIT_KB, MAX_LOG_LIMIT_KB, type LoggingStatus, mobileLoggingStatus, loadMobileLoggingStatus, setMobileLogging, setLogLimit, exportMobileLog } from './logging';
import { OptionSelect, OptionSwitch, OptionTextField } from '@/components/optionControls';
import PlatformColorPicker from './components/PlatformColorPicker.vue';
import { extractThemeColors } from './themeColor.js';
import { backgroundPath, backgroundUrl, customBackgroundUrl as backgroundPreviewUrl, backgroundBusy, autoColorOnRefresh, backgroundColorError, selectCustomBackground, clearCustomBackground, fixCurrentBackground, refreshApiBackground } from './background';

const { t } = useI18n();
const android = isAndroid();
const mobile = isMobile();

async function saveGlassStrength(kind: 'glassBlur' | 'glassTint', value: number | null) {
  if (value === null || !Number.isFinite(value)) return;
  const normalized = Math.min(GLASS_STRENGTH_MAX, Math.max(GLASS_STRENGTH_MIN, value));
  const target = kind === 'glassBlur' ? glassBlur : glassTint;
  target.value = normalized;
  try {
    await saveSettings({ [kind]: normalized });
  } catch (error) {
    target.value = getSetting(kind) ?? 1;
    toastError(error);
  }
}

// Only these two message sets exist; `changeLocale` normalises zh-TW to zh-CN.
const LANGUAGES = computed(() => [
  { value: 'en', title: t('settings.language.english') },
  { value: 'zh-CN', title: t('settings.language.chinese') },
]);
const currentLocale = ref<string>(i18n.global.locale.value);
const savingLocale = ref(false);

async function applyLocale(value: string) {
  savingLocale.value = true;
  try {
    await saveSettings({ locale: value });
    // Labels resolved during setup also need to pick up the new language.
    window.location.reload();
  } catch (error) {
    currentLocale.value = i18n.global.locale.value;
    toastError(error);
  } finally {
    savingLocale.value = false;
  }
}

const outputPath = ref<string>(getSetting('outputPath') || '');
const savingOutputPath = ref(false);
const selectedInfo = ref<string | null>(null);

const selectingBackground = ref(false);
type ThemeColor = 'main' | 'bg' | 'sub';
const extractingColor = ref<ThemeColor | 'all' | null>(null);
const backgroundControlsBusy = computed(() => selectingBackground.value || backgroundBusy.value || extractingColor.value !== null);

async function selectFolder() {
  selectedInfo.value = null;
  try {
    const selected = await open({ directory: true, multiple: false, defaultPath: await appConfigDir() });
    if (selected === null) return;
    const path = Array.isArray(selected) ? selected[0] : selected;
    outputPath.value = path;
    const rootName = path.split(/[\\/]/).pop() || path;
    selectedInfo.value = t('settings.selected.picked', { name: rootName });
  } catch (err: any) {
    toast(t('settings.warning.select_error', { msg: err.message || String(err) }), 'error');
  }
}

async function saveOutputPath() {
  // non_empty returns `true` when valid and an error *string* otherwise — both truthy, so compare explicitly.
  if (rules.non_empty(outputPath.value) !== true) {
    toast(t('settings.warning.empty'), 'warning');
    return;
  }
  savingOutputPath.value = true;
  try {
    await saveSettings({ outputPath: outputPath.value });
    toast(t('settings.saved'), 'success');
  } catch (error) {
    toastError(error);
  } finally {
    savingOutputPath.value = false;
  }
}

async function copyPath() {
  if (!outputPath.value) return;
  try {
    await writeText(outputPath.value);
    toast(t('settings.copied'), 'success');
  } catch {
    toast(t('settings.warning.copy_error'), 'error');
  }
}

async function clearPath() {
  savingOutputPath.value = true;
  try {
    await saveSettings({ outputPath: null });
    outputPath.value = '';
    selectedInfo.value = null;
  } catch (error) {
    toastError(error);
  } finally {
    savingOutputPath.value = false;
  }
}

async function selectBackground() {
  selectingBackground.value = true;
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Image', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }],
      ...(mobile ? {} : { defaultPath: await appConfigDir() }),
    });
    if (selected === null) return;
    const path = Array.isArray(selected) ? selected[0] : selected;
    const ok = await selectCustomBackground(path);
    toast(t(ok ? 'settings.background.saved' : 'settings.background.fixFailed'), ok ? 'success' : 'error');
  } catch (err: any) {
    console.error('Failed to select background:', err);
    toast(String(err), 'error');
  } finally {
    selectingBackground.value = false;
  }
}

async function clearBackground() {
  if (!backgroundPath.value) {
    toast(t('settings.background.noCustom'), 'warning');
    return;
  }
  const ok = await clearCustomBackground();
  toast(t(ok ? 'settings.background.saved' : 'settings.background.fixFailed'), ok ? 'success' : 'error');
}

async function fixBackground() {
  const ok = await fixCurrentBackground();
  toast(t(ok ? 'settings.background.fixed' : 'settings.background.fixFailed'), ok ? 'success' : 'error');
}

async function refreshBackground() {
  const ok = await refreshApiBackground();
  if (ok && backgroundColorError.value) toast(t('settings.colors.extractFailed'), 'error');
  else toast(t(ok ? 'settings.background.saved' : 'settings.background.refreshFailed'), ok ? 'success' : 'error');
}

// ===== Theme colours =====
// Drafts are edited in the picker and only committed to the store on "Apply",
// so dragging the picker doesn't repaint the whole app on every frame.
const tempMainColor = ref(mainColor.value);
const tempBgColor = ref(bgColor.value);
const tempSubColor = ref(subColor.value);
// Refreshing can apply a new accent outside the picker. Show that actual value
// in the preview so a later Apply cannot accidentally restore the old colour.
watch(mainColor, (color) => { tempMainColor.value = color; });
watch(bgColor, (color) => { tempBgColor.value = color; });
watch(subColor, (color) => { tempSubColor.value = color; });
let colorEditVersion = 0;
watch([tempMainColor, tempBgColor, tempSubColor], () => { colorEditVersion++; }, { flush: 'sync' });

async function saveColor(colorKey: 'mainColor' | 'bgColor' | 'subColor', value: string) {
  try {
    await setThemeColors({ [colorKey]: value });
    toast(t('settings.colors.saved'), 'success');
  } catch (error) {
    toastError(error);
  }
}

function confirmColor(type: 'main' | 'bg' | 'sub') {
  if (type === 'main') saveColor('mainColor', tempMainColor.value);
  else if (type === 'bg') saveColor('bgColor', tempBgColor.value);
  else saveColor('subColor', tempSubColor.value);
}

async function useWallpaperColor(type: ThemeColor | 'all' = 'all') {
  const source = backgroundUrl.value;
  if (!source || backgroundControlsBusy.value) return;
  extractingColor.value = type;
  const editVersion = colorEditVersion;
  try {
    const colors = await extractThemeColors(source, bgColor.value, type === 'all');
    if (editVersion !== colorEditVersion || source !== backgroundUrl.value) return;
    await setThemeColors({
      ...((type === 'all' || type === 'main') && { mainColor: colors.main }),
      ...((type === 'all' || type === 'bg') && { bgColor: colors.bg }),
      ...((type === 'all' || type === 'sub') && { subColor: colors.sub }),
    });
    toast(t('settings.colors.saved'), 'success');
  } catch (error) {
    console.error('Wallpaper color extraction failed', error);
    toast(t('settings.colors.extractFailed'), 'error');
  } finally {
    extractingColor.value = null;
  }
}

// ===== Render server (desktop) =====
// Started in-process by Tauri: the HTTP handler only queues jobs and spawns the
// same `render` child the GUI task queue uses.
const serverHost = ref(getSetting('serverHost') || '127.0.0.1');
const serverPort = ref(getSetting('serverPort') ?? 6787);
const serverConnectHost = ref<string>();
const serverToken = ref('');
const serverRunning = ref(false);
const serverBusy = ref(false);
const serverError = ref('');

const serverUrl = computed(() => `${managedServerBase({
  host: serverHost.value, connectHost: serverConnectHost.value, port: serverPort.value,
})}/`);

async function refreshServer() {
  try {
    const status = await invoke<ManagedServerStatus>('render_server_status');
    serverRunning.value = status.running;
    serverConnectHost.value = status.connectHost;
    if (status.running) {
      serverHost.value = status.host;
      serverPort.value = status.port;
    } else {
      setManagedCredential();
    }
  } catch {
    /* command unavailable on older builds */
  }
}

async function startServer() {
  if (serverBusy.value) return;
  serverBusy.value = true;
  serverError.value = '';
  try {
    const port = Number(serverPort.value);
    if (!Number.isInteger(port) || port < 0 || port > 65535) throw new Error(t('settings.server.invalidPort'));
    const host = serverHost.value.trim() || '127.0.0.1';
    const accessToken = serverToken.value || undefined;
    if (accessToken && (accessToken.length < 8 || accessToken.length > 256 || /[^!-~]/.test(accessToken))) {
      throw new Error(t('settings.server.invalidToken'));
    }
    await saveSettings({ serverHost: host, serverPort: port });
    const status = await invoke<ManagedServerStatus>('start_render_server', { host, port, accessToken });
    setManagedCredential(status, accessToken);
    serverToken.value = '';
    serverRunning.value = status.running;
    serverConnectHost.value = status.connectHost;
    serverHost.value = status.host;
    serverPort.value = status.port;
    toast(t('settings.server.running', { url: serverUrl.value }), 'success');
  } catch (e) {
    serverError.value = String((e as Error)?.message || e);
    toastError(serverError.value);
  } finally {
    serverBusy.value = false;
  }
}

async function stopServer() {
  serverBusy.value = true;
  try {
    await invoke('stop_render_server');
    setManagedCredential();
    serverConnectHost.value = undefined;
    serverRunning.value = false;
  } catch (e) {
    toastError(e);
  } finally {
    serverBusy.value = false;
  }
}

async function openServerWebUI() {
  try {
    await openUrl(serverUrl.value);
  } catch (e) {
    toastError(e);
  }
}

async function copyServerUrl() {
  try {
    await navigator.clipboard.writeText(serverUrl.value);
    toast(t('settings.server.copied'), 'success');
  } catch {
    toastError(t('settings.server.copy'));
  }
}

// ===== Remote renderer (mobile) =====
const remoteAddress = ref(getSetting('remoteRenderer') || '192.168.1.10:6787');
const remoteToken = ref('');
const remoteConnected = ref(!!configuredRemoteBase());
const remoteBusy = ref(false);
const remoteVersion = ref('');
const remoteError = ref('');
const remoteBase = computed(() => normalizeServerBase(remoteAddress.value));
watch(remoteBase, () => { remoteToken.value = ''; }, { flush: 'sync' });

async function connectRemote() {
  if (remoteBusy.value) return;
  const base = remoteBase.value;
  if (!base) {
    remoteError.value = t('settings.remote.invalidAddress');
    return;
  }
  remoteBusy.value = true;
  remoteError.value = '';
  remoteVersion.value = '';
  const accessToken = remoteToken.value || remoteAccessToken(base);
  try {
    const status = await invoke<{ version?: string }>('remote_status', { base, accessToken });
    // Auto-connect remains available for older, unauthenticated servers. An
    // authenticated connection ends when the app's memory is cleared.
    await saveSettings({ remoteRenderer: base, remoteConnected: !accessToken });
    setRemoteCredential(base, accessToken);
    remoteToken.value = '';
    remoteVersion.value = status.version || '?';
    remoteConnected.value = true;
  } catch (e) {
    remoteError.value = String((e as Error)?.message || e);
    remoteConnected.value = false;
    setRemoteCredential('');
    await saveSettings({ remoteConnected: false });
  } finally {
    remoteBusy.value = false;
  }
}

async function disconnectRemote() {
  remoteConnected.value = false;
  remoteToken.value = '';
  remoteVersion.value = '';
  remoteError.value = '';
  setRemoteCredential('');
  await saveSettings({ remoteConnected: false });
}

const desktopLoggingStatus = ref<LoggingStatus>();
const loggingStatus = computed(() => mobile ? mobileLoggingStatus.value : desktopLoggingStatus.value);
const loggingChecked = ref(false);
const loggingBusy = ref(false);
const loggingError = ref('');
const logLimitInput = ref(String(DEFAULT_LOG_LIMIT_KB));
const logLimitBusy = ref(false);
const logLimitError = ref('');
const logLimitSaved = ref<number>();
const shareLogBusy = ref(false);
const shareLogError = ref('');

async function refreshLoggingStatus() {
  try {
    const status = mobile
      ? await loadMobileLoggingStatus()
      : (desktopLoggingStatus.value = await invoke<LoggingStatus>('desktop_logging_status'));
    loggingChecked.value = status.enabled;
    logLimitInput.value = String(status.maxKb);
  } catch (error) {
    loggingError.value = String(error);
  }
}

async function toggleLogging(enabled: boolean | null) {
  if (loggingBusy.value || logLimitBusy.value || !loggingStatus.value || enabled === null) return;
  loggingBusy.value = true;
  loggingError.value = '';
  loggingChecked.value = enabled;
  try {
    if (mobile) {
      await setMobileLogging(enabled);
    } else {
      desktopLoggingStatus.value = await invoke<LoggingStatus>('desktop_set_logging', { enabled });
    }
  } catch (error) {
    loggingError.value = String(error);
  } finally {
    loggingChecked.value = loggingStatus.value?.enabled ?? false;
    loggingBusy.value = false;
  }
}

function updateLogLimit(value: string) {
  logLimitInput.value = value;
  logLimitError.value = '';
  logLimitSaved.value = undefined;
}

async function saveLogLimit() {
  if (loggingBusy.value || logLimitBusy.value || !loggingStatus.value) return;
  const input = logLimitInput.value.trim();
  const maxKb = Number(input);
  logLimitSaved.value = undefined;
  if (!/^\d+$/.test(input) || !Number.isInteger(maxKb) || maxKb < MIN_LOG_LIMIT_KB || maxKb > MAX_LOG_LIMIT_KB) {
    logLimitError.value = t('settings.logging.limitInvalid', { min: MIN_LOG_LIMIT_KB, max: MAX_LOG_LIMIT_KB });
    return;
  }

  logLimitBusy.value = true;
  logLimitError.value = '';
  try {
    const actualKb = await setLogLimit(maxKb);
    logLimitInput.value = String(actualKb);
    if (desktopLoggingStatus.value) desktopLoggingStatus.value.maxKb = actualKb;
    logLimitSaved.value = actualKb;
  } catch (error) {
    logLimitError.value = t('settings.logging.limitFailed', { error: String(error) });
  } finally {
    logLimitBusy.value = false;
  }
}

async function shareLog() {
  if (shareLogBusy.value || !loggingStatus.value) return;
  shareLogBusy.value = true;
  shareLogError.value = '';
  try {
    await exportMobileLog(mobileLoggingStatus.value?.previousCrash === true);
  } catch (error) {
    shareLogError.value = t('settings.logging.shareFailed', { error: String(error) });
  } finally {
    shareLogBusy.value = false;
  }
}

const autoColorChecked = ref(autoColorOnRefresh.value);
const savingAutoColor = ref(false);
async function setAutoColor(value: boolean | null) {
  if (value === null || savingAutoColor.value) return;
  savingAutoColor.value = true;
  autoColorChecked.value = value;
  try {
    await saveSettings({ autoColorOnRefresh: value });
    autoColorOnRefresh.value = value;
  } catch (error) {
    autoColorChecked.value = autoColorOnRefresh.value;
    toastError(error);
  } finally {
    savingAutoColor.value = false;
  }
}

onMounted(() => {
  if (mobile) {
    // Reconnect only to an unauthenticated server saved by the user or to an
    // authenticated server that still has its token in this app session.
    if (remoteConnected.value) void connectRemote();
  } else {
    void refreshServer();
  }
  void refreshLoggingStatus();
});

</script>

<template>
  <div class="settings-container" :class="{ 'is-ios': mobile && isApple() }">
    <div class="settings-scroll">
      <!-- Language is also available on mobile. -->
      <div class="md3-card glass fluent-glass" v-glass>
        <div v-if="android" class="card-label">{{ t('settings.language.label') }}</div>
        <OptionSelect
          v-model="currentLocale"
          :items="LANGUAGES"
          item-title="title"
          item-value="value"
          :label="t('settings.language.label')"
          :hint="android ? t('settings.language.hint') : undefined"
          :persistent-hint="android"
          :hide-details="android ? undefined : 'auto'"
          density="compact"
          variant="outlined"
          :disabled="savingLocale"
          @update:model-value="applyLocale" />
      </div>

      <div class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.glass.title') }}</div>
        <div class="slider-header"><span class="slider-val">{{ `${(glassBlur * 100).toFixed(1)}%` }}</span></div>
        <v-slider :model-value="glassBlur" :aria-label="t('settings.glass.blur')" :min="GLASS_STRENGTH_MIN" :max="GLASS_STRENGTH_MAX" :step="GLASS_STRENGTH_STEP" hide-details color="primary" @update:model-value="saveGlassStrength('glassBlur', $event)" />
        <div class="card-label mt-3">{{ t('settings.glass.tint') }}</div>
        <div class="slider-header"><span class="slider-val">{{ `${(glassTint * 100).toFixed(1)}%` }}</span></div>
        <v-slider :model-value="glassTint" :aria-label="t('settings.glass.tint')" :min="GLASS_STRENGTH_MIN" :max="GLASS_STRENGTH_MAX" :step="GLASS_STRENGTH_STEP" hide-details color="primary" @update:model-value="saveGlassStrength('glassTint', $event)" />
      </div>

      <div class="md3-card glass fluent-glass" v-glass>
        <OptionSwitch
          :model-value="loggingChecked"
          :label="t(mobile ? 'settings.logging.mobileLabel' : 'settings.logging.label')"
          :disabled="loggingBusy || logLimitBusy || !loggingStatus"
          hide-details
          @update:model-value="toggleLogging" />
        <p v-if="!mobile && loggingStatus?.path" class="server-status">{{ loggingStatus.path }}</p>
        <p class="server-status">{{ t(mobile ? 'settings.logging.mobileHelp' : 'settings.logging.help') }}</p>
        <p v-if="loggingError || loggingStatus?.startupError" class="server-status bad" role="status">
          {{ t('settings.logging.failed', { error: loggingError || loggingStatus?.startupError }) }}
        </p>

        <form class="log-limit-form" @submit.prevent="saveLogLimit">
          <OptionTextField
            :model-value="logLimitInput"
            :label="t('settings.logging.limit')"
            :error-messages="logLimitError"
            :disabled="logLimitBusy || !loggingStatus"
            autocomplete="off"
            inputmode="numeric"
            density="compact"
            variant="outlined"
            hide-details="auto"
            @update:model-value="updateLogLimit" />
          <div class="server-actions">
            <v-btn
              type="submit"
              color="primary"
              variant="tonal"
              :disabled="loggingBusy || logLimitBusy || !loggingStatus">
              {{ t('settings.logging.limitSave') }}
            </v-btn>
            <v-btn
              v-if="mobile"
              type="button"
              variant="tonal"
              prepend-icon="mdi-share-variant"
              :disabled="shareLogBusy || !loggingStatus"
              @click="shareLog">
              {{ t(mobileLoggingStatus?.previousCrash ? 'settings.logging.shareCrash' : 'settings.logging.share') }}
            </v-btn>
          </div>
          <p v-if="logLimitSaved !== undefined" class="server-status ok" role="status">
            {{ t('settings.logging.limitSaved', { size: logLimitSaved }) }}
          </p>
          <p v-if="shareLogError" class="server-status bad" role="status">{{ shareLogError }}</p>
        </form>
      </div>

      <!-- Render server: desktop only (phones cannot host renders) -->
      <div v-if="!mobile" class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.server.label') }}</div>
        <div :class="{ 'option-grid': !android }">
          <OptionTextField
            v-model="serverHost"
            :label="t('settings.server.host')"
            hide-details="auto"
            density="compact"
            variant="outlined"
            :disabled="serverRunning || serverBusy" />
          <OptionTextField
            v-model.number="serverPort"
            :label="t('settings.server.port')"
            type="number"
            density="compact"
            variant="outlined"
            hide-details
            :disabled="serverRunning || serverBusy" />
        </div>
        <OptionTextField
          v-if="!serverRunning"
          v-model="serverToken"
          :label="t('settings.server.token')"
          type="password"
          autocomplete="off"
          density="compact"
          variant="outlined"
          hide-details
          class="mt-2"
          :disabled="serverBusy"
          @keyup.enter="startServer" />
        <p v-if="!serverRunning" class="server-hint">{{ t('settings.server.tokenHint') }}</p>
        <div class="server-actions">
          <v-btn
            v-if="!serverRunning"
            color="primary"
            prepend-icon="mdi-play"
            :loading="serverBusy"
            @click="startServer">
            {{ t('settings.server.start') }}
          </v-btn>
          <v-btn
            v-else
            color="error"
            variant="tonal"
            prepend-icon="mdi-stop"
            :loading="serverBusy"
            @click="stopServer">
            {{ t('settings.server.stop') }}
          </v-btn>
          <v-btn
            variant="tonal"
            prepend-icon="mdi-open-in-new"
            :disabled="!serverRunning"
            @click="openServerWebUI">
            {{ t('settings.server.open') }}
          </v-btn>
          <v-btn
            variant="text"
            prepend-icon="mdi-content-copy"
            :disabled="!serverRunning"
            @click="copyServerUrl">
            {{ t('settings.server.copy') }}
          </v-btn>
        </div>
        <p v-if="serverRunning" class="server-status">{{ t('settings.server.running', { url: serverUrl }) }}</p>
        <p v-else class="server-status">{{ t('settings.server.stopped') }}</p>
      </div>

      <!-- Remote renderer: mobile only. Local GPU rendering is the default; once
           connected the phone renders on the server instead. This has nothing to
           do with the WebUI. -->
      <div v-if="mobile" class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.remote.label') }}</div>
        <p v-if="android" class="server-hint">{{ t('settings.remote.hint') }}</p>
        <OptionTextField
          v-model="remoteAddress"
          :label="t('settings.remote.address')"
          :placeholder="t('settings.remote.placeholder')"
          density="compact"
          variant="outlined"
          hide-details
          class="mt-2"
          :disabled="remoteConnected || remoteBusy"
          @keyup.enter="connectRemote" />
        <OptionTextField
          v-if="!remoteConnected"
          v-model="remoteToken"
          :label="t('settings.remote.token')"
          type="password"
          autocomplete="off"
          density="compact"
          variant="outlined"
          hide-details
          class="mt-2"
          :disabled="remoteBusy"
          @keyup.enter="connectRemote" />
        <p v-if="!remoteConnected" class="server-hint">{{ t('settings.remote.tokenHint') }}</p>
        <div class="server-actions">
          <v-btn
            color="primary"
            variant="flat"
            prepend-icon="mdi-lan-connect"
            :loading="remoteBusy"
            :disabled="remoteConnected || !remoteAddress"
            @click="connectRemote">
            {{ t('settings.remote.connect') }}
          </v-btn>
          <v-btn
            variant="tonal"
            prepend-icon="mdi-lan-disconnect"
            :disabled="!remoteConnected"
            @click="disconnectRemote">
            {{ t('settings.remote.disconnect') }}
          </v-btn>
        </div>
        <p v-if="remoteConnected" class="server-status ok">{{ t('settings.remote.connected', { version: remoteVersion }) }}</p>
        <p v-else-if="remoteError" class="server-status bad">{{ t('settings.remote.offline', { error: remoteError }) }}</p>
      </div>

      <!-- Output Path (desktop only: mobile render output is fixed to the app data dir) -->
      <div v-if="!mobile" class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.outputPath.label') }}</div>
        <OptionTextField
          v-model="outputPath"
          :label="t('settings.outputPath.label')"
          :rules="[rules.non_empty]"
          clearable
          density="compact"
          hide-details="auto"
          variant="outlined"
          append-icon="mdi-folder-open"
          @click:append="selectFolder"
        />
        <div v-if="selectedInfo" class="hint-text">{{ selectedInfo }}</div>
        <div class="card-actions">
          <v-btn variant="tonal" color="primary" @click="selectFolder">
            <v-icon icon="mdi-folder-outline" size="18" class="mr-1" />
            <span>{{ t('settings.selectFolder') }}</span>
          </v-btn>
          <v-btn color="primary" :loading="savingOutputPath" @click="saveOutputPath">
            <v-icon icon="mdi-content-save-outline" size="18" class="mr-1" />
            <span>{{ t('settings.save') }}</span>
          </v-btn>
          <v-btn variant="text" :disabled="!outputPath" :title="t('settings.copy')" @click="copyPath">
            <v-icon icon="mdi-content-copy" size="18" />
          </v-btn>
          <v-btn variant="text" :disabled="!outputPath || savingOutputPath" :title="t('settings.clear')" @click="clearPath">
            <v-icon icon="mdi-close" size="18" />
          </v-btn>
        </div>
      </div>

      <!-- Background -->
      <div class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.background.label') }}</div>
        <div v-if="backgroundPreviewUrl" class="bg-preview">
          <img :src="backgroundPreviewUrl" alt="Background preview" class="preview-img" />
        </div>
        <div v-else class="blur-glass bg-preview empty">{{ t('settings.background.noCustom') }}</div>

        <div class="card-actions">
          <v-btn variant="tonal" color="primary" :disabled="backgroundControlsBusy" :loading="selectingBackground" @click="selectBackground">
            <v-icon icon="mdi-image-outline" size="18" class="mr-1" />
            <span>{{ t('settings.background.selectFile') }}</span>
          </v-btn>
          <v-btn variant="tonal" color="primary" :disabled="backgroundControlsBusy" @click="fixBackground">
            <v-icon icon="mdi-pin-outline" size="18" class="mr-1" />
            <span>{{ t('settings.background.fix') }}</span>
          </v-btn>
          <v-btn variant="tonal" color="primary" :disabled="backgroundControlsBusy" @click="refreshBackground">
            <v-icon icon="mdi-refresh" size="18" class="mr-1" />
            <span>{{ t('settings.background.refresh') }}</span>
          </v-btn>
          <v-btn variant="text" :disabled="!backgroundPath || backgroundControlsBusy" :title="t('settings.background.clear')" @click="clearBackground">
            <v-icon icon="mdi-close" size="18" />
          </v-btn>
        </div>
        <OptionSwitch :model-value="autoColorChecked" :label="t('settings.background.autoColorOnRefresh')"
          :disabled="backgroundControlsBusy || savingAutoColor" color="primary" hide-details class="mt-2"
          @update:model-value="setAutoColor" />
      </div>

      <!-- Theme colours -->
      <div class="md3-card glass fluent-glass" v-glass>
        <div class="card-label">{{ t('settings.colors.label') }}</div>
        <div class="card-actions">
          <v-btn variant="tonal" color="primary" prepend-icon="mdi-palette"
            :loading="extractingColor === 'all'" :disabled="!backgroundUrl || backgroundControlsBusy"
            @click="useWallpaperColor('all')">{{ t('settings.colors.fromWallpaper') }}</v-btn>
        </div>
        <div class="color-row" :class="{ 'option-grid': !android }">
          <div class="color-item">
            <span class="color-label">{{ t('settings.colors.main') }}</span>
            <PlatformColorPicker v-model="tempMainColor" class="theme-color-picker"
              :label="t('settings.colors.editAria', { color: t('settings.colors.main') })" />
            <v-btn variant="tonal" color="primary" size="small" class="auto-color-btn"
              :loading="extractingColor === 'main'" :disabled="!backgroundUrl || backgroundControlsBusy"
              :aria-label="t('settings.colors.autoAria', { color: t('settings.colors.main') })"
              @click="useWallpaperColor('main')">
              <v-icon icon="mdi-auto-fix" size="16" class="mr-1" />
              <span>{{ t('settings.colors.auto') }}</span>
            </v-btn>
            <v-btn variant="tonal" color="primary" size="small" @click="confirmColor('main')">
              <v-icon icon="mdi-check" size="16" class="mr-1" />
              <span>{{ t('settings.colors.submit') }}</span>
            </v-btn>
          </div>

          <div class="color-item">
            <span class="color-label">{{ t('settings.colors.bg') }}</span>
            <PlatformColorPicker v-model="tempBgColor" class="theme-color-picker"
              :label="t('settings.colors.editAria', { color: t('settings.colors.bg') })" />
            <v-btn variant="tonal" color="primary" size="small" class="auto-color-btn"
              :loading="extractingColor === 'bg'" :disabled="!backgroundUrl || backgroundControlsBusy"
              :aria-label="t('settings.colors.autoAria', { color: t('settings.colors.bg') })"
              @click="useWallpaperColor('bg')">
              <v-icon icon="mdi-auto-fix" size="16" class="mr-1" />
              <span>{{ t('settings.colors.auto') }}</span>
            </v-btn>
            <v-btn variant="tonal" color="primary" size="small" @click="confirmColor('bg')">
              <v-icon icon="mdi-check" size="16" class="mr-1" />
              <span>{{ t('settings.colors.submit') }}</span>
            </v-btn>
          </div>

          <div class="color-item">
            <span class="color-label">{{ t('settings.colors.sub') }}</span>
            <PlatformColorPicker v-model="tempSubColor" class="theme-color-picker"
              :label="t('settings.colors.editAria', { color: t('settings.colors.sub') })" />
            <v-btn variant="tonal" color="primary" size="small" class="auto-color-btn"
              :loading="extractingColor === 'sub'" :disabled="!backgroundUrl || backgroundControlsBusy"
              :aria-label="t('settings.colors.autoAria', { color: t('settings.colors.sub') })"
              @click="useWallpaperColor('sub')">
              <v-icon icon="mdi-auto-fix" size="16" class="mr-1" />
              <span>{{ t('settings.colors.auto') }}</span>
            </v-btn>
            <v-btn variant="tonal" color="primary" size="small" @click="confirmColor('sub')">
              <v-icon icon="mdi-check" size="16" class="mr-1" />
              <span>{{ t('settings.colors.submit') }}</span>
            </v-btn>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-container {
  width: 100%;
  max-width: 720px;
  margin: 0 auto;
  padding: 24px;
  height: calc(100vh - var(--v-layout-top, 0px) - var(--v-layout-bottom, 0px));
  height: calc(100dvh - var(--v-layout-top, 0px) - var(--v-layout-bottom, 0px));
  min-height: 0;
  display: flex;
  flex-direction: column;
}

/* Override App.vue's generic full-viewport page minimum. On phones the inner
   scroller must end above the bottom bar so the last (secondary) colour fits. */
.settings-container.page-view {
  min-height: 0;
}

.settings-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.md3-card {
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  /* Cards live in a fixed-height scrolling flex column; without this they are
     shrunk to fit the viewport and their buttons spill under the next card. */
  flex-shrink: 0;
}

.is-ios .settings-scroll > .md3-card {
  -webkit-backdrop-filter: none;
  backdrop-filter: none;
  background: rgba(var(--bg-color-rgb), clamp(0, calc(.34 * var(--glass-tint-strength, 1)), 1));
}

.card-label {
  font-size: 11px;
  font-weight: 700;
  color: rgba(var(--main-color-rgb), 0.8);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.card-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}

.hint-text {
  font-size: 12px;
  font-weight: 600;
  color: var(--sub-color);
}

/* ===== Background Preview ===== */
.bg-preview {
  width: 100%;
  max-width: 360px;
  height: 140px;
  border-radius: 16px;
  overflow: hidden;
}
.bg-preview.empty {
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  color: rgba(var(--main-color-rgb), 0.4);
}
.preview-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

/* ===== Theme colours ===== */
.color-row.option-grid {
  display: grid;
  --option-column-min: 260px;
}
.color-row.option-grid .color-item {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 8px;
  min-inline-size: 0;
}
.color-row.option-grid .color-label { min-inline-size: 0; overflow-wrap: anywhere; }
.color-row.option-grid .theme-color-picker { justify-self: end; }
.color-row.option-grid .color-item > .v-btn { justify-self: start; min-inline-size: 0; }
.color-row {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.color-item {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: nowrap;
}
.color-label {
  min-width: 100px;
  flex: 1;
  color: var(--main-color);
  font-weight: 500;
}
/* ===== Responsive ===== */
@media (max-width: 600px) {
  .settings-container {
    padding: 16px;
  }
  .color-item {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
  }
  .color-label {
    min-width: 0;
  }
  .theme-color-picker {
    justify-self: end;
  }
  .auto-color-btn {
    justify-self: end;
  }
  .color-item > .v-btn {
    min-height: 36px;
  }
}
.server-hint {
  margin: -2px 0 10px;
  font-size: 0.78rem;
  opacity: 0.65;
  line-height: 1.5;
}
.log-limit-form {
  margin-top: 12px;
}
.server-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 12px;
}
.server-status {
  margin: 12px 0 0;
  font-size: 0.78rem;
  opacity: 0.75;
  word-break: break-all;
}
.server-status.ok { color: #6ee7a8; }
.live-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin: 10px 0 0;
  font-size: 0.74rem;
  opacity: 0.75;
}
.live-pill .dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: #ffcf6e;
}
.live-pill .dot.live {
  background: #6ee7a8;
  box-shadow: 0 0 8px rgba(110, 231, 168, 0.8);
}
.remote-jobs {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
}
.remote-job {
  padding: 9px 0;
}
.remote-job + .remote-job {
  border-top: 1px solid rgba(255, 255, 255, 0.07);
}
.remote-job-head {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  align-items: baseline;
}
.remote-job-name {
  font-size: 0.86rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.remote-job-state {
  flex: none;
  font-size: 0.68rem;
  padding: 1px 7px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  opacity: 0.8;
}
.remote-job-state.done { color: #6ee7a8; }
.remote-job-state.failed,
.remote-job-state.canceled { color: #ff8f8f; }
.remote-job-meta {
  display: flex;
  justify-content: space-between;
  font-size: 0.7rem;
  opacity: 0.6;
  margin-top: 3px;
}
.remote-job-error {
  font-size: 0.72rem;
  color: #ff8f8f;
  word-break: break-word;
  margin-top: 4px;
}
.remote-job-link {
  display: inline-block;
  margin-top: 5px;
  font-size: 0.76rem;
  color: var(--main-color, #8ab4ff);
  text-decoration: none;
}
.server-status.bad { color: #ff8f8f; }
</style>
