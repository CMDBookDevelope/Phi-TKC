<i18n>
  en:
    already-running: Phi TKC is already running

    prev-step: Previous
    next-step: Next
    steps:
      choose: 'Choose the chart'
      config: 'Configure chart'
      options: 'Render options'
      render: 'Render'

    choose:
      archive: Archive
      folder: Folder
      filter-name: Chart file

    chart-file: Chart file
    choose-drop: Drag and drop chart file here
    parsing: Parsing chart...

    chart-name: Chart name
    charter: Charter
    composer: Composer
    illustrator: Illustrator
    level: Level
    dim: Background dim
    hold_cover: Hold Head Partial Cover

    tip: Tip
    tip-placeholder: Leave empty to choose randomly

    width: Width
    height: Height

    file:
      title: File
      chart: Chart file (empty for default)
      music: Music (empty for default)
      illustration: Illustration (empty for default)

    preview: Preview
    render: Render
    play: Play
    play-fps-hint: Hold Play to show FPS
    play-fps-desktop-hint: Right-click Play to show FPS

    render-started: Rendering has started!
    see-tasks: See tasks
    next-chart: Render Next Chart
    render-status: 'Progress: {progress}% | FPS: {fps} | ETA: {estimate}'
    render-waiting: Waiting for the render queue...
    render-loading: Loading chart...
    render-mixing: Mixing audio...
    render-mixing-progress: 'Mixing audio: {progress}%'
    render-finalizing: Finalizing output…
    render-done: 'Render finished in {duration}'
    render-canceled: Render canceled
    render-failed: Render failed — see the task list for details
    duration: Duration
    output-resolution: Video resolution
    rhythm-analysis: Rhythm Analysis
    rhythm-off: Off
    rhythm-beats-only: BPM and beat guides only
    rhythm-speed: Speed

    remote-submitted: 'Sent to the render server (job {id})'

  zh-CN:
    already-running: Phi TKC 已经在运行

    prev-step: 上一步
    next-step: 下一步
    steps:
      choose: '选择谱面'
      config: '配置谱面'
      options: '渲染参数'
      render: '渲染视频'

    choose:
      archive: 压缩包
      folder: 文件夹
      filter-name: 谱面文件

    chart-file: 谱面文件
    choose-drop: 拖拽谱面文件到此处
    parsing: 解析谱面中...

    chart-name: 谱面名
    charter: 谱师
    composer: 曲师
    illustrator: 画师
    level: 难度
    dim: 背景昏暗程度
    hold_cover: Hold 头部遮罩

    tip: Tip
    tip-placeholder: 留空则随机选择

    width: 宽
    height: 高

    file:
      title: 文件
      chart: 谱面文件（留空则使用默认）
      music: 音乐（留空则使用默认）
      illustration: 插画（留空则使用默认）

    preview: 演示
    render: 渲染
    play: 游玩
    play-fps-hint: 长按游玩显示帧率
    play-fps-desktop-hint: 右键游玩显示帧率

    render-started: 视频开始渲染了！
    see-tasks: 查看任务列表
    next-chart: 渲染下一个谱面
    render-status: '进度：{progress}% | FPS: {fps} | 预计：{estimate}'
    render-waiting: 等待渲染队列…
    render-loading: 正在加载谱面…
    render-mixing: 正在混音…
    render-mixing-progress: '正在混音：{progress}%'
    render-finalizing: 正在封装或保存…
    render-done: '渲染完成，耗时 {duration}'
    render-canceled: 渲染已取消
    render-failed: 渲染失败，详情请查看任务列表
    duration: 耗时
    output-resolution: 视频分辨率
    rhythm-analysis: 节奏解析
    rhythm-off: 关闭
    rhythm-beats-only: 仅 BPM 与逐拍参考线
    rhythm-speed: 流速

    remote-submitted: 已提交到渲染服务器（任务 {id}）

</i18n>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick, watch } from 'vue';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { toastError, toast, anyFilter, isString, RULES } from './common';
import type { ChartInfo, RenderConfig, Task } from './model';
import { rhythmNoteNames, rhythmOutputResolution, withRhythmDefaults } from './rhythmConfig';
import { VForm } from 'vuetify/components';
import ConfigView from './components/ConfigView.vue';
import RenderActionChevron from './components/RenderActionChevron.vue';
import RenderProgressBar from './components/RenderProgressBar.vue';
import moment from 'moment';
import * as dialog from '@tauri-apps/plugin-dialog';
import { isIpad, isMobile } from './platform';
import { getSetting } from './settingsStore';
import { configuredRemoteBase, remoteAccessToken } from './renderServerConnection';
import { renderStepIndex, renderWorkbenchActive } from './appState';

const mobile = isMobile();
const ipad = isIpad();
// Keep the normal tablet layout in portrait. Only narrow split views and
// narrow desktop windows fall back to the original step layout.
const compactLayout = window.matchMedia(ipad ? '(max-width: 599px)' : '(max-width: 663px)');
const compactWorkbench = ref(compactLayout.matches);
function updateCompactWorkbench(event: MediaQueryListEvent) {
  compactWorkbench.value = event.matches;
}
onMounted(() => compactLayout.addEventListener('change', updateCompactWorkbench));
onUnmounted(() => compactLayout.removeEventListener('change', updateCompactWorkbench));
const workbenchEnabled = computed(() => (!mobile || ipad) && !compactWorkbench.value);

const { t } = useI18n();

// Polling `get_tasks` is the only reliable progress source: the Rust backend never
// emitted the `render-msg` / `render-progress` / `render-done` events these listeners
// used to wait for, so live progress was always empty.
let disposed = false;
let unlistenDrag: (() => void) | null = null;

if (!(await invoke('is_the_only_instance'))) {
  await dialog.message(t('already-running'));
  await invoke('exit_program');
}

const router = useRouter();

const steps = ['choose', 'config', 'options', 'render'];
const stepIndex = ref(1),
  step = computed(() => steps[stepIndex.value - 1]);
const previousStep = ref('choose');
watch(step, (_next, prev) => {
  if (prev) previousStep.value = prev;
});
watch(stepIndex, (index) => { renderStepIndex.value = index > 1 ? index - 2 : null; }, { immediate: true });
onUnmounted(() => {
  renderStepIndex.value = null;
  renderWorkbenchActive.value = false;
});

const workbenchActive = computed(() => workbenchEnabled.value && step.value === 'options');
const chartConfigActive = computed(() => step.value === 'config' || workbenchActive.value);
const wheelExpanded = ref(false);
watch(workbenchActive, (active) => {
  renderWorkbenchActive.value = active;
  if (!active) wheelExpanded.value = false;
}, { immediate: true });

const chartInfo = ref<ChartInfo>();
const chartPath = ref('');
let renderTaskId: number | null = null;
const submittedConfig = ref<RenderConfig>();
const submittedResolution = computed(() => submittedConfig.value ? rhythmOutputResolution(submittedConfig.value).join(' × ') : '');
const submittedRhythm = computed(() => {
  if (!submittedConfig.value?.rhythmAnalysis) return t('rhythm-off');
  return rhythmNoteNames(submittedConfig.value).join(' + ') || t('rhythm-beats-only');
});

const choosingChart = ref(false),
  parsingChart = ref(false);

async function chooseChart(folder?: boolean) {
  if (choosingChart.value) return;
  choosingChart.value = true;
  try {
    // Native mobile pickers import files/trees while the provider permission
    // is active, returning stable local paths for parsing and queued rendering.
    let file = folder
      ? mobile
        ? await invoke<string | null>('pick_chart_folder')
        : await dialog.open({ directory: true })
      : mobile
        ? await invoke<string | null>('pick_chart')
        : await dialog.open({
                filters: [
                  {
                    name: t('choose.filter-name'),
                    extensions: ['zip', 'pez', 'json'],
                  },
                  anyFilter(),
                ],
              });
    if (!file) return;
    await loadChart(file as string);
  } catch (e) {
    // Cancelling the system picker is a normal outcome, not an error.
    if (!/cancel/i.test(String(e))) toastError(e);
  } finally {
    choosingChart.value = false;
  }
}

let stepTransitionSeq = 0;
function waitForPaint(): Promise<void> {
  return new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
  });
}

async function loadChart(file: string) {
  if (!file) return;
  try {
    parsingChart.value = true;
    chartPath.value = file;
    renderTaskId = null;
    renderProgress.value = undefined;
    renderDuration.value = undefined;
    chartInfo.value = (await invoke('parse_chart', { path: file })) as ChartInfo;
    // Show the illustration immediately instead of waiting for the first task
    // update: covers live inside the chart archive and must be extracted first.
    try {
      const cover = await invoke<string>('load_chart_illustration', {
        path: file,
        illustration: chartInfo.value.illustration,
      });
      renderCover.value = cover || null;
    } catch {
      renderCover.value = null;
    }
    await nextTick();
    // Clear the parsing overlay first so it does not cover or stall the
    // Step 1 -> Step 2 transition frames.
    parsingChart.value = false;
    // Let the newly mounted config card commit its hidden resting frame before
    // flipping stepIndex, so the very first choose -> config transition runs
    // smoothly instead of snapping into place.
    const seq = ++stepTransitionSeq;
    await waitForPaint();
    if (!disposed && seq === stepTransitionSeq && chartInfo.value) {
      showChartConfig();
    }
  } catch (e) {
    toastError(e);
  } finally {
    parsingChart.value = false;
  }
}

function showChartConfig() {
  stepIndex.value = 2;
}

function backToChoose() {
  stepTransitionSeq++;
  stepIndex.value = 1;
}

const form = ref<VForm>();
const chartConfigTitle = ref<HTMLElement>();

async function validateChart() {
  if (!form.value) return true;
  const { valid, errors } = await form.value.validate();
  if (!valid) {
    toast(t('has-error'), 'error');
    if (workbenchEnabled.value && errors.length) {
      document.getElementById(String(errors[0].id))?.focus();
    }
  }
  return valid;
}

const configView = ref<typeof ConfigView>();
async function buildParams() {
  if (workbenchActive.value && !(await validateChart())) return null;
  let config = await configView.value!.buildConfig();
  if (!config) return null;
  return {
    path: chartPath.value,
    info: chartInfo.value,
    config,
  };
}

async function postRender(): Promise<boolean | 'remote'> {
  try {
    let params = await buildParams();
    if (!params) return false;

    const base = configuredRemoteBase();
    if (base) {
      const result = await invoke<{ id?: string }>('remote_post_render', { base, params, accessToken: remoteAccessToken(base) });
      toast(t('remote-submitted', { id: result?.id ?? '' }), 'success');
      // The remote job shows up in the union task list; this device has no local
      // task to attach the progress screen to.
      return 'remote';
    }

    const outputPath = getSetting('outputPath');
    renderTaskId = await invoke<number>('post_render', { params, outputPath: outputPath || null });
    submittedConfig.value = { ...params.config };
    return true;
  } catch (e) {
    toastError(e);
    return false;
  }
}

const previewRunning = ref(false);

async function startPreview(autoplay: boolean, showFps = false) {
  if (previewRunning.value) return false;
  previewRunning.value = true;
  try {
    let params = await buildParams();
    if (!params) return false;
    params.config.autoplay = autoplay;
    await invoke('preview_chart', { params, showFps });
    return true;
  } catch (e) {
    toastError(e);
    return false;
  } finally {
    previewRunning.value = false;
  }
}

function previewChart() { return startPreview(true); }
function playChart(showFps = false) { return startPreview(false, showFps); }

let playPressTimer: ReturnType<typeof setTimeout> | undefined;
let playPressPointer: number | undefined;
let playPressStart = { x: 0, y: 0 };
let suppressPlayClick = false;

function clearPlayPress() {
  if (playPressTimer !== undefined) clearTimeout(playPressTimer);
  playPressTimer = undefined;
  playPressPointer = undefined;
}

function cancelPlayPressOnBlur() {
  if (playPressPointer !== undefined) suppressPlayClick = true;
  clearPlayPress();
}

function beginPlayPress(event: PointerEvent) {
  if (!mobile || previewRunning.value || event.button !== 0 || !event.isPrimary) return;
  clearPlayPress();
  suppressPlayClick = false;
  playPressPointer = event.pointerId;
  playPressStart = { x: event.clientX, y: event.clientY };
  (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  playPressTimer = setTimeout(() => {
    playPressTimer = undefined;
    suppressPlayClick = true;
    void playChart(true);
  }, 600);
}

function endPlayPress(event: PointerEvent) {
  if (event.pointerId === playPressPointer) clearPlayPress();
}

function cancelPlayPress(event: PointerEvent) {
  if (event.pointerId !== playPressPointer) return;
  suppressPlayClick = true;
  clearPlayPress();
}

function movePlayPress(event: PointerEvent) {
  if (event.pointerId === playPressPointer &&
      Math.hypot(event.clientX - playPressStart.x, event.clientY - playPressStart.y) > 10) {
    cancelPlayPress(event);
  }
}

function clickPlay(event: MouseEvent) {
  if (event.detail > 0 && suppressPlayClick) {
    suppressPlayClick = false;
    return;
  }
  void playChart();
}

function contextPlay() {
  if (!mobile) void playChart(true);
}

onMounted(() => window.addEventListener('blur', cancelPlayPressOnBlur));

const renderMsg = ref(''),
  renderProgress = ref<number>(),
  renderDuration = ref<number>();
const renderCover = ref<string | null>(null);
let taskPollTimer: ReturnType<typeof setTimeout> | null = null;
let taskPolling = false;
let taskPollGeneration = 0;

function formatDuration(seconds: number) {
  const duration = moment.duration(Math.round(seconds), 'seconds');
  const hours = Math.floor(duration.asHours());
  const minutes = duration.minutes();
  const secs = duration.seconds();
  if (hours > 0) return `${hours}h ${minutes}m ${secs}s`;
  if (minutes > 0) return `${minutes}m ${secs}s`;
  return `${secs}s`;
}

async function pollRenderTask() {
  if (disposed || !taskPolling || renderTaskId === null) return;
  const generation = taskPollGeneration;
  const taskId = renderTaskId;
  try {
    const tasks = await invoke<Task[]>('get_tasks');
    if (disposed || !taskPolling || generation !== taskPollGeneration || taskId !== renderTaskId) return;
    // Android may import a document URI into a different path. The returned ID
    // also keeps another render of the same chart from replacing this progress.
    const task = tasks.find((item) => item.id === taskId);
    if (!task) return;

    if (!renderCover.value && task.cover) renderCover.value = task.cover;

    const status = task.status;
    switch (status.type) {
      case 'pending':
        renderProgress.value = 0;
        renderMsg.value = t('render-waiting');
        break;
      case 'loading':
        renderProgress.value = 0;
        renderMsg.value = t('render-loading');
        break;
      case 'mixing':
        renderProgress.value = (status.progress ?? 0) * 100;
        renderMsg.value = status.progress === undefined ? t('render-mixing') : t('render-mixing-progress', { progress: Math.round(renderProgress.value) });
        break;
      case 'finalizing':
        renderProgress.value = 100;
        renderMsg.value = t('render-finalizing');
        break;
      case 'rendering':
        renderProgress.value = status.progress * 100;
        renderMsg.value = t('render-status', {
          progress: (status.progress * 100).toFixed(2),
          fps: status.fps,
          estimate: moment.duration(status.estimate, 'seconds').humanize(true, { ss: 1 }),
        });
        break;
      case 'done':
        renderProgress.value = 100;
        renderDuration.value = Math.round(status.duration);
        renderMsg.value = t('render-done', { duration: formatDuration(status.duration) });
        stopTaskPolling();
        break;
      case 'canceled':
        renderProgress.value = 0;
        renderMsg.value = t('render-canceled');
        stopTaskPolling();
        break;
      case 'failed':
        renderProgress.value = 0;
        // The raw error can include the renderer's whole stderr; keep the card readable
        // and point the user at the task list for details.
        console.error('Render failed:', status.error);
        renderMsg.value = t('render-failed');
        toast(t('render-failed'), 'error');
        stopTaskPolling();
        break;
    }
  } catch (e) {
    console.error('Failed to poll task status:', e);
  } finally {
    if (!disposed && taskPolling && generation === taskPollGeneration) {
      taskPollTimer = setTimeout(pollRenderTask, 300);
    }
  }
}

function startTaskPolling() {
  stopTaskPolling();
  taskPolling = true;
  renderProgress.value = 0;
  renderDuration.value = undefined;
  renderMsg.value = t('render-waiting');
  void pollRenderTask();
}

function stopTaskPolling() {
  taskPolling = false;
  taskPollGeneration++;
  if (taskPollTimer !== null) {
    clearTimeout(taskPollTimer);
    taskPollTimer = null;
  }
}

watch(step, (s) => {
  clearPlayPress();
  if (s === 'render') startTaskPolling();
  else stopTaskPolling();
});

onUnmounted(() => {
  clearPlayPress();
  window.removeEventListener('blur', cancelPlayPressOnBlur);
  disposed = true;
  stopTaskPolling();
  if (unlistenDrag) {
    unlistenDrag();
    unlistenDrag = null;
  }
});

async function moveNext() {
  if (step.value === 'config') {
    if (await validateChart()) {
      stepIndex.value++;
      if (workbenchActive.value) {
        await nextTick();
        chartConfigTitle.value?.focus({ preventScroll: true });
      }
    }
    return;
  }
  if (step.value === 'options') {
    const result = await postRender();
    if (result === 'remote') {
      router.push({ name: 'tasks' });
      return;
    }
    if (result) {
      stepIndex.value++;
    }
    return;
  }
}

function goBack() {
  if (step.value === 'config') {
    backToChoose();
    return;
  }
  if (stepIndex.value > 1) {
    stepIndex.value--;
  }
}

let chartInQuery = router.currentRoute.value.query.chart;
if (isString(chartInQuery)) {
  onMounted(() => loadChart(chartInQuery as string));
}

const fileHovering = ref(false);

getCurrentWebview()
  .onDragDropEvent((event) => {
    const payload = event.payload;
    if (payload.type === 'enter' || payload.type === 'over') {
      fileHovering.value = step.value === 'choose';
      return;
    }
    if (payload.type === 'leave') {
      fileHovering.value = false;
      return;
    }
    fileHovering.value = false;
    const path = payload.paths[0];
    if (!path) return;
    if (step.value !== 'choose') stepIndex.value = 1;
    void loadChart(path);
  })
  .then((unlisten) => {
    if (disposed) unlisten();
    else unlistenDrag = unlisten;
  })
  .catch((e) => console.error('Failed to register drag-drop listener:', e));

function resetAndGoChoose() {
  stepTransitionSeq++;
  stepIndex.value = 1;
  chartInfo.value = undefined;
  chartPath.value = '';
  renderTaskId = null;
  submittedConfig.value = undefined;
  renderCover.value = null;
  renderProgress.value = undefined;
  renderDuration.value = undefined;
  renderMsg.value = '';
}
</script>

<template>
  <div class="render-container" :class="{ 'is-mobile': mobile, 'has-workbench': workbenchEnabled }">
    <!-- MD3 Top Action Bar -->
    <div class="render-top-bar-region" :class="{ 'is-active': step === 'config' || step === 'options' }"
      :inert="step === 'config' || step === 'options' ? undefined : true">
      <div class="render-bar-clip">
        <header class="clear-glass glass md3-top-bar" v-glass>
          <div class="bar-left">
            <button type="button" class="bar-btn bar-btn-text" :aria-label="t('prev-step')" @click="goBack">
              <v-icon icon="mdi-arrow-left" size="20" />
              <span>{{ t('prev-step') }}</span>
            </button>
          </div>

          <div class="bar-right" :class="{ 'is-active': step === 'options' }"
            :inert="step === 'options' ? undefined : true">
            <button class="bar-btn bar-btn-tonal"
              :disabled="previewRunning" @click="clickPlay" @contextmenu.prevent="contextPlay"
              @pointerdown="beginPlayPress" @pointerup="endPlayPress" @pointercancel="cancelPlayPress"
              @lostpointercapture="cancelPlayPress" @pointermove="movePlayPress"
              :title="t(mobile ? 'play-fps-hint' : 'play-fps-desktop-hint')" :aria-label="t('play')">
              <v-icon icon="mdi-gamepad-variant" size="18" />
              <span>{{ t('play') }}</span>
            </button>
            <button class="bar-btn bar-btn-tonal" :disabled="previewRunning" @click="previewChart" :title="t('preview')" :aria-label="t('preview')">
              <v-icon icon="mdi-eye" size="18" />
              <span>{{ t('preview') }}</span>
            </button>
          </div>
        </header>
      </div>
    </div>

    <div class="render-action-region" :class="{ 'is-active': step === 'config' || step === 'options' }"
      :inert="step === 'config' || step === 'options' ? undefined : true">
      <div class="render-bar-clip">
        <footer class="render-action-bar"
          :class="{ 'workbench-actions': workbenchEnabled, 'is-docked': workbenchActive }"
          :inert="workbenchEnabled && !workbenchActive ? true : undefined">
          <div id="render-preset-controls" class="render-preset-controls"></div>
          <button type="button" class="bar-btn blur-glass render-forward-action" @click="moveNext">
            <span>{{ workbenchEnabled || step === 'options' ? t('render') : t('next-step') }}</span>
            <RenderActionChevron />
          </button>
        </footer>
      </div>
    </div>
    <div v-if="workbenchEnabled" class="workbench-next" :class="{ 'is-active': step === 'config' }"
      :inert="step === 'config' ? undefined : true">
      <button type="button" class="bar-btn blur-glass render-forward-action" @click="moveNext">
        <span>{{ t('next-step') }}</span>
        <RenderActionChevron />
      </button>
    </div>

    <!-- Content area -->
    <main class="render-content">
      <!-- Step 1: Choose (Bookshelf) -->
      <div class="step-panel choose-panel" :class="{ 'is-active': step === 'choose', 'is-before': stepIndex > 1 }" :inert="step === 'choose' ? undefined : true">
        <div class="clear-glass bookshelf glass" v-glass>
          <div class="glass fluent-glass shelf-label" v-glass>{{ t('steps.choose') }}</div>
          <div class="shelf-row">
            <!-- Archive card (book-style) -->
            <div class="glass book-card" v-glass @click="chooseChart(false)">
              <div class="fluent-glass book-face">
                <span class="book-title">{{ t('choose.archive') }}</span>
                <span class="book-desc">.zip / .pez</span>
              </div>
            </div>
            <!-- Folder card (book-style) -->
            <div class="book-card glass" v-glass @click="chooseChart(true)">
              <div class="fluent-glass book-face">
                <span class="book-title">{{ t('choose.folder') }}</span>
                <span class="book-desc">{{ t('choose.folder') }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Keep the same metadata fields mounted as the form moves to the rail. -->
      <section class="step-panel chart-config-panel" :class="{
        'is-active': chartConfigActive,
        'is-before': stepIndex > 2 && !workbenchActive,
        'from-choose': step === 'config' && previousStep === 'choose',
        'is-horizontal-return': step === 'config' && previousStep === 'options' && !workbenchEnabled,
        'is-rail': workbenchActive,
        'wheel-expanded': workbenchActive && wheelExpanded,
      }" :inert="chartConfigActive ? undefined : true">
        <div class="config-card-wrapper">
          <div class="glass fluent-glass config-card" v-glass v-if="chartInfo">
            <v-form ref="form" class="config-form" @submit.prevent>
              <h2 ref="chartConfigTitle" class="config-title" tabindex="-1">{{ t('steps.config') }}</h2>
              <div class="chart-illustration">
                <div class="chart-cover-reveal" aria-hidden="true">
                  <div class="chart-cover-clip">
                    <div class="chart-cover">
                      <img v-if="renderCover" :src="convertFileSrc(renderCover)" alt="" />
                      <v-icon v-else icon="mdi-music-note-outline" size="28" />
                    </div>
                  </div>
                </div>
                <input v-model="chartInfo.illustrator" type="text" class="illustrator-credit"
                  :aria-label="t('illustrator')" :placeholder="t('illustrator')" />
              </div>
              <div class="config-grid">
                <div class="config-section">
                  <div class="field-group">
                    <v-text-field
                      v-model="chartInfo.name"
                      :label="t('chart-name')"
                      :rules="[RULES.non_empty]"
                      variant="outlined"
                      density="compact"
                      hide-details />
                  </div>
                  <div class="field-group">
                    <v-text-field
                      v-model="chartInfo.level"
                      :label="t('level')"
                      :rules="[RULES.non_empty]"
                      variant="outlined"
                      density="compact"
                      hide-details />
                  </div>
                  <div class="field-group">
                    <v-text-field
                      v-model="chartInfo.charter"
                      :label="t('charter')"
                      :rules="[RULES.non_empty]"
                      variant="outlined"
                      density="compact"
                      hide-details />
                  </div>
                  <div class="field-group">
                    <v-text-field v-model="chartInfo.composer" :label="t('composer')" variant="outlined" density="compact" hide-details />
                  </div>
                </div>
                <!-- Keep these fields in the card while it slides out. The
                     rail alone hides them because Options has its own copy. -->
                <div v-show="!workbenchActive" class="config-section">
                  <div class="field-group">
                    <span class="field-label" id="render-dim-label">{{ t('dim') }} — {{ Math.round(chartInfo.backgroundDim * 100) }}%</span>
                    <v-slider class="slider" aria-labelledby="render-dim-label" color="primary" :min="0" :max="100"
                      :step="1" hide-details :model-value="chartInfo.backgroundDim * 100"
                      @update:model-value="chartInfo.backgroundDim = $event / 100" />
                  </div>
                  <div class="field-group field-toggle">
                    <label class="field-label" for="render-hold-cover">{{ t('hold_cover') }}</label>
                    <v-switch id="render-hold-cover" class="switch" color="primary" hide-details v-model="chartInfo.HoldPartialCover" />
                  </div>
                </div>
                <div class="config-section">
                  <div class="field-group">
                    <v-text-field
                      v-model="chartInfo.tip"
                      :label="t('tip')"
                      :placeholder="t('tip-placeholder')"
                      variant="outlined"
                      density="compact"
                      hide-details />
                  </div>
                </div>
              </div>
            </v-form>
          </div>
        </div>
      </section>

      <!-- Step 3: Options -->
      <div class="step-panel options-panel" :class="{
        'is-active': step === 'options',
        'is-before': stepIndex > 3,
        'workbench-options': workbenchEnabled,
        'clear-glass glass': !workbenchEnabled,
      }" v-glass :inert="step === 'options' ? undefined : true">
        <div class="options-wrapper">
          <ConfigView preset-target="#render-preset-controls" ref="configView" :chart-path="chartPath"
            :chart-label="chartInfo?.name" :chart-cover="renderCover" :workbench="workbenchEnabled"
            :workbench-active="workbenchActive" @wheel-expanded="wheelExpanded = $event" />
        </div>
      </div>

      <!-- Step 4: Render -->
      <div class="step-panel" :class="{ 'is-active': step === 'render', 'is-before': stepIndex > 4 }" :inert="step === 'render' ? undefined : true">
        <div class="render-card fluent-glass glass" v-if="chartInfo" v-glass>
          <!-- Left: Illustration -->
          <div class="render-cover">
            <img v-if="renderCover" :src="convertFileSrc(renderCover)" class="cover-img" alt="" />
            <div v-else class="cover-placeholder">
              <v-icon icon="mdi-music-note-outline" size="32" color="rgba(var(--main-color-rgb), 0.4)" />
            </div>
          </div>
          <!-- Right: Info -->
          <div class="render-info">
            <div class="render-header">
              <v-icon icon="mdi-check-circle-outline" size="24" color="primary" />
              <h3>{{ t('render-started') }}</h3>
            </div>
            <div class="info-rows">
              <div class="info-row">
                <span class="info-label">{{ t('chart-name') }}</span
                ><span class="info-value">{{ chartInfo.name }}</span>
              </div>
              <div class="info-row">
                <span class="info-label">{{ t('level') }}</span
                ><span class="info-value">{{ chartInfo.level }}</span>
              </div>
              <div class="info-row">
                <span class="info-label">{{ t('charter') }}</span
                ><span class="info-value">{{ chartInfo.charter }}</span>
              </div>
              <div class="info-row" v-if="chartInfo.composer">
                <span class="info-label">{{ t('composer') }}</span
                ><span class="info-value">{{ chartInfo.composer }}</span>
              </div>
              <div class="info-row" v-if="chartInfo.illustrator">
                <span class="info-label">{{ t('illustrator') }}</span
                ><span class="info-value">{{ chartInfo.illustrator }}</span>
              </div>
              <div class="info-row" v-if="renderDuration !== undefined">
                <span class="info-label">{{ t('duration') }}</span
                ><span class="info-value">{{ formatDuration(renderDuration) }}</span>
              </div>
              <div class="info-row" v-if="submittedConfig">
                <span class="info-label">{{ t('output-resolution') }}</span>
                <span class="info-value">{{ submittedResolution }}</span>
              </div>
              <div class="info-row" v-if="submittedConfig">
                <span class="info-label">{{ t('rhythm-analysis') }}</span>
                <span class="info-value">{{ submittedRhythm }}</span>
              </div>
              <div class="info-row" v-if="submittedConfig?.rhythmAnalysis">
                <span class="info-label">{{ t('rhythm-speed') }}</span>
                <span class="info-value">{{ withRhythmDefaults(submittedConfig).rhythmSpeed }}×</span>
              </div>
            </div>
            <div v-if="renderProgress !== undefined" class="render-progress">
              <RenderProgressBar :model-value="renderProgress" color="primary" :height="6" :aria-label="t('render')" />
              <p class="progress-text">{{ renderMsg }}</p>
            </div>
            <div class="render-actions">
              <button class="bar-btn bar-btn-tonal" @click="router.push({ name: 'tasks' })">
                <v-icon icon="mdi-view-list" size="18" />
                <span>{{ t('see-tasks') }}</span>
              </button>
              <button class="bar-btn bar-btn-filled" @click="resetAndGoChoose">
                <v-icon icon="mdi-plus" size="18" />
                <span>{{ t('next-chart') }}</span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </main>



    <!-- File drag overlay -->
    <v-overlay v-model="fileHovering" contained class="align-center justify-center drop-overlay" persistent :close-on-content-click="false">
      <div class="glass drop-zone" v-glass>
        <v-icon size="48" class="mb-2">mdi-download</v-icon>
        <p>{{ t('choose-drop') }}</p>
      </div>
    </v-overlay>

    <!-- Parsing overlay -->
    <v-overlay v-model="parsingChart" contained :scrim="false" class="align-center justify-center parse-overlay" persistent :close-on-content-click="false">
      <div class="parse-card">
        <v-progress-circular indeterminate color="primary" size="36" width="3" />
        <span>{{ t('parsing') }}</span>
      </div>
    </v-overlay>
  </div>
</template>

<style scoped>
.render-container {
  --render-step-duration: 380ms;
  --render-step-ease: cubic-bezier(0.22, 1, 0.36, 1);
  --render-stage-duration: 400ms;
  --render-stage-ease: cubic-bezier(0.22, 1, 0.36, 1);
  --render-stage-exit-ease: cubic-bezier(0.4, 0, 0.2, 1);
  --render-top-bar-height: 56px;
  --render-action-height: 80px;
  display: flex;
  flex-direction: column;
  position: relative;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  width: 100%;
  background: transparent;
  color: var(--main-color);
}

/* ===== MD3 Top Action Bar ===== */
/* Reserve each step's space independently of the action bars' animations.
   Animating their layout height used to drag the entire sliding form with it. */
.render-top-bar-region,
.render-action-region {
  position: absolute;
  inset-inline: 0;
  opacity: 0;
  visibility: hidden;
  pointer-events: none;
  transition:
    opacity 280ms var(--render-stage-exit-ease),
    transform 360ms var(--render-stage-ease),
    visibility 0s linear 360ms;
}
.render-top-bar-region { top: 0; z-index: 10; transform: translate3d(0, -18px, 0); }
.render-action-region { bottom: 0; z-index: 12; transform: translate3d(0, 18px, 0); }
.render-top-bar-region.is-active,
.render-action-region.is-active {
  opacity: 1;
  transform: translate3d(0, 0, 0);
  visibility: visible;
  pointer-events: auto;
  transition:
    opacity 320ms var(--render-stage-ease) 55ms,
    transform 400ms var(--render-stage-ease) 35ms,
    visibility 0s linear 0s;
}

.md3-top-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: var(--render-top-bar-height);
  padding: 0 20px;
  border-bottom-left-radius: 16px;
  border-bottom-right-radius: 16px;
  flex-shrink: 0;
  z-index: 10;
  order: 0;
}

.bar-left,
.bar-right {
  display: flex;
  align-items: center;
  gap: 8px;
}
.bar-right {
  opacity: 0;
  visibility: hidden;
  pointer-events: none;
  transition:
    opacity var(--render-step-duration) var(--render-step-ease),
    visibility 0s linear var(--render-step-duration);
}
.bar-right.is-active {
  opacity: 1;
  visibility: visible;
  pointer-events: auto;
  transition-delay: 0s;
}

/* MD3 Button variants */
.bar-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  border: none;
  border-radius: 20px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.65, 0, 0.35, 1);
  white-space: nowrap;
  font-family: inherit;
}

.bar-btn-text {
  background: transparent;
  color: rgba(var(--main-color-rgb), 0.7);
}
.bar-btn-text:hover {
  background: rgba(var(--main-color-rgb), 0.08);
  color: var(--main-color);
}

.bar-btn-tonal {
  background: rgba(var(--main-color-rgb), 0.12);
  color: var(--main-color);
}
.bar-btn-tonal:hover {
  background: rgba(var(--main-color-rgb), 0.2);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

.bar-btn-filled {
  background: var(--main-color);
  color: var(--bg-color);
  font-weight: 600;
}
.bar-btn-filled:hover {
  box-shadow: 0 2px 8px rgba(var(--main-color-rgb), 0.3);
}

/* ===== Content Area ===== */
.render-content {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  /* Focus or scrollIntoView must not scroll the entire stage horizontally
     when a field on the entering (partially clipped) panel is focused. */
  overflow: clip;
  position: relative;
  order: 1;
}

.step-panel {
  position: absolute;
  inset: 0;
  backface-visibility: hidden;
  -webkit-backface-visibility: hidden;
  isolation: isolate;
  padding: 24px;
  opacity: 0;
  visibility: hidden;
  transform: translateX(100%);
  pointer-events: none;
  transition:
    opacity var(--render-step-duration) var(--render-step-ease),
    transform var(--render-step-duration) var(--render-step-ease),
    visibility 0s linear var(--render-step-duration);
  overflow-y: auto;
  overscroll-behavior: none;
}
.options-panel {
  overflow: hidden;
  display: flex;
  flex-direction: column;
}
.chart-config-panel,
.options-panel {
  top: var(--render-top-bar-height);
  bottom: var(--render-action-height);
}
.step-panel.is-before { transform: translateX(-100%); }
.step-panel.is-active {
  opacity: 1;
  visibility: visible;
  transform: translateX(0);
  pointer-events: auto;
  transition-delay: 0s;
}

/* ===== Step 1 <-> Step 2 cohesive depth transition =====
   Step 1 is a centered vertical bookshelf stack; Step 2 is a centered card
   framed by the top/bottom bars. Use a vertical depth handoff instead of
   sliding mismatched edges across each other. */
.choose-panel {
  transform: translate3d(0, 20px, 0) scale(0.975);
  transform-origin: center center;
  transition:
    opacity 280ms var(--render-stage-exit-ease),
    transform 380ms var(--render-stage-ease),
    visibility 0s linear 380ms;
}
.choose-panel.is-before {
  opacity: 0;
  transform: translate3d(0, -24px, 0) scale(0.965);
}
.choose-panel.is-active {
  opacity: 1;
  visibility: visible;
  transform: translate3d(0, 0, 0) scale(1);
  transition:
    opacity 360ms var(--render-stage-ease) 40ms,
    transform var(--render-stage-duration) var(--render-stage-ease) 20ms,
    visibility 0s linear 0s;
}
.choose-panel .shelf-label,
.choose-panel .book-card {
  transition:
    opacity 280ms var(--render-stage-ease),
    transform 360ms var(--render-stage-ease),
    box-shadow 0.3s cubic-bezier(0.65, 0, 0.35, 1);
}
.choose-panel.is-before .shelf-label {
  opacity: 0;
  transform: translate3d(0, -10px, 0);
}
.choose-panel.is-before .book-card {
  opacity: 0;
  transform: translate3d(0, -16px, 0);
}
.choose-panel.is-active .book-card:nth-child(1) { transition-delay: 40ms; }
.choose-panel.is-active .book-card:nth-child(2) { transition-delay: 85ms; }

.chart-config-panel {
  opacity: 0;
  transform: translate3d(0, 30px, 0) scale(0.97);
  transform-origin: center top;
  transition:
    opacity 260ms var(--render-stage-exit-ease),
    transform 360ms var(--render-stage-exit-ease),
    visibility 0s linear 360ms;
}
.chart-config-panel.is-before {
  opacity: 0;
  transform: translate3d(-100%, 0, 0);
  transition:
    opacity var(--render-step-duration) var(--render-step-ease),
    transform var(--render-step-duration) var(--render-step-ease),
    visibility 0s linear var(--render-step-duration);
}
.chart-config-panel.is-active {
  opacity: 1;
  visibility: visible;
  transform: translate3d(0, 0, 0) scale(1);
  pointer-events: auto;
  transition:
    opacity 340ms var(--render-stage-ease) 45ms,
    transform var(--render-stage-duration) var(--render-stage-ease) 30ms,
    visibility 0s linear 0s;
}
.chart-config-panel.is-active.is-horizontal-return {
  transition:
    opacity var(--render-step-duration) var(--render-step-ease) 0s,
    transform var(--render-step-duration) var(--render-step-ease) 0s,
    visibility 0s linear 0s;
}
.chart-config-panel .chart-illustration,
.chart-config-panel .config-title,
.chart-config-panel .config-grid {
  transition:
    opacity 320ms var(--render-stage-ease),
    transform 380ms var(--render-stage-ease);
}
.chart-config-panel:not(.is-active):not(.is-before) .chart-illustration {
  opacity: 0;
  transform: translate3d(-12px, 8px, 0) scale(0.975);
}
.chart-config-panel:not(.is-active):not(.is-before) .config-title,
.chart-config-panel:not(.is-active):not(.is-before) .config-grid {
  opacity: 0;
  transform: translate3d(12px, 8px, 0);
}
.chart-config-panel.is-active.from-choose:not(.is-rail) .chart-illustration { transition-delay: 60ms; }
.chart-config-panel.is-active.from-choose:not(.is-rail) .config-title { transition-delay: 85ms; }
.chart-config-panel.is-active.from-choose:not(.is-rail) .config-grid { transition-delay: 110ms; }

/* ===== Bookshelf (Step 1) ===== */
.bookshelf {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: auto;
  min-height: 100%;
  padding: 20px;
  border-radius: 16px;
}

.shelf-label {
  padding: 12px 20px;
  font-size: 22px;
  font-weight: 600;
  color: var(--main-color);
  margin-bottom: 32px;
  letter-spacing: 0.5px;
  border-radius: 16px;
}

.shelf-row {
  display: flex;
  flex-direction: column; /* 竖直排列 */
  gap: 16px;
  width: 100%;
}

.book-card {
  min-width: 100%;
  border-radius: 16px;
  cursor: pointer;
  position: relative;
  transition:
    transform 0.3s cubic-bezier(0.65, 0, 0.35, 1),
    box-shadow 0.3s cubic-bezier(0.65, 0, 0.35, 1);
  display: flex;
  flex-direction: column;
}

.book-card:hover {
  transform: none;
}

.book-face {
  min-width: 100%;
  display: flex;
  flex-direction: column;
  padding: 18px 20px;
  border-radius: 16px;
  border-width: 1px;
  border-style: solid;
  border-color: rgba(var(--main-color-rgb), 0.08);
}

.book-title {
  font-size: 16px;
  font-weight: 600;
  color: rgba(var(--main-color-rgb), 0.9);
}

.book-desc {
  margin: 4px 0 0;
  font-size: 12px;
  color: rgba(var(--main-color-rgb), 0.45);
}

/* ===== Config Card (Step 2) ===== */
.config-card-wrapper {
  display: flex;
  align-items: flex-start;
  justify-content: center;
  min-height: 100%;
  padding: 8px;
}

.config-card {
  width: 100%;
  border-radius: 28px;
  padding: 32px;
}

.config-form {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.config-title {
  font-size: 22px;
  font-weight: 700;
  color: rgba(var(--main-color-rgb), 0.9);
  margin: 0;
}

.config-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 24px;
}

.config-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: 12px;
  font-weight: 800;
  color: rgba(var(--main-color-rgb), 0.55);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.slider {
  width: 100%;
  color: var(--main-color);
}

.field-toggle {
  flex-direction: row !important;
  align-items: center;
  justify-content: space-between;
}

.switch {
  flex: none;
  cursor: pointer;
}

/* ===== Options (Step 3) ===== */
 .options-wrapper {
  flex: 1;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

/* ===== Render Card (Step 4) ===== */
.render-card {
  display: flex;
  flex-direction: row;
  max-width: 900px;
  margin: 24px auto;
  border-radius: 28px;
  overflow: hidden;
  min-height: 360px;
}

.render-cover {
  width: 40%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.cover-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  min-height: 280px;
}

.render-info {
  width: 60%;
  padding: 28px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.render-header {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}
.render-header h3 {
  font-size: 18px;
  font-weight: 600;
  color: rgba(var(--main-color-rgb), 0.9);
  margin: 0;
}

.info-rows {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
}
.info-row {
  display: flex;
  justify-content: space-between;
  padding: 7px 0;
  border-bottom: 1px solid rgba(var(--main-color-rgb), 0.05);
}
.info-row:last-child {
  border-bottom: none;
}
.info-label {
  color: rgba(var(--main-color-rgb), 0.5);
  font-size: 13px;
}
.info-value {
  color: rgba(var(--main-color-rgb), 0.85);
  font-size: 13px;
  text-align: right;
}

.render-progress {
  margin-top: 8px;
}
.progress-text {
  text-align: center;
  margin-top: 6px;
  font-size: 12px;
  color: rgba(var(--main-color-rgb), 0.5);
}

.render-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: auto;
  padding-top: 12px;
}

/* ===== Overlays ===== */
.drop-overlay {
  background-color: rgba(0, 0, 0, 0.85);
  z-index: 200;
}
.drop-zone {
  padding: 48px;
  display: flex;
  flex-direction: column;
  align-items: center;
  border-radius: 16px;
  border: 2px dashed rgba(var(--main-color-rgb), 0.4);
}
.drop-zone p {
  margin: 0;
  font-size: 16px;
  font-weight: 500;
}

.parse-overlay {
  z-index: 200;
}
.parse-card {
  display: flex;
  align-items: center;
  gap: 16px;
  background: rgba(var(--bg-color-rgb), 0.95);
  border-radius: 28px;
  padding: 24px 32px;
  color: rgba(var(--main-color-rgb), 0.7);
  font-size: 14px;
}

/* The compact footer overlays the space reserved by the config and options panels. */
.render-action-bar {
  order: 2;
  flex-shrink: 0;
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
  padding: 12px 24px 16px;
  height: var(--render-action-height);
  position: relative;
  z-index: 12;
}
.render-preset-controls { min-width: 0; }
.render-forward-action {
  width: 112px;
  height: 52px;
  padding: 0;
  flex-shrink: 0;
  justify-content: center;
  border-radius: 16px;
  color: var(--main-color);
  font-size: 16px;
  font-weight: 700;
}
.render-forward-action.bar-btn span { display: inline; }
.render-forward-action:focus-visible {
  outline: 2px solid var(--main-color);
  outline-offset: 3px;
}
.render-container.is-mobile { --render-action-height: 74px; }
.render-container.is-mobile .step-panel { padding: 12px; }
.render-container.is-mobile .render-action-bar { padding: 10px 12px 12px; }

/* ===== Render workbench (desktop and iPad) ===== */
.has-workbench {
  --workbench-gutter: clamp(12px, 2vw, 24px);
  --chart-rail-width: clamp(240px, 36%, 340px);
  --workbench-action-height: 116px;
  --workbench-duration: 380ms;
  --workbench-ease: cubic-bezier(0.22, 1, 0.36, 1);
  --workbench-exit: cubic-bezier(0.4, 0, 0.2, 1);
  position: relative;
}

.render-container.has-workbench .chart-config-panel {
  /* Only config-to-options changes these insets, moving the same form into
     the rail; choose-to-config animates opacity and vertical depth transform. */
  inset: calc(var(--render-top-bar-height) + var(--workbench-gutter)) var(--workbench-gutter)
    calc(52px + 2 * var(--workbench-gutter));
  padding: 3px;
  transition:
    left var(--workbench-duration) var(--workbench-ease),
    right var(--workbench-duration) var(--workbench-ease),
    bottom var(--workbench-duration) var(--workbench-ease),
    opacity 260ms var(--render-stage-exit-ease),
    transform 360ms var(--render-stage-exit-ease),
    visibility 0s linear 360ms;
}
.render-container.has-workbench .chart-config-panel.is-active {
  transition:
    left var(--workbench-duration) var(--workbench-ease),
    right var(--workbench-duration) var(--workbench-ease),
    bottom var(--workbench-duration) var(--workbench-ease),
    opacity 340ms var(--render-stage-ease) 45ms,
    transform var(--render-stage-duration) var(--render-stage-ease) 30ms,
    visibility 0s linear 0s;
}

.render-container.has-workbench .chart-config-panel.is-rail {
  left: calc(100% - var(--chart-rail-width) - var(--workbench-gutter));
  right: var(--workbench-gutter);
  bottom: calc(var(--workbench-action-height) + 2 * var(--workbench-gutter));
}

.has-workbench .config-card-wrapper { padding: 0; }
.has-workbench .config-card { padding: 14px; border-radius: 20px; }
.has-workbench .config-title { font-size: 17px; }
.has-workbench .config-form,
.has-workbench .config-grid,
.has-workbench .config-section { gap: 10px; }
.has-workbench .config-grid { grid-template-columns: minmax(0, 1fr); }
.chart-config-panel:not(.is-rail) .config-card {
  width: min(100%, 1080px);
  margin-inline: auto;
}
.chart-config-panel:not(.is-rail) .config-form {
  display: grid;
  grid-template-columns: minmax(0, .82fr) minmax(0, 1.18fr);
  grid-template-rows: auto 1fr;
  align-items: start;
}
.chart-config-panel:not(.is-rail) .config-title { grid-column: 2; grid-row: 1; }
.chart-config-panel:not(.is-rail) .chart-illustration {
  grid-column: 1;
  grid-row: 1 / span 2;
  align-self: stretch;
  display: flex;
  flex-direction: column;
  justify-content: center;
}
.chart-config-panel:not(.is-rail) .chart-cover-reveal,
.chart-config-panel:not(.is-rail) .chart-cover-clip { display: contents; }
.chart-config-panel:not(.is-rail) .chart-cover {
  width: 100%;
  aspect-ratio: 1;
}
.chart-config-panel:not(.is-rail) .illustrator-credit { margin-top: 12px; }
.chart-config-panel:not(.is-rail) .config-grid {
  grid-column: 2;
  grid-row: 2;
}
.is-rail .config-card-wrapper { height: 100%; }
.is-rail .config-card { max-height: 100%; overflow-y: auto; }

.has-workbench .config-card-wrapper {
  transform-origin: right center;
  transition:
    transform var(--workbench-duration) var(--workbench-ease),
    filter var(--workbench-duration) var(--workbench-ease);
}

.chart-config-panel.wheel-expanded .config-card-wrapper {
  transform: translateX(3px) scale(0.975);
  filter: brightness(0.87) blur(calc(0.6px * var(--glass-blur-strength, 1)));
}
.chart-config-panel.wheel-expanded:has(:focus-visible:not(.config-title)) .config-card-wrapper {
  transform: none;
  filter: none;
}

.chart-cover-reveal {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows var(--workbench-duration) var(--workbench-ease),
    opacity var(--workbench-duration) var(--workbench-ease);
}
.is-rail .chart-cover-reveal { grid-template-rows: 1fr; opacity: 1; }
.chart-cover-clip { min-height: 0; overflow: hidden; }
.chart-cover {
  display: grid;
  place-items: center;
  aspect-ratio: 16 / 9;
  overflow: hidden;
  border-radius: 10px;
  background: rgba(var(--main-color-rgb), 0.08);
}
.chart-cover img { width: 100%; height: 100%; min-height: 0; object-fit: cover; }
.illustrator-credit {
  display: block;
  width: min(100%, 18ch);
  min-height: 44px;
  margin-inline: auto;
  border-bottom: 1px solid currentColor;
  color: var(--main-color);
  font: inherit;
  font-size: 16px;
  text-align: center;
}
.illustrator-credit:focus-visible {
  outline: 2px solid currentColor;
  outline-offset: 2px;
  border-radius: 2px;
}

.render-container.has-workbench .workbench-options {
  /* Keep the outer panel opaque while ConfigView animates its own wheel and
     settings column in and out; delay visibility hide until exit completes. */
  inset: calc(var(--render-top-bar-height) + var(--workbench-gutter)) calc(var(--chart-rail-width) + var(--workbench-gutter))
    var(--workbench-gutter) 0;
  padding: 0;
  opacity: 1;
  transform: none;
  transition: visibility 0s linear 280ms;
}
.render-container.has-workbench .workbench-options.is-active {
  visibility: visible;
  pointer-events: auto;
  transition: visibility 0s linear 0s;
}

.render-container.has-workbench .workbench-actions,
.workbench-next {
  position: absolute;
  right: var(--workbench-gutter);
  bottom: var(--workbench-gutter);
  z-index: 12;
}
.has-workbench .render-action-region,
.has-workbench .render-action-region > .render-bar-clip { display: contents; }
.workbench-next {
  opacity: 0;
  transform: translate3d(0, 14px, 0) scale(0.96);
  visibility: hidden;
  pointer-events: none;
  transition:
    opacity 240ms var(--render-stage-exit-ease),
    transform 320ms var(--render-stage-exit-ease),
    visibility 0s linear 320ms;
}
.workbench-next.is-active {
  opacity: 1;
  transform: translate3d(0, 0, 0) scale(1);
  visibility: visible;
  pointer-events: auto;
  transition:
    opacity 320ms var(--render-stage-ease) 80ms,
    transform 380ms var(--render-stage-ease) 60ms,
    visibility 0s linear 0s;
}
.render-container.has-workbench .workbench-actions {
  flex-direction: column;
  gap: 12px;
  padding: 0;
  height: auto;
  opacity: 0;
  visibility: hidden;
  pointer-events: none;
  transform: translate3d(24px, 0, 0);
  transition:
    transform 260ms var(--workbench-exit),
    opacity 220ms var(--workbench-exit),
    visibility 0s linear 260ms;
}
.render-container.has-workbench .workbench-actions.is-docked {
  opacity: 1;
  visibility: visible;
  pointer-events: auto;
  transform: translate3d(0, 0, 0);
  transition:
    transform var(--workbench-duration) var(--workbench-ease) 40ms,
    opacity 320ms var(--workbench-ease) 40ms,
    visibility 0s linear 0s;
}
/* Anchor the existing preset drawer inside the viewport on the right side. */
.workbench-actions :deep(.preset-drawer) {
  left: auto;
  right: calc(100% + 12px);
}
@media (max-width: 900px) {
  .workbench-actions :deep(.preset-drawer) {
    right: 0;
    width: min(460px, calc(100vw - 100px));
  }
}

@media (prefers-reduced-motion: reduce) {
  .render-top-bar-region,
  .render-action-region,
  .bar-right,
  .workbench-next,
  .step-panel,
  .choose-panel,
  .choose-panel .shelf-label,
  .choose-panel .book-card,
  .chart-config-panel,
  .chart-config-panel .chart-illustration,
  .chart-config-panel .config-title,
  .chart-config-panel .config-grid,
  .render-container.has-workbench .chart-config-panel,
  .has-workbench .config-card-wrapper,
  .chart-cover-reveal,
  .render-container.has-workbench .workbench-actions { transition: none; }
  .choose-panel,
  .choose-panel.is-before,
  .choose-panel.is-before .shelf-label,
  .choose-panel.is-before .book-card,
  .chart-config-panel,
  .chart-config-panel:not(.is-active):not(.is-before) .chart-illustration,
  .chart-config-panel:not(.is-active):not(.is-before) .config-title,
  .chart-config-panel:not(.is-active):not(.is-before) .config-grid,
  .workbench-next,
  .chart-config-panel.wheel-expanded .config-card-wrapper { transform: none; }
}

/* ===== Responsive ===== */
@media (max-width: 768px) {
  .render-container { --render-top-bar-height: 48px; }
  .config-grid {
    grid-template-columns: 1fr;
  }
  .shelf-row {
    gap: 16px;
  }
  .md3-top-bar {
    padding: 0 12px;
  }
  .bar-btn span {
    display: none;
  }
  .config-card {
    padding: 20px;
    border-radius: 20px;
  }
  .render-card {
    flex-direction: column;
    margin: 16px;
  }
  .render-cover {
    width: 100%;
    min-height: 200px;
  }
  .render-info {
    width: 100%;
    padding: 20px;
  }
}
@media (max-width: 520px) {
  .chart-config-panel:not(.is-rail) .config-form { gap: 12px; }
  .chart-config-panel:not(.is-rail) .config-card { padding: 12px; }
  .chart-config-panel:not(.is-rail) .chart-illustration { justify-content: start; }
  .chart-config-panel:not(.is-rail) .config-title { font-size: 17px; }
}
</style>
