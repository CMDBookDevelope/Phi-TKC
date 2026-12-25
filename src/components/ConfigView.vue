<i18n>
en:
  resolution: Resolution
  rhythm-analysis: Rhythm Analysis
  rhythm-description: 'Append a BPM metronome and a scrolling note timeline, with colors from the chart artwork.'
  rhythm-auto-bpm: Automatically Analyze BPM
  rhythm-auto-bpm-hint: 'Estimate BPM changes from the audio only when the chart has no BPM list. Charts with an existing BPM list use it directly. Match the detected opening tempo to the chart’s initial BPM and apply that tempo multiplier throughout.'
  rhythm-note-types: Note types to analyze
  rhythm-empty: Only BPM and beat guides will be shown.
  rhythm-speed: Speed
  rhythm-speed-hint: 'Higher speed moves the timeline faster and spreads notes farther apart. Only the bottom strip changes; BPM timing and chart playback speed stay the same.'
  rhythm-speed-invalid: Enter a speed from 0.1 to 10.
  rhythm-target-resolution: Target Resolution
  rhythm-target-resolution-placeholder: 'e.g. 1920x1080 (leave empty to use Output resolution)'
  rhythm-target-resolution-hint: 'Uses this as the total output resolution, disables the Output resolution field, and derives the chart height automatically.'
  rhythm-target-resolution-invalid: 'Enter even dimensions WIDTHxHEIGHT (at least 16px taller than the bottom strip).'
  rhythm-target-resolution-locked: 'Controlled by Rhythm Analysis Target Resolution'
  rhythm-output: 'Output: {width} × {height}'
  rhythm-canvas: 'Chart canvas: {width} × {height}; bottom strip: {strip}px (width / 10, rounded to an even height).'
  judgment-zone-display: Judgment Zone Display
  judgment-zone-description: 'Show real-time touch judgment zones synchronized with judgement timing, priority, and block areas.'
  judgment-zone-sweep-union: Sweep Union
  judgment-zone-sweep-union-tips: 'Merge moving or rotating Drag strips across their remaining valid window into a single continuous swept area.'
  challenge-judge: Challenge Mode Judgement (±40ms)
  challenge-judge-tips: 'Use Phigros Challenge Mode strict timing windows (Tap/Hold 40/90/140ms + 0.5× avg frame time of up to 10 frames, Flick 1.75×P, Drag ±100ms) for both gameplay and judgment zone display.'
  judgment-zone-opacity: Zone Opacity
  judgment-zone-opacity-min: Min
  judgment-zone-opacity-max: Max
  judgment-zone-judges: Judgment Types
  judgment-zone-notes: Note Types
  ffmpeg-preset: Preset
  video-codec: Encoder
  encoder-select: Encoder
  encoder-unavailable: No encoder is available for this color space.
  encoder-probe-failed: Could not check encoder support.
  encoder-checking: Checking encoder support…
  encoder-auto: Auto
  encoder-nvenc: NVIDIA NVENC
  encoder-qsv: Intel QSV
  encoder-amf: AMD AMF
  encoder-vulkan: Vulkan
  encoder-videotoolbox: Apple VideoToolbox
  encoder-metal: Apple Metal
  encoder-mediacodec: Android MediaCodec
  encoder-qualcomm: Qualcomm MediaCodec
  encoder-mediatek: MediaTek MediaCodec
  encoder-cpu: CPU Software
  codec-prores-hq: Apple ProRes 422 HQ
  codec-prores: Apple ProRes 422
  codec-prores-lt: Apple ProRes 422 LT
  codec-prores-proxy: Apple ProRes 422 Proxy
  codec-prores-4444: Apple ProRes 4444
  codec-prores-4444-xq: Apple ProRes 4444 XQ
  codec-prores-4444-alpha: Apple ProRes 4444 With Alpha
  prores-flac-adjusted: ProRes MOV uses AAC audio; the audio format was changed from FLAC.
  color-space: Color Space
  color-space-rec2100-pq: Rec.2100 PQ
  color-space-rec2100-hlg: Rec.2100 HLG
  color-space-rec709: Rec.709
  color-space-srgb: sRGB
  hdr: HDR
  hdr-disabled: HDR controls require Rec.2100 PQ or HLG.
  hdr-block-area: Block Area
  hdr-note: Note
  hdr-background: Background
  hdr-ui: UI Elements
  hdr-rhythm: Rhythm Analysis
  hdr-hand-indicator: Hand Indicator
  hdr-hit-effect: Hit Effects
  hdr-judgment-zone: Judgment Zone
  hdr-section: HDR Group
  hdr-ui-element: UI Element
  hdr-rhythm-element: Rhythm Element
  hdr-hand-side: Hand
  hdr-mode: HDR Mode
  hdr-metronome: Metronome
  hdr-rhythm-note: Notes
  hdr-note-value: Note Value
  hdr-ui-score: Score
  hdr-ui-combo: Combo
  hdr-ui-name: Name
  hdr-ui-level: Level
  hdr-ui-line: Judge Line
  hdr-ui-pb: Progress Bar
  hdr-ui-pause: Pause
  hdr-ui-progress-text: Progress Text
  hdr-ui-time-text: Time Text
  hdr-ui-bar: Judge Bar
  hdr-ui-score-aim: Score Aim
  hdr-ui-watermark: Watermark
  hdr-sdr: SDR
  hdr-mapped: Map SDR to HDR
  hdr-custom: Custom
  hdr-tone-mapping: Tone Mapping
  hdr-peak: Target Peak Brightness (nits)
  hdr-knee: Knee
  hdr-power: Curve Power
  hdr-shadow: Shadow Gain
  hdr-gamut: Gamut
  hdr-chroma: Chroma Scale
  hdr-gamut-clip: Gamut Mapping
  hdr-hard: Hard Clip
  hdr-soft: Soft Compression
  background-type: Background Type
  background-chart: Chart Illustration
  background-solid: Solid
  background-video: Video
  background-none: None
  background-color: Background Color
  background-video-path: Video File
  background-choose-video: Choose Video
  background-video-playback: Playback
  background-video-normal: Normal
  background-video-repeat: Repeat
  background-video-stretch: Stretch
  background-video-required: Choose a background video file.
  stereo: Stereo
  stereo-strength: Stereo Effect Strength
  fps: FPS
  hw-accel: Hardware Acceleration
  hw-accel-tips: Improve speed, slightly reduce quality
  fxaa: FXAA
  fxaa-tips: Causes blur, not recommended
  sample-count: Sample Count
  sample-count-tips: Power of 2 for MSAA
  sample-count-off: Off (1x)
  sample-count-device: 'GPU: {device}, up to {max}x MSAA'
  sample-count-unknown: 'GPU capability unavailable; using 1/2/4/8'
  vulkan-qp-hint: 'Vulkan encoder constant QP: {qp} (derived from the CRF/bitrate setting)'
  bitrate-control: Bitrate Control
  bitrate: Bitrate/CRF
  ffmpeg-thread: Thread Optimization
  video-format: Video Format
  video-format-flac-error: Not available with FLAC audio
  player-avatar: Avatar
  player-name: Name
  player-rks: RKS
  challenge-color: Challenge Color
  challenge-colors: White,Green,Blue,Red,Golden,Rainbow
  challenge-rank: Challenge Rank
  respack: Resource Pack
  respack-default: '[Default]'
  note-scale: Note Scale
  render: UI Display
  double-hint: Double Hint
  aggressive: Aggressive Optimization
  aggressive-tips: May cause notes to disappear
  disable-particle: No Particles
  disable-effect: No Effects
  volume-music: Music Volume
  volume-sfx: SFX Volume
  audio-format: Audio Format
  audio-bit-depth: Bit Depth
  lossless-audio-unavailable: This renderer does not support LPCM or ALAC. Use iOS, desktop, or a compatible remote server.
  lossless-audio-mov: LPCM and ALAC export in a MOV container.
  ending-length: Ending Duration
  disable-loading: Skip Loading
  disable-loading-tips: May have issues
  chart_debug: Debug Mode
  block-area-ui: Show UI above Block Area
  block-area-ui-tips: Draw the HUD above the block-area effect
  chart_ratio: Chart Scale
  buffer_size: Buffer Size
  target_audio: Sample Rate
  combo: COMBO Text
  watermark: Watermark
  flid_x: Mirror
  background: BG Only
  hand-split: Hand Split
  hand-left: Left
  hand-right: Right
  hand-overlay-color: Overlay Color
  hand-overlay-opacity: Overlay Opacity
  hand-color-for-side: '{side} Overlay Color'
  hand-opacity-for-side: '{side} Overlay Opacity'
  hand-opacity-hint: 100% applies the full tint.
  hit-effect-enabled: Hit Effects
  note-speed-factor: Note Speed
  bar: Judge Bar
  render-list: Judge Line,Score,Combo,Level,Name,Progress,Percent,Time,Pause,Block Area
  presets: Presets
  preset-button: preset
  preset-create-title: Preset name
  preset-created: Preset created
  preset-deleted: Preset deleted
  preset-replaced: Preset replaced
  preset-cannot-use-default: Cannot use 'default'
  preset-name: Preset name
  preset-name-empty: Please enter a preset name
  cancel: Cancel
  confirm: OK
  preset-new: New
  preset-save: Save
  preset-delete: Delete
  default-preset: Default
  back: Back
  settings-categories: Setting categories
  render-settings: Render settings
  expand-categories: Show setting categories
  collapse-categories: Hide setting categories
  head-categories:
    output: Output
    audio: Audio
    game: Game
    effect: Effect
    player: Player
    analysis: Rhythm/HandSplit
    hdr: HDR
    debug: Debug
  section:
    output: Resolution & Frame Rate
    encoder: Encoder
    bitrate: Bitrate
    performance: Performance
    volume: Volume
    audio: Audio Format
    speed: Chart Scale & Speed
    text: Text & Results
    respack: Resource Pack
    note-scale: Note Scale
    effects: Effect Toggles
    ui: UI Display
    player: Player Info
    challenge: Challenge Mode
    debug: Debug Options

zh-CN:
  resolution: 分辨率
  rhythm-analysis: 节奏解析模式
  rhythm-description: 在底部延伸 BPM 节拍器与滚动音符时间线，并从曲绘提取配色。
  rhythm-auto-bpm: 自动解析 BPM
  rhythm-auto-bpm-hint: 仅在谱面没有 BPMList 时，从音乐自动估计 BPM 变化；有原始 BPMList 时直接使用原表。检测出的开头 BPM 会按倍率匹配谱面首个 BPM，并将该倍率统一应用于全曲。
  rhythm-note-types: 解析音符类型
  rhythm-empty: 仅显示 BPM 与逐拍参考线。
  rhythm-speed: 流速
  rhythm-speed-hint: 流速越高，时间线移动越快，音符间距越大。仅影响底栏，不改变 BPM 节拍时间或谱面播放速度。
  rhythm-speed-invalid: 请输入 0.1 到 10 之间的流速。
  rhythm-target-resolution: 目标分辨率
  rhythm-target-resolution-placeholder: '如 1920x1080（留空则使用第一页分辨率）'
  rhythm-target-resolution-hint: '填写后将作为整体输出分辨率，禁用第一页分辨率输入框，并自动倒推谱面分辨率。'
  rhythm-target-resolution-invalid: '请输入有效的偶数分辨率（宽x高），且高度需至少比底栏高 16px。'
  rhythm-target-resolution-locked: '已由节奏解析的「目标分辨率」控制'
  rhythm-output: '视频输出：{width} × {height}'
  rhythm-canvas: '谱面画面：{width} × {height}；底栏：{strip}px（宽度的 1/10，取最近偶数）。'
  judgment-zone-display: 判定区显示
  judgment-zone-description: 实时显示与真实判定逻辑同步的 2D 判定区域（含旋转、位移、输入优先级抢占与噪域限制）。
  judgment-zone-sweep-union: 扫掠并集
  judgment-zone-sweep-union-tips: 将移动或旋转中的 Drag 实时垂判条沿剩余有效判定窗合并为连续扫掠判定面积。
  challenge-judge: 课题模式判定（±40ms）
  challenge-judge-tips: 启用课题模式严判区间（蓝键/长条头 40/90/140ms + 0.5×最近最多10帧平均帧时间，红键 1.75×P，黄键 ±100ms），同步作用于实时游玩判定与判定区显示。
  judgment-zone-opacity: 区域透明度
  judgment-zone-opacity-min: 最小
  judgment-zone-opacity-max: 最大
  judgment-zone-judges: 判定种类
  judgment-zone-notes: 音符种类
  ffmpeg-preset: 编码预设
  video-codec: 编码器
  encoder-select: 编码器
  encoder-unavailable: 当前色彩空间没有可用的编码器。
  encoder-probe-failed: 无法检测编码器支持情况。
  encoder-checking: 正在检测编码器…
  encoder-auto: 自动选择
  encoder-nvenc: NVIDIA NVENC
  encoder-qsv: Intel QSV
  encoder-amf: AMD AMF
  encoder-vulkan: Vulkan
  encoder-videotoolbox: Apple VideoToolbox
  encoder-metal: Apple Metal
  encoder-mediacodec: Android MediaCodec
  encoder-qualcomm: 高通 MediaCodec
  encoder-mediatek: 联发科 MediaCodec
  encoder-cpu: CPU 软编码
  codec-prores-hq: Apple ProRes 422 HQ
  codec-prores: Apple ProRes 422
  codec-prores-lt: Apple ProRes 422 LT
  codec-prores-proxy: Apple ProRes 422 Proxy
  codec-prores-4444: Apple ProRes 4444
  codec-prores-4444-xq: Apple ProRes 4444 XQ
  codec-prores-4444-alpha: Apple ProRes 4444 带 Alpha
  prores-flac-adjusted: ProRes MOV 使用 AAC 音频，已将音频格式从 FLAC 切换为 AAC。
  color-space: 色彩空间
  color-space-rec2100-pq: Rec.2100 PQ
  color-space-rec2100-hlg: Rec.2100 HLG
  color-space-rec709: Rec.709
  color-space-srgb: sRGB
  hdr: HDR
  hdr-disabled: 需要选择 Rec.2100 PQ 或 HLG 后才能调整 HDR 设置。
  hdr-block-area: 噪域
  hdr-note: 音符
  hdr-background: 背景
  hdr-ui: UI 元素
  hdr-rhythm: 节奏解析
  hdr-hand-indicator: 手序标记
  hdr-hit-effect: 打击特效
  hdr-judgment-zone: 判定区
  hdr-section: HDR 分组
  hdr-ui-element: UI 元素
  hdr-rhythm-element: 节奏元素
  hdr-hand-side: 手别
  hdr-mode: HDR 模式
  hdr-metronome: 节拍器
  hdr-rhythm-note: 音符
  hdr-note-value: 音符时值
  hdr-ui-score: 分数
  hdr-ui-combo: 连击
  hdr-ui-name: 玩家名称
  hdr-ui-level: 难度等级
  hdr-ui-line: 判定线
  hdr-ui-pb: 进度条
  hdr-ui-pause: 暂停按钮
  hdr-ui-progress-text: 进度文本
  hdr-ui-time-text: 时间文本
  hdr-ui-bar: 判定条
  hdr-ui-score-aim: 分数目标
  hdr-ui-watermark: 水印
  hdr-sdr: SDR
  hdr-mapped: 映射 HDR
  hdr-custom: 自定义
  hdr-tone-mapping: 亮度映射
  hdr-peak: 目标峰值亮度（nits）
  hdr-knee: 拐点
  hdr-power: 曲线幂次
  hdr-shadow: 阴影增益
  hdr-gamut: 色域
  hdr-chroma: 色度缩放
  hdr-gamut-clip: 色域裁切
  hdr-hard: 硬裁切
  hdr-soft: 软压缩
  background-type: 背景类型
  background-chart: 谱面曲绘
  background-solid: 纯色
  background-video: 视频
  background-none: 无
  background-color: 背景颜色
  background-video-path: 视频文件
  background-choose-video: 选择视频
  background-video-playback: 播放方式
  background-video-normal: 一般
  background-video-repeat: 重复
  background-video-stretch: 拉伸
  background-video-required: 请选择背景视频文件。
  stereo: 立体声
  stereo-strength: 立体声效果强度
  fps: 帧率
  hw-accel: 硬件加速
  hw-accel-tips: 提升速度，略微降低质量
  fxaa: FXAA 抗锯齿
  fxaa-tips: 会导致画面模糊
  sample-count: 采样数
  sample-count-tips: 非1启用MSAA
  sample-count-off: 关闭（1x）
  sample-count-device: '显卡：{device}，最高支持 {max}x MSAA'
  sample-count-unknown: 未能检测到显卡信息，使用 1/2/4/8
  vulkan-qp-hint: 'Vulkan 编码器常量 QP：{qp}（由 CRF/码率换算）'
  bitrate-control: 码率控制
  bitrate: 码率/CRF
  ffmpeg-thread: 线程优化
  video-format: 视频格式
  video-format-flac-error: FLAC 音频下不可用
  player-avatar: 头像
  player-name: 名称
  player-rks: RKS
  challenge-color: 课题颜色
  challenge-colors: 白,绿,蓝,红,金,彩
  challenge-rank: 课题等级
  respack: 资源包
  respack-default: '[默认]'
  note-scale: 音符缩放
  render: UI 显示
  double-hint: 双押提示
  aggressive: 激进优化
  aggressive-tips: 可能导致音符消失
  disable-particle: 禁用粒子
  disable-effect: 禁用特效
  volume-music: 音乐音量
  volume-sfx: 音效音量
  audio-format: 音频格式
  audio-bit-depth: 位深度
  lossless-audio-unavailable: 当前渲染器不支持 LPCM 或 ALAC。请使用 iOS、桌面端或兼容的远程服务器。
  lossless-audio-mov: LPCM 和 ALAC 使用 MOV 容器导出。
  ending-length: 结算时长
  disable-loading: 渲染时跳过加载
  disable-loading-tips: 可能有问题
  chart_debug: 调试模式
  block-area-ui: UI显示在噪域上层
  block-area-ui-tips: 开启后 UI 绘制在噪域效果之上
  chart_ratio: 谱面缩放
  buffer_size: 缓冲区
  target_audio: 采样率
  combo: COMBO 文本
  watermark: 水印
  flid_x: 镜像
  background: 仅背景显示
  hand-split: 手序拆分
  hand-left: 左手
  hand-right: 右手
  hand-overlay-color: 叠加颜色
  hand-overlay-opacity: 叠加不透明度
  hand-color-for-side: '{side}叠加颜色'
  hand-opacity-for-side: '{side}叠加不透明度'
  hand-opacity-hint: 100% 表示完全使用所选颜色。
  hit-effect-enabled: 打击特效
  note-speed-factor: 流速
  bar: 判定条显示
  render-list: 判定线,分数,连击,等级,名字,进度,百分比,时间,暂停,噪域
  presets: 预设
  preset-button: 预设
  preset-create-title: 预设名称
  preset-created: 预设已创建
  preset-deleted: 预设已删除
  preset-replaced: 预设已替换
  preset-cannot-use-default: 不能使用 default
  preset-name: 预设名称
  preset-name-empty: 请输入预设名称
  cancel: 取消
  confirm: 确定
  preset-new: 新建
  preset-save: 保存
  preset-delete: 删除
  default-preset: 默认
  back: 返回
  settings-categories: 设置类别
  render-settings: 渲染设置
  expand-categories: 展开设置类别
  collapse-categories: 收起设置类别
  head-categories:
    output: 输出
    audio: 音频
    game: 游戏
    effect: 效果
    player: 玩家
    analysis: 节奏/手序
    hdr: HDR
    debug: 调试
  section:
    output: 分辨率与帧率
    encoder: 编码器
    bitrate: 码率
    performance: 性能
    volume: 音量
    audio: 音频格式
    speed: 谱面缩放与流速
    text: 文本与结算
    respack: 资源包
    note-scale: 音符缩放
    effects: 效果开关
    ui: UI 显示
    player: 个人信息
    challenge: 课题模式
    debug: 调试选项
</i18n>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, useId, watch } from 'vue';
import gsap from 'gsap';
import { useI18n } from 'vue-i18n';
const { t } = useI18n();

import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { VForm } from 'vuetify/components';
import { toast, anyFilter, toastError, RULES } from '@/common';
import type { HdrHandKey, HdrRhythmKey, HdrUiKey, RenderConfig } from '@/model';
import { renderAppearance, STEREO_STRENGTH_MAX } from '@/renderAppearance';
import {
  RHYTHM_DEFAULTS,
  RHYTHM_SPEED_MIN,
  RHYTHM_SPEED_MAX,
  deriveChartResolutionFromTarget,
  isRhythmSpeed,
  parseEvenResolution,
  rhythmStripHeight,
  withRhythmDefaults,
  type RhythmColors,
} from '@/rhythmConfig';
import {
  JUDGMENT_ZONE_DEFAULTS,
  JUDGMENT_ZONE_JUDGE_OPTIONS,
  JUDGMENT_ZONE_NOTE_OPTIONS,
  normalizeJudgmentZoneOpacity,
  withJudgmentZoneDefaults,
  type JudgmentZoneJudgeKey,
  type JudgmentZoneNoteKey,
} from '@/judgmentZoneConfig';
import TipSwitch from './TipSwitch.vue';
import JudgmentZoneOpacitySlider from './JudgmentZoneOpacitySlider.vue';
import RhythmColorPicker from './RhythmColorPicker.vue';
import PlatformColorPicker from './PlatformColorPicker.vue';
import { isAndroid, isIpad, isMobile } from '@/platform';
import { configuredRemoteBase, remoteAccessToken } from '@/renderServerConnection';
import { OptionCombobox, OptionSelect, OptionSwitch, OptionTextField } from './optionControls';
import ConfigCategoryWheel from './ConfigCategoryWheel.vue';
import RenderActionChevron from './RenderActionChevron.vue';
import { useWorkbenchSettings } from './workbenchSettings';

const props = withDefaults(defineProps<{
  initialConfig?: RenderConfig;
  chartPath?: string;
  chartLabel?: string;
  chartCover?: string | null;
  presetTarget?: string;
  workbench?: boolean;
  workbenchActive?: boolean;
}>(), { workbenchActive: true });
const emit = defineEmits<{ 'wheel-expanded': [expanded: boolean] }>();
const mobile = isMobile();
const android = isAndroid();
const ipad = isIpad();

// Phi-TKC's preset list, plus the 1920x1080 default (which was missing from it).
const RESOLUTIONS = ['1280x960', '1920x1440', '2560x1920', '3840x2560', '1920x1080', '2844x2132', '2388x1668', '1600x1080', '7680x5760'];
const FFMPEG_PRESETS = [
  { value: 'veryfast', title: 'VeryFast' },
  { value: 'faster', title: 'Faster' },
  { value: 'fast', title: 'Fast' },
  { value: 'medium', title: 'Medium' },
  { value: 'slow', title: 'Slow' },
  { value: 'slower', title: 'Slower' },
  { value: 'veryslow', title: 'VerySlow' },
];
// The Rust side picks a different whitespace-separated token depending on the selected
// encoder: CPU/QSV use token 0, NVENC token 1 (p1..p7) and AMF token 2 (speed/balanced/
// quality). A single "medium" therefore silently ignored the choice on NVENC/AMF.
const FFMPEG_PRESET_VALUES: Record<string, string> = {
  veryfast: 'veryfast p1 speed',
  faster: 'faster p2 speed',
  fast: 'fast p3 speed',
  medium: 'medium p4 balanced',
  slow: 'slow p6 quality',
  slower: 'slower p7 quality',
  veryslow: 'veryslow p7 quality',
};

const VIDEO_FORMAT = [
  { value: 'mp4', title: 'MP4' },
  { value: 'mov', title: 'MOV' },
];
const VIDEO_CODECS = [
  { value: 'h264', title: 'H.264' },
  { value: 'hevc', title: 'HEVC' },
  { value: 'av1', title: 'AV1' },
  { value: 'prores_422_hq', titleKey: 'codec-prores-hq' },
  { value: 'prores_422', titleKey: 'codec-prores' },
  { value: 'prores_422_lt', titleKey: 'codec-prores-lt' },
  { value: 'prores_422_proxy', titleKey: 'codec-prores-proxy' },
  { value: 'prores_4444', titleKey: 'codec-prores-4444' },
  { value: 'prores_4444_xq', titleKey: 'codec-prores-4444-xq' },
  { value: 'prores_4444_alpha', titleKey: 'codec-prores-4444-alpha' },
];
const ENCODER_TITLE_KEYS: Record<string, string> = {
  nvenc: 'encoder-nvenc', qsv: 'encoder-qsv', amf: 'encoder-amf',
  vulkan: 'encoder-vulkan', videotoolbox: 'encoder-videotoolbox',
  metal: 'encoder-metal', mediacodec: 'encoder-mediacodec', cpu: 'encoder-cpu',
  qualcomm: 'encoder-qualcomm', mediatek: 'encoder-mediatek',
};
const AUDIO_FORMATS = [
  { value: 'flac', title: 'FLAC' },
  { value: 'mp3', title: 'MP3' },
  { value: 'aac', title: 'AAC' },
  { value: 'opus', title: 'Opus' },
  { value: 'wav', title: 'WAV' },
  { value: 'lpcm', title: 'LPCM' },
  { value: 'alac', title: 'ALAC' },
];
const losslessMov = (format: string) => format === 'lpcm' || format === 'alac';
const pcmBitDepth = (format: string) => format === 'wav' || format === 'lpcm';
// The Rust side only accepts 16/24/32 — a 48 option here would be rejected at render time.
const AUDIO_BITS = [16, 24, 32];
const SAMPLE_RATES = [44100, 48000, 96000, 192000, 384000, 768000];
const STD_CHALLENGE_COLORS = ['white', 'green', 'blue', 'red', 'golden', 'rainbow'];

const form = ref<VForm>();
const activeCategory = ref('output');

function revealCategory(event: FocusEvent) {
  (event.currentTarget as HTMLElement).scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

const categories = [
  { key: 'output', icon: 'mdi-video-outline', labelKey: 'head-categories.output' },
  { key: 'recording', icon: 'mdi-music-note', labelKey: 'head-categories.audio' },
  { key: 'game', icon: 'mdi-gamepad-variant-outline', labelKey: 'head-categories.game' },
  { key: 'graphics', icon: 'mdi-palette-outline', labelKey: 'head-categories.effect' },
  { key: 'player', icon: 'mdi-account-outline', labelKey: 'head-categories.player' },
  { key: 'analysis', icon: 'mdi-music-note-eighth', labelKey: 'head-categories.analysis' },
  { key: 'hdr', icon: 'mdi-white-balance-sunny', labelKey: 'head-categories.hdr' },
  { key: 'debug', icon: 'mdi-bug-outline', labelKey: 'head-categories.debug' },
];

const resolution = ref('1920x1080');
const rhythmAnalysis = ref(RHYTHM_DEFAULTS.rhythmAnalysis);
const rhythmAutoBpm = ref(RHYTHM_DEFAULTS.rhythmAutoBpm);
const rhythmSpeed = ref(RHYTHM_DEFAULTS.rhythmSpeed);
const rhythmColors = ref<RhythmColors | null>(null);
const rhythmColorRevision = ref(0);
const rhythmTargetResolution = ref<string | null>('');
const rhythmTargetText = computed(() => (rhythmTargetResolution.value ?? '').trim());
const resolutionLockedByRhythm = computed(
  () => rhythmAnalysis.value && rhythmTargetText.value.length > 0,
);
const rhythmTargetResolutionRule = (value: unknown) => {
  const text = typeof value === 'string' ? value.trim() : '';
  if (!text) return true;
  const parsed = parseEvenResolution(text);
  if (!parsed) return t('rhythm-target-resolution-invalid');
  return deriveChartResolutionFromTarget(parsed[0], parsed[1]) !== null || t('rhythm-target-resolution-invalid');
};
const rhythmSpeedRule = (value: unknown) => isRhythmSpeed(value) || t('rhythm-speed-invalid');
const rhythmNotes = ref(['tap', 'hold']);
const rhythmNoteTypes = ['tap', 'drag', 'hold', 'flick'];
const rhythmDimensions = computed(() => {
  if (resolutionLockedByRhythm.value) {
    const parsed = parseEvenResolution(rhythmTargetText.value);
    if (!parsed) return null;
    return deriveChartResolutionFromTarget(parsed[0], parsed[1]);
  }
  if (typeof resolution.value !== 'string') return null;
  const parsed = parseEvenResolution(resolution.value);
  if (!parsed) return null;
  const [width, height] = parsed;
  const strip = rhythmStripHeight(width);
  return { width, height, strip, outputHeight: height + strip };
});
function toggleRhythmNote(kind: string) {
  rhythmNotes.value = rhythmNotes.value.includes(kind)
    ? rhythmNotes.value.filter((value) => value !== kind)
    : [...rhythmNotes.value, kind];
}
const judgmentZoneDisplay = ref(JUDGMENT_ZONE_DEFAULTS.judgmentZoneDisplay);
const judgmentZoneSweepUnion = ref(JUDGMENT_ZONE_DEFAULTS.judgmentZoneSweepUnion);
const challengeJudge = ref(JUDGMENT_ZONE_DEFAULTS.challengeJudge);
const judgmentZoneOpacityMin = ref(JUDGMENT_ZONE_DEFAULTS.judgmentZoneOpacityMin);
const judgmentZoneOpacityMax = ref(JUDGMENT_ZONE_DEFAULTS.judgmentZoneOpacityMax);
const judgmentZoneJudges = ref<JudgmentZoneJudgeKey[]>(JUDGMENT_ZONE_JUDGE_OPTIONS.map((item) => item.key));
const judgmentZoneNotes = ref<JudgmentZoneNoteKey[]>(JUDGMENT_ZONE_NOTE_OPTIONS.map((item) => item.key));
function toggleJudgmentZoneJudge(kind: JudgmentZoneJudgeKey) {
  judgmentZoneJudges.value = judgmentZoneJudges.value.includes(kind)
    ? judgmentZoneJudges.value.filter((value) => value !== kind)
    : [...judgmentZoneJudges.value, kind];
}
function toggleJudgmentZoneNote(kind: JudgmentZoneNoteKey) {
  judgmentZoneNotes.value = judgmentZoneNotes.value.includes(kind)
    ? judgmentZoneNotes.value.filter((value) => value !== kind)
    : [...judgmentZoneNotes.value, kind];
}
const fps = ref('60');
const sampleCount = ref(4);
const FALLBACK_MSAA_COUNTS = [1, 2, 4, 8];
const msaaCounts = ref<number[]>(FALLBACK_MSAA_COUNTS);
const msaaDevice = ref('');
const msaaItems = computed(() =>
  msaaCounts.value.map((n) => ({ title: n === 1 ? t('sample-count-off') : `${n}x`, value: n })),
);
const msaaMax = computed(() => msaaCounts.value[msaaCounts.value.length - 1] ?? 1);
const msaaHint = computed(() =>
  msaaDevice.value
    ? t('sample-count-device', { device: msaaDevice.value, max: msaaMax.value })
    : t('sample-count-unknown'),
);

function clampSampleCount(samples: number) {
  const usable = msaaCounts.value.filter((n) => n <= samples);
  return usable.length ? usable[usable.length - 1] : 1;
}

// The Vulkan backend reports the MSAA levels the physical device supports; the
// selector used to offer a free-form field, which let users pick unsupported
// values that silently fell back to 1x.
async function loadMsaaSupport() {
  try {
    const support = (await invoke('get_msaa_sample_counts')) as { device: string; counts: number[] };
    if (support?.counts?.length) {
      msaaCounts.value = support.counts;
      msaaDevice.value = support.device;
      sampleCount.value = clampSampleCount(sampleCount.value);
    }
  } catch {
    /* keep the fallback list */
  }
}
loadMsaaSupport();
const videoCodec = ref('h264');
const encoder = ref('auto');
const ffmpegPreset = ref('medium');
const bitrateControl = ref('CRF');
const bitrate = ref('28');
const hwAccel = ref(true);

// Mirrors `encoder_qp()` in src-tauri/src/render.rs: the Rust Vulkan encoder is
// constant-QP and H.264-only, so the existing CRF value *is* the QP.
const vulkanEligible = computed(
  () => hwAccel.value && !hdrEnabled.value && supportedEncoders.value.includes('vulkan')
    && videoCodec.value === 'h264' && (encoder.value === 'auto' || encoder.value === 'vulkan'),
);
const vulkanQp = computed(() => {
  if (bitrateControl.value.toUpperCase() !== 'CRF') return null;
  const crf = Number(bitrate.value.trim());
  return Number.isFinite(crf) ? Math.min(51, Math.max(1, Math.round(crf))) : 28;
});
const fxaa = ref(false);
const ffmpegThread = ref(false);
const audioFormat = ref('flac');
const audioBit = ref<number | undefined>(undefined);
const remoteBase = props.presetTarget ? configuredRemoteBase() : '';
const remoteAudioFormats = ref<string[]>([]);
const supportsAudioFormat = (format: string) => !losslessMov(format)
  || (remoteBase ? remoteAudioFormats.value.includes(format) : !android);
const audioFormatItems = computed(() => AUDIO_FORMATS.map(item => ({
  ...item,
  props: { disabled: !supportsAudioFormat(item.value) },
})));
const hasUnavailableAudioFormats = computed(() => audioFormatItems.value.some(item => item.props.disabled));
if (remoteBase) {
  void invoke<{ audioFormats?: string[] }>('remote_status', {
    base: remoteBase, accessToken: remoteAccessToken(remoteBase),
  }).then(status => { remoteAudioFormats.value = Array.isArray(status?.audioFormats) ? status.audioFormats : []; }).catch(() => {});
}
const targetAudio = ref(48000);
const volumeMusic = ref(1);
const volumeSfx = ref(1);
const bufferSize = ref(256);
const combo = ref('AUTOPLAY');
const watermark = ref('');
const endingLength = ref('-2.0');
const chartRatio = ref(1.0);
const noteSpeedFactor = ref(1.0);
const backgroundMode = ref<RenderConfig['backgroundMode']>('chart');
const backgroundOptions = computed(() => [
  { value: 'chart', title: t('background-chart') },
  { value: 'solid', title: t('background-solid') },
  { value: 'video', title: t('background-video') },
  { value: 'none', title: t('background-none') },
]);
const backgroundColor = ref('#000000');
const backgroundVideo = ref<string | null>(null);
const backgroundVideoPlayback = ref<RenderConfig['backgroundVideoPlayback']>('normal');
const backgroundVideoPlaybackOptions = computed(() => [
  { value: 'normal', title: t('background-video-normal') },
  { value: 'repeat', title: t('background-video-repeat') },
  { value: 'stretch', title: t('background-video-stretch') },
]);
const colorSpace = ref<RenderConfig['colorSpace']>('rec709');
const encoderSupport = ref<Record<string, Record<string, string[]>>>({});
const encoderProbeFailures = ref<Record<string, boolean>>({});
const encoderColorSpace = computed(() => colorSpace.value === 'srgb' ? 'rec709' : colorSpace.value);
const encoderAvailability = computed(() => encoderSupport.value[encoderColorSpace.value]);
const videoCodecs = computed(() => VIDEO_CODECS
  .filter((item) => encoderAvailability.value?.[item.value]?.length)
  .map((item) => ({
    value: item.value,
    title: 'title' in item ? item.title : t(item.titleKey),
  })));
const isProResCodec = computed(() => videoCodec.value.startsWith('prores_'));
const supportedEncoders = computed(() => encoderAvailability.value?.[videoCodec.value] ?? []);
const encoders = computed(() => {
  const hardware = supportedEncoders.value.filter((id) => id !== 'cpu');
  const options = hwAccel.value ? [...hardware] : [];
  if (supportedEncoders.value.includes('cpu')) options.push('cpu');
  if (!mobile && !isProResCodec.value && hwAccel.value && options.length > 1) options.unshift('auto');
  return options.map((value) => ({
    value,
    title: value === 'auto' ? t('encoder-auto') : t(ENCODER_TITLE_KEYS[value] ?? value),
  }));
});
const encoderStatus = computed(() => {
  if (encoderProbeFailures.value[encoderColorSpace.value]) return t('encoder-probe-failed');
  if (!encoderAvailability.value) return t('encoder-checking');
  return videoCodecs.value.length ? '' : t('encoder-unavailable');
});

watch(encoderColorSpace, async (space) => {
  if (encoderSupport.value[space]) return;
  delete encoderProbeFailures.value[space];
  try {
    encoderSupport.value[space] = await invoke<Record<string, string[]>>(
      'get_encoder_availability', { colorSpace: space },
    );
  } catch {
    encoderProbeFailures.value[space] = true;
  }
}, { immediate: true });

watch([videoCodec, hwAccel, encoderAvailability], () => {
  if (!encoderAvailability.value || !videoCodecs.value.length) return;
  if (!supportedEncoders.value.length) {
    videoCodec.value = videoCodecs.value[0].value;
  }
  if (!supportedEncoders.value.includes('cpu')) hwAccel.value = true;
  if (!encoders.value.some((option) => option.value === encoder.value)) {
    encoder.value = encoders.value[0]?.value ?? 'auto';
  }
});
type HdrSectionKey = keyof RenderConfig['hdrSettings'];
const HDR_UI_LABELS: Record<HdrUiKey, string> = {
  score: 'hdr-ui-score', combo: 'hdr-ui-combo', name: 'hdr-ui-name', level: 'hdr-ui-level',
  line: 'hdr-ui-line', pb: 'hdr-ui-pb', pause: 'hdr-ui-pause', progressText: 'hdr-ui-progress-text',
  timeText: 'hdr-ui-time-text', bar: 'hdr-ui-bar', scoreAim: 'hdr-ui-score-aim', watermark: 'hdr-ui-watermark',
};
const appearance = ref(renderAppearance());
const activeHdrSection = ref<HdrSectionKey>('blockArea');
const activeHdrUi = ref<HdrUiKey>('score');
const activeHdrRhythm = ref<HdrRhythmKey>('metronome');
const activeHdrHand = ref<HdrHandKey>('left');
const hdrEnabled = computed(() => colorSpace.value === 'rec2100_pq' || colorSpace.value === 'rec2100_hlg');
const activeHdrSetting = computed(() => {
  const hdr = appearance.value.hdrSettings;
  switch (activeHdrSection.value) {
    case 'ui': return hdr.ui[activeHdrUi.value];
    case 'rhythm': return hdr.rhythm[activeHdrRhythm.value];
    case 'handIndicator': return hdr.handIndicator[activeHdrHand.value];
    default: return hdr[activeHdrSection.value];
  }
});
const hdrSections = computed<Array<{ value: HdrSectionKey; title: string }>>(() => [
  { value: 'blockArea', title: t('hdr-block-area') },
  { value: 'note', title: t('hdr-note') },
  { value: 'background', title: t('hdr-background') },
  { value: 'ui', title: t('hdr-ui') },
  { value: 'rhythm', title: t('hdr-rhythm') },
  { value: 'handIndicator', title: t('hdr-hand-indicator') },
  { value: 'hitEffect', title: t('hdr-hit-effect') },
  { value: 'judgmentZone', title: t('hdr-judgment-zone') },
]);
const hdrUiOptions = computed(() => Object.entries(HDR_UI_LABELS).map(([value, label]) => ({ value, title: t(label) })));
const hdrRhythmOptions = computed(() => [
  { value: 'metronome', title: t('hdr-metronome') },
  { value: 'note', title: t('hdr-rhythm-note') },
  { value: 'value', title: t('hdr-note-value') },
]);
const handSides = [
  { value: 'left', label: 'hand-left', colorKey: 'handLeftColor', opacityKey: 'handLeftOpacity' },
  { value: 'right', label: 'hand-right', colorKey: 'handRightColor', opacityKey: 'handRightOpacity' },
] as const;
const hdrHandOptions = computed(() => handSides.map(({ value, label }) => ({ value, title: t(label) })));
const hdrModes = computed(() => [
  { value: 'sdr', title: t('hdr-sdr') },
  { value: 'mapped', title: t('hdr-mapped') },
  { value: 'custom', title: t('hdr-custom') },
]);
const stereoEnabled = ref(false);
async function chooseBackgroundVideo() {
  try {
    const selected = mobile ? await invoke<string | null>('pick_background_video') : await open({
      multiple: false,
      filters: [{ name: t('background-video'), extensions: ['mp4', 'mov', 'mkv', 'webm', 'm4v'] }, anyFilter()],
    });
    if (selected && typeof selected === 'string') backgroundVideo.value = selected;
  } catch (error) {
    toastError(error);
  }
}
const bar = ref(false);
const noteScale = ref(1);
const doubleHint = ref(true);
const aggressive = ref(false);
const disableParticle = ref(false);
const disableEffect = ref(false);
const render = ref<string[]>([]);
const DEFAULT_RENDER_LIST = ['Judge Line', 'Score', 'Combo', 'Level', 'Name', 'Progress', 'Percent', 'Time', 'Pause', 'Block Area'];
const renderList = ref(t('render-list').split(',').length === 10 ? t('render-list').split(',') : DEFAULT_RENDER_LIST);
function toggleRender(item: string) {
  const index = render.value.indexOf(item);
  if (index > -1) render.value.splice(index, 1);
  else render.value.push(item);
}

const playerAvatar = ref<string>();
const playerName = ref('');
const playerRks = ref('15.0');
const challengeRank = ref('45');
const challengeColor = ref(t('challenge-colors').split(',')[4]);
const chartDebug = ref(false);
const blockAreaUi = ref(false);
const flidX = ref(false);
const handSplit = ref(false);
const disableLoading = ref(false);

const videoFormat = ref('mp4');
const video = ref(false);
const forceMov = computed(() => isProResCodec.value || losslessMov(audioFormat.value));
watch([audioFormat, videoCodec, videoFormat], () => {
  if (isProResCodec.value && audioFormat.value === 'flac') {
    audioFormat.value = 'aac';
    toast(t('prores-flac-adjusted'), 'info');
  }
  if (forceMov.value) videoFormat.value = 'mov';
  if (audioFormat.value === 'flac' && videoFormat.value === 'mov') {
    videoFormat.value = 'mp4';
    toast(t('video-format-flac-error'), 'error');
  }
  video.value = videoFormat.value === 'mov';
});

interface Respack {
  name: string;
  path: string | null;
  index: number;
}
const DEFAULT_RESPACK: Respack = { name: t('respack-default'), path: null, index: 0 };
const respacks = ref([DEFAULT_RESPACK]);
const respack = ref(DEFAULT_RESPACK);
const respackImporting = ref(false);
async function updateRespacks() {
  try {
    const list = (await invoke('get_respacks')) as { name: string; path: string }[];
    respacks.value = [DEFAULT_RESPACK, ...list.map((obj, i) => ({ name: obj.name, path: obj.path, index: i + 1 }))];
    respack.value = respacks.value.find((x) => x.name === respack.value.name) || respacks.value[0];
  } catch (e) {
    toastError(e);
  }
}

interface Preset {
  name: string;
  key: string;
  config: RenderConfig;
}
const DEFAULT_PRESET: Preset = {
  name: t('default-preset'),
  key: 'default',
  config: {
    ...RHYTHM_DEFAULTS,
    resolution: [1920, 1080],
    ffmpegPreset: 'medium',
    endingLength: -2.0,
    disableLoading: true,
    chartDebug: false,
    blockAreaUi: false,
    flidX: false,
    chartRatio: 1,
    bufferSize: 256,
    fps: 60,
    hardwareAccel: true,
    videoCodec: 'h264',
    encoder: 'auto',
    colorSpace: 'rec709',
    backgroundMode: 'chart',
    backgroundColor: '#000000',
    backgroundVideo: null,
    backgroundVideoPlayback: 'normal',
    stereoEnabled: false,
    ...renderAppearance(),
    bitrateControl: 'CRF',
    bitrate: '28',
    targetAudio: 48000,
    video: false,
    audioBit: undefined,
    audioFormat: 'flac',
    background: false,
    aggressive: false,
    challengeColor: 'golden',
    challengeRank: 45,
    disableEffect: false,
    doubleHint: true,
    fxaa: false,
    noteScale: 1,
    particle: true,
    playerAvatar: null,
    playerName: '',
    playerRks: 15,
    sampleCount: 4,
    resPackPath: null,
    speed: 1,
    volumeMusic: 1,
    volumeSfx: 1,
    combo: 'AUTOPLAY',
    watermark: '',
    ffmpegThread: false,
    showProgressText: false,
    showTimeText: false,
    handSplit: false,
    noteSpeedFactor: 1.0,
    uiLine: true,
    uiBlockArea: true,
    uiScore: true,
    uiCombo: true,
    uiLevel: true,
    uiName: true,
    uiPb: true,
    uiPause: true,
    bar: false,
  },
};
const presets = ref([DEFAULT_PRESET]);
const preset = ref(DEFAULT_PRESET);
const presetExpanded = ref(false);
const settingsScroll = ref<HTMLElement>();
const workbenchSettingsId = `render-settings-${useId()}`;
const wheelCategories = computed(() => categories.map(({ labelKey, ...category }) => ({ ...category, label: t(labelKey) })));
const workbenchScroll = useWorkbenchSettings(settingsScroll, activeCategory, categories.map(({ key }) => key));
const wheelExpanded = ref(false);
const workbenchVisible = ref(false);
const workbenchRequested = computed(() => props.workbench && props.workbenchActive !== false);
let entranceFrame: number | undefined;

function setWheelExpanded(expanded: boolean) {
  if (wheelExpanded.value === expanded) return;
  wheelExpanded.value = expanded;
  emit('wheel-expanded', expanded);
}
function activateWorkbench() {
  if (entranceFrame !== undefined) cancelAnimationFrame(entranceFrame);
  if (!workbenchRequested.value) {
    workbenchVisible.value = false;
    workbenchScroll.cancelScroll();
    setWheelExpanded(false);
  } else {
    // Commit the hidden resting pose on the active layer before toggling
    // `is-stage-two` so both first-mount and repeat stage-1 -> stage-2 entries
    // run their CSS transition smoothly instead of snapping.
    entranceFrame = requestAnimationFrame(() => {
      entranceFrame = requestAnimationFrame(() => { workbenchVisible.value = true; });
    });
  }
}
onMounted(() => { if (workbenchRequested.value) activateWorkbench(); });
watch(workbenchRequested, () => activateWorkbench());
onUnmounted(() => {
  if (entranceFrame !== undefined) cancelAnimationFrame(entranceFrame);
});
const categoryDirection = ref<'forward' | 'backward'>('forward');
let categoryTween: gsap.core.Tween | undefined;

function selectCategory(key: string) {
  const current = categories.findIndex((category) => category.key === activeCategory.value);
  const next = categories.findIndex((category) => category.key === key);
  if (next === current) return;
  categoryTween?.kill();
  categoryDirection.value = next > current ? 'forward' : 'backward';
  activeCategory.value = key;
  if (settingsScroll.value) settingsScroll.value.scrollTop = 0;
  void nextTick(() => {
    const panel = settingsScroll.value && [...settingsScroll.value.querySelectorAll<HTMLElement>('.settings-stack')]
      .find((element) => getComputedStyle(element).display !== 'none');
    if (!panel) return;
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      gsap.set(panel, { clearProps: 'transform,opacity,visibility' });
      return;
    }
    const direction = categoryDirection.value === 'forward' ? 1 : -1;
    categoryTween = gsap.fromTo(panel, { x: direction * 24, autoAlpha: 0 }, {
      x: 0, autoAlpha: 1, duration: 0.24, ease: 'cubic.inOut',
      clearProps: 'transform,opacity,visibility',
    });
  });
}
onUnmounted(() => categoryTween?.kill());


async function updatePresets() {
  const currentKey = preset.value.key;
  try {
    const pairs = (await invoke('get_presets')) as Record<string, RenderConfig>;
    presets.value = [
      DEFAULT_PRESET,
      ...Object.keys(pairs)
        .sort()
        .map((key) => ({ name: key, key, config: pairs[key] })),
    ];
    const found = presets.value.find((x) => x.key === currentKey);
    preset.value = found || presets.value[0];
    applyConfig(preset.value.config);
  } catch (e) {
    toastError(e);
    preset.value = DEFAULT_PRESET;
    applyConfig(DEFAULT_PRESET.config);
  }
}

// Respacks must be loaded before applying the saved preset: applyConfig() resolves
// `resPackPath` against the respack list, and both calls used to race on mount.
async function initConfig() {
  await updateRespacks();
  await updatePresets();
  if (props.initialConfig) applyConfig(props.initialConfig);
}
void initConfig();
watch(() => props.initialConfig, (config) => {
  if (config) applyConfig(config);
});

async function chooseAvatar() {
  const file = await open({ filters: [{ name: 'Image', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }, anyFilter()] });
  if (file) playerAvatar.value = file as string;
}
async function openRespackFolder() {
  if (respackImporting.value) return;
  respackImporting.value = true;
  try {
    const imported = await invoke<string[]>('open_respack_folder');
    if (imported.length) {
      await updateRespacks();
      respack.value = respacks.value.find((item) => item.path === imported[0]) || respack.value;
    }
  } catch (e) {
    toastError(e);
    await updateRespacks();
  } finally {
    respackImporting.value = false;
  }
}

async function buildConfig(): Promise<RenderConfig | null> {
  const valid = form.value ? (await form.value.validate()).valid : true;
  if (!valid) {
    toast(t('has-error'), 'error');
    return null;
  }
  if (!isRhythmSpeed(rhythmSpeed.value)) {
    toast(t('rhythm-speed-invalid'), 'error');
    return null;
  }
  if (backgroundMode.value === 'video' && !backgroundVideo.value) {
    toast(t('background-video-required'), 'error');
    return null;
  }
  let w: number;
  let h: number;
  let resolvedTargetResolution: [number, number] | null = null;
  if (resolutionLockedByRhythm.value) {
    const parsedTarget = parseEvenResolution(rhythmTargetText.value);
    const derived = parsedTarget ? deriveChartResolutionFromTarget(parsedTarget[0], parsedTarget[1]) : null;
    if (!parsedTarget || !derived) {
      toast(t('rhythm-target-resolution-invalid'), 'error');
      return null;
    }
    w = derived.width;
    h = derived.height;
    resolvedTargetResolution = [parsedTarget[0], parsedTarget[1]];
  } else {
    const parsed = parseEvenResolution(resolution.value);
    if (!parsed) {
      toast(t('rules.resolution'), 'error');
      return null;
    }
    [w, h] = parsed;
  }
  if (!supportsAudioFormat(audioFormat.value)) {
    toast(t('lossless-audio-unavailable'), 'error');
    return null;
  }
  const challengeIndex = t('challenge-colors').split(',').indexOf(challengeColor.value);
  const [jzMin, jzMax] = normalizeJudgmentZoneOpacity(judgmentZoneOpacityMin.value, judgmentZoneOpacityMax.value);
  return {
    resolution: [w, h],
    rhythmAnalysis: rhythmAnalysis.value,
    rhythmAutoBpm: rhythmAutoBpm.value,
    rhythmTap: rhythmNotes.value.includes('tap'),
    rhythmDrag: rhythmNotes.value.includes('drag'),
    rhythmHold: rhythmNotes.value.includes('hold'),
    rhythmFlick: rhythmNotes.value.includes('flick'),
    rhythmSpeed: Number(rhythmSpeed.value),
    rhythmColors: rhythmColors.value ? [...rhythmColors.value] : null,
    rhythmTargetResolution: resolvedTargetResolution,
    judgmentZoneDisplay: judgmentZoneDisplay.value,
    judgmentZoneSweepUnion: judgmentZoneSweepUnion.value,
    challengeJudge: challengeJudge.value,
    judgmentZoneOpacityMin: jzMin,
    judgmentZoneOpacityMax: jzMax,
    judgmentZoneEarlyBad: judgmentZoneJudges.value.includes('earlyBad'),
    judgmentZoneEarlyGood: judgmentZoneJudges.value.includes('earlyGood'),
    judgmentZonePerfect: judgmentZoneJudges.value.includes('perfect'),
    judgmentZoneLateGood: judgmentZoneJudges.value.includes('lateGood'),
    judgmentZoneLateBad: judgmentZoneJudges.value.includes('lateBad'),
    judgmentZoneTap: judgmentZoneNotes.value.includes('tap'),
    judgmentZoneHold: judgmentZoneNotes.value.includes('hold'),
    judgmentZoneDrag: judgmentZoneNotes.value.includes('drag'),
    judgmentZoneFlick: judgmentZoneNotes.value.includes('flick'),
    ffmpegPreset: FFMPEG_PRESET_VALUES[ffmpegPreset.value] ?? ffmpegPreset.value,
    endingLength: parseFloat(endingLength.value),
    disableLoading: disableLoading.value,
    chartDebug: chartDebug.value,
    blockAreaUi: blockAreaUi.value,
    flidX: flidX.value,
    chartRatio: chartRatio.value,
    bufferSize: Number(bufferSize.value),
    fps: parseInt(fps.value, 10),
    hardwareAccel: hwAccel.value,
    videoCodec: videoCodec.value,
    encoder: encoder.value,
    colorSpace: colorSpace.value,
    backgroundMode: backgroundMode.value,
    backgroundColor: backgroundColor.value,
    backgroundVideo: backgroundVideo.value,
    backgroundVideoPlayback: backgroundVideoPlayback.value,
    stereoEnabled: stereoEnabled.value,
    ...renderAppearance(appearance.value),
    bitrateControl: bitrateControl.value,
    bitrate: bitrate.value,
    targetAudio: targetAudio.value,
    background: false,
    handSplit: handSplit.value,
    noteSpeedFactor: noteSpeedFactor.value,
    video: forceMov.value || video.value,
    audioBit: pcmBitDepth(audioFormat.value) ? audioBit.value : undefined,
    audioFormat: audioFormat.value,
    bar: bar.value,
    aggressive: aggressive.value,
    challengeColor: STD_CHALLENGE_COLORS[challengeIndex >= 0 ? challengeIndex : 4],
    challengeRank: parseInt(challengeRank.value, 10),
    disableEffect: disableEffect.value,
    doubleHint: doubleHint.value,
    fxaa: fxaa.value,
    noteScale: noteScale.value,
    particle: !disableParticle.value,
    playerAvatar: playerAvatar.value?.length ? playerAvatar.value : null,
    playerName: playerName.value,
    playerRks: parseFloat(playerRks.value),
    sampleCount: sampleCount.value,
    resPackPath: respack.value.path,
    speed: 1,
    volumeMusic: volumeMusic.value,
    volumeSfx: volumeSfx.value,
    combo: combo.value,
    watermark: watermark.value,
    ffmpegThread: ffmpegThread.value,
    uiLine: render.value.includes(renderList.value[0]),
    uiScore: render.value.includes(renderList.value[1]),
    uiCombo: render.value.includes(renderList.value[2]),
    uiLevel: render.value.includes(renderList.value[3]),
    uiName: render.value.includes(renderList.value[4]),
    uiPb: render.value.includes(renderList.value[5]),
    showProgressText: render.value.includes(renderList.value[6]),
    showTimeText: render.value.includes(renderList.value[7]),
    uiPause: render.value.includes(renderList.value[8]),
    uiBlockArea: render.value.includes(renderList.value[9]),
  };
}

function applyConfig(c: RenderConfig) {
  rhythmColorRevision.value += 1;
  const rhythm = withRhythmDefaults(c);
  rhythmAnalysis.value = rhythm.rhythmAnalysis;
  rhythmAutoBpm.value = rhythm.rhythmAutoBpm;
  rhythmSpeed.value = rhythm.rhythmSpeed;
  rhythmColors.value = rhythm.rhythmColors;
  rhythmTargetResolution.value = rhythm.rhythmTargetResolution ? rhythm.rhythmTargetResolution.join('x') : '';
  rhythmNotes.value = [
    rhythm.rhythmTap ? 'tap' : '',
    rhythm.rhythmDrag ? 'drag' : '',
    rhythm.rhythmHold ? 'hold' : '',
    rhythm.rhythmFlick ? 'flick' : '',
  ].filter(Boolean);
  const jz = withJudgmentZoneDefaults(c);
  judgmentZoneDisplay.value = jz.judgmentZoneDisplay;
  judgmentZoneSweepUnion.value = jz.judgmentZoneSweepUnion;
  challengeJudge.value = jz.challengeJudge;
  judgmentZoneOpacityMin.value = jz.judgmentZoneOpacityMin;
  judgmentZoneOpacityMax.value = jz.judgmentZoneOpacityMax;
  judgmentZoneJudges.value = ([
    jz.judgmentZoneEarlyBad ? 'earlyBad' : null,
    jz.judgmentZoneEarlyGood ? 'earlyGood' : null,
    jz.judgmentZonePerfect ? 'perfect' : null,
    jz.judgmentZoneLateGood ? 'lateGood' : null,
    jz.judgmentZoneLateBad ? 'lateBad' : null,
  ].filter(Boolean)) as JudgmentZoneJudgeKey[];
  judgmentZoneNotes.value = ([
    jz.judgmentZoneTap ? 'tap' : null,
    jz.judgmentZoneHold ? 'hold' : null,
    jz.judgmentZoneDrag ? 'drag' : null,
    jz.judgmentZoneFlick ? 'flick' : null,
  ].filter(Boolean)) as JudgmentZoneNoteKey[];
  resolution.value = c.resolution.join('x');
  ffmpegPreset.value = FFMPEG_PRESETS.some((x) => x.value === c.ffmpegPreset) ? c.ffmpegPreset : c.ffmpegPreset?.split(' ')[0] || 'medium';
  endingLength.value = String(c.endingLength);
  disableLoading.value = c.disableLoading;
  chartDebug.value = c.chartDebug;
  blockAreaUi.value = c.blockAreaUi ?? false;
  flidX.value = c.flidX;
  chartRatio.value = c.chartRatio;
  bufferSize.value = Number(c.bufferSize);
  fps.value = String(c.fps);
  hwAccel.value = c.hardwareAccel;
  videoCodec.value = c.videoCodec;
  encoder.value = c.encoder || 'auto';
  colorSpace.value = c.colorSpace || 'rec709';
  backgroundMode.value = c.backgroundMode ?? 'chart';
  backgroundColor.value = c.backgroundColor || '#000000';
  backgroundVideo.value = c.backgroundVideo || null;
  backgroundVideoPlayback.value = c.backgroundVideoPlayback ?? 'normal';
  stereoEnabled.value = c.stereoEnabled ?? false;
  appearance.value = renderAppearance(c);
  bitrateControl.value = c.bitrateControl;
  bitrate.value = c.bitrate;
  targetAudio.value = c.targetAudio;
  handSplit.value = c.handSplit ?? false;
  noteSpeedFactor.value = c.noteSpeedFactor;
  // Keep the format select and the `video` boolean in sync; buildConfig() sends only
  // the boolean, so a preset with MOV used to be displayed as MP4 (and vice versa).
  videoFormat.value = c.video || c.videoCodec.startsWith('prores_') || losslessMov(c.audioFormat) ? 'mov' : 'mp4';
  video.value = videoFormat.value === 'mov';
  audioFormat.value = c.audioFormat === 'flac' && c.videoCodec.startsWith('prores_') ? 'aac' : (c.audioFormat || 'flac');
  audioBit.value = c.audioBit;
  aggressive.value = c.aggressive;
  const challengeIndex = STD_CHALLENGE_COLORS.indexOf(c.challengeColor);
  challengeColor.value = t('challenge-colors').split(',')[challengeIndex >= 0 ? challengeIndex : 4];
  challengeRank.value = String(c.challengeRank);
  disableEffect.value = c.disableEffect;
  doubleHint.value = c.doubleHint;
  fxaa.value = c.fxaa;
  noteScale.value = c.noteScale;
  disableParticle.value = !(c.particle ?? true);
  playerAvatar.value = c.playerAvatar || undefined;
  playerName.value = c.playerName;
  playerRks.value = String(c.playerRks);
  sampleCount.value = clampSampleCount(Number(c.sampleCount ?? 4));
  respack.value = respacks.value.find((x) => x.path === c.resPackPath) || respacks.value[0];
  volumeMusic.value = c.volumeMusic;
  volumeSfx.value = c.volumeSfx;
  combo.value = c.combo;
  watermark.value = c.watermark;
  bar.value = c.bar ?? false;
  ffmpegThread.value = c.ffmpegThread ?? false;
  render.value = [];
  const list = renderList.value;
  if ((c.uiLine ?? true) && list[0]) render.value.push(list[0]);
  if ((c.uiScore ?? true) && list[1]) render.value.push(list[1]);
  if ((c.uiCombo ?? true) && list[2]) render.value.push(list[2]);
  if ((c.uiLevel ?? true) && list[3]) render.value.push(list[3]);
  if ((c.uiName ?? true) && list[4]) render.value.push(list[4]);
  if ((c.uiPb ?? true) && list[5]) render.value.push(list[5]);
  if ((c.showProgressText ?? false) && list[6]) render.value.push(list[6]);
  if ((c.showTimeText ?? false) && list[7]) render.value.push(list[7]);
  if ((c.uiPause ?? true) && list[8]) render.value.push(list[8]);
  if ((c.uiBlockArea ?? true) && list[9]) render.value.push(list[9]);
}
defineExpose({ buildConfig, applyConfig });

// `window.prompt` is a no-op in the iOS WKWebView, so preset naming uses a dialog.
let pendingPresetConfig: RenderConfig | null = null;
const presetNameDialog = ref(false);
const presetName = ref('');
const presetNameError = ref('');

async function createPreset() {
  const config = await buildConfig();
  if (!config) return;
  pendingPresetConfig = config;
  presetName.value = '';
  presetNameError.value = '';
  presetNameDialog.value = true;
}

async function confirmCreatePreset() {
  if (!pendingPresetConfig) return;
  const name = presetName.value.trim();
  if (!name) {
    presetNameError.value = t('preset-name-empty');
    return;
  }
  if (name === 'default') {
    presetNameError.value = t('preset-cannot-use-default');
    return;
  }
  try {
    await invoke('add_preset', { name, config: pendingPresetConfig });
    await updatePresets();
    preset.value = presets.value.find((x) => x.key === name) || presets.value[0];
    applyConfig(preset.value.config);
    toast(t('preset-created'), 'success');
    presetNameDialog.value = false;
    pendingPresetConfig = null;
  } catch (e) {
    toastError(e);
  }
}
async function deletePreset() {
  try {
    await invoke('remove_preset', { name: preset.value.key });
    await updatePresets();
    toast(t('preset-deleted'), 'success');
  } catch (e) {
    toastError(e);
  }
}
async function replacePreset() {
  const config = await buildConfig();
  if (!config) return;
  try {
    await invoke('remove_preset', { name: preset.value.key });
    await invoke('add_preset', { name: preset.value.key, config });
    await updatePresets();
    toast(t('preset-replaced'), 'success');
  } catch (e) {
    toastError(e);
  }
}
</script>

<template>
  <v-form ref="form" class="config-root" :class="{ 'option-layout': !android }" @submit.prevent>
    <!-- Category chips -->
    <div v-if="!workbench" class="cat-bar clear-glass">
      <button v-for="cat in categories" :key="cat.key" type="button" class="cat-chip" :class="{ 'is-active': activeCategory === cat.key }" @click="selectCategory(cat.key)" @focus="revealCategory">
        <v-icon :icon="cat.icon" size="18" />
        <span>{{ t(cat.labelKey) }}</span>
      </button>
    </div>

    <div class="config-body" :class="{
      'config-workbench-body': workbench,
      'is-ipad': ipad,
      'is-stage-two': workbenchVisible,
      'is-wheel-expanded': wheelExpanded,
    }">
      <div v-if="workbench" class="workbench-wheel-entry" :inert="!workbenchRequested">
        <ConfigCategoryWheel :enabled="workbenchRequested" :categories="wheelCategories" :current="activeCategory" :ipad="ipad"
          :controls="workbenchSettingsId" :label="t('settings-categories')" :expand-label="t('expand-categories')"
          :collapse-label="t('collapse-categories')" @select="workbenchScroll.goToCategory" @expanded="setWheelExpanded" />
      </div>
      <div class="settings-col" :inert="workbench && !workbenchRequested">
        <div ref="settingsScroll" class="settings-scroll" :id="workbench ? workbenchSettingsId : undefined"
          :tabindex="workbench ? 0 : undefined" :role="workbench ? 'region' : undefined"
          :aria-label="workbench ? t('render-settings') : undefined"
          @scroll.passive="workbench && workbenchScroll.onScroll()"
          @wheel="workbench && workbenchScroll.onWheel($event)"
          @pointerdown.passive="workbench && workbenchScroll.cancelScroll()"
          @touchstart.passive="workbench && workbenchScroll.onTouchStart($event)"
          @touchmove.passive="workbench && workbenchScroll.onTouchMove($event)"
          @touchend.passive="workbench && workbenchScroll.onTouchEnd($event)"
          @touchcancel.passive="workbench && workbenchScroll.onTouchEnd($event)"
          @keydown="workbench && workbenchScroll.onKeydown($event)">
          <!-- OUTPUT -->
          <div v-show="workbench || activeCategory === 'output'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'output'" :data-workbench-category="workbench ? 'output' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.output') }}</h2>
              <div class="card-label">{{ t('section.output') }}</div>
              <div class="field-row">
                <OptionCombobox
                  v-model="resolution"
                  :items="RESOLUTIONS"
                  :rules="resolutionLockedByRhythm ? [] : [RULES.non_empty, RULES.resolution]"
                  :disabled="resolutionLockedByRhythm"
                  :hint="android && resolutionLockedByRhythm ? t('rhythm-target-resolution-locked') : undefined"
                  :persistent-hint="android && resolutionLockedByRhythm"
                  :hide-details="android && resolutionLockedByRhythm ? false : true"
                  :label="t('resolution')"
                  density="compact"
                  variant="outlined"
                  />
              </div>
              <p v-if="!android && resolutionLockedByRhythm" class="field-hint">{{ t('rhythm-target-resolution-locked') }}</p>
              <div class="field-row two-col">
                <OptionTextField v-model="fps" :rules="[RULES.positiveInt]" :label="t('fps')" density="compact" variant="outlined" hide-details />
                <OptionSelect
                  v-model="sampleCount"
                  :items="msaaItems"
                  item-title="title"
                  item-value="value"
                  :label="t('sample-count')"
                  :hint="android ? msaaHint : undefined"
                  :persistent-hint="android"
                  :hide-details="android ? false : 'auto'"
                  density="compact"
                  variant="outlined" />
              </div>
              <div class="field-row">
                <OptionSelect
                  v-model="colorSpace"
                  :items="[
                    { title: t('color-space-rec2100-pq'), value: 'rec2100_pq' },
                    { title: t('color-space-rec2100-hlg'), value: 'rec2100_hlg' },
                    { title: t('color-space-rec709'), value: 'rec709' },
                    { title: t('color-space-srgb'), value: 'srgb' },
                  ]"
                  :label="t('color-space')"
                  density="compact"
                  variant="outlined"
                  hide-details />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.encoder') }}</div>
              <div class="field-row two-col">
                <OptionSelect
                  v-model="videoCodec"
                  :disabled="Boolean(encoderStatus)"
                  :items="videoCodecs"
                  item-title="title"
                  item-value="value"
                  :label="t('video-codec')"
                  density="compact"
                  variant="outlined"
                  hide-details />
                <OptionSelect
                  v-model="encoder"
                  :disabled="Boolean(encoderStatus)"
                  :items="encoders"
                  item-title="title"
                  item-value="value"
                  :label="t('encoder-select')"
                  density="compact"
                  variant="outlined"
                  hide-details />
              </div>
              <p v-if="encoderStatus" class="field-hint" role="status">{{ encoderStatus }}</p>
              <div class="field-row two-col">
                <OptionSelect v-model="ffmpegPreset" :items="FFMPEG_PRESETS" :label="t('ffmpeg-preset')" density="compact" variant="outlined" hide-details />
                <OptionSelect v-model="videoFormat" :items="VIDEO_FORMAT" :label="t('video-format')" density="compact" variant="outlined" hide-details :disabled="forceMov" />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.bitrate') }}</div>
              <div class="field-row two-col">
                <OptionSelect v-model="bitrateControl" :items="['CRF', 'CBR']" :label="t('bitrate-control')" density="compact" variant="outlined" hide-details />
                <OptionTextField v-model="bitrate" :rules="[RULES.non_empty]" :label="t('bitrate')" density="compact" variant="outlined" hide-details />
              </div>
              <p v-if="android && vulkanEligible && vulkanQp !== null" class="field-hint">
                {{ t('vulkan-qp-hint', { qp: vulkanQp }) }}
              </p>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.performance') }}</div>
              <div class="switch-grid">
                <TipSwitch v-model="hwAccel" :disabled="Boolean(encoderStatus) || !supportedEncoders.includes('cpu') || supportedEncoders.length < 2" :label="t('hw-accel')" :tooltip="t('hw-accel-tips')" density="compact" color="primary" />
                <TipSwitch v-model="fxaa" :label="t('fxaa')" :tooltip="t('fxaa-tips')" density="compact" color="primary" />
                <TipSwitch v-model="ffmpegThread" :label="t('ffmpeg-thread')" density="compact" color="primary" />
              </div>
            </div>
          </div>
          <!-- RECORDING -->
          <div v-show="workbench || activeCategory === 'recording'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'recording'" :data-workbench-category="workbench ? 'recording' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.audio') }}</h2>
              <div class="card-label">{{ t('section.volume') }}</div>
              <div class="slider-row">
                <v-icon icon="mdi-music-note" size="18" />
                <span class="slider-label">{{ t('volume-music') }}</span>
                <v-slider v-model="volumeMusic" :min="0" :max="2" :step="0.01" hide-details color="primary" />
                <span class="slider-val">{{ Math.round(volumeMusic * 100) }}%</span>
              </div>
              <div class="slider-row">
                <v-icon icon="mdi-volume-high" size="18" />
                <span class="slider-label">{{ t('volume-sfx') }}</span>
                <v-slider v-model="volumeSfx" :min="0" :max="2" :step="0.01" hide-details color="primary" />
                <span class="slider-val">{{ Math.round(volumeSfx * 100) }}%</span>
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.audio') }}</div>
              <div class="field-row two-col">
                <OptionSelect v-model="audioFormat" :items="audioFormatItems" :label="t('audio-format')" density="compact" variant="outlined" hide-details />
                <OptionSelect
                  v-model="audioBit"
                  :items="AUDIO_BITS"
                  :label="t('audio-bit-depth')"
                  density="compact"
                  variant="outlined"
                  hide-details
                  :disabled="!pcmBitDepth(audioFormat)" />
              </div>
              <div v-if="losslessMov(audioFormat) || hasUnavailableAudioFormats" class="field-row">
                <span class="text-caption" role="status">{{ t(!supportsAudioFormat(audioFormat) || !losslessMov(audioFormat) ? 'lossless-audio-unavailable' : 'lossless-audio-mov') }}</span>
              </div>
              <div class="switch-grid stereo-option">
                <TipSwitch v-model="stereoEnabled" :label="t('stereo')" density="compact" color="primary" />
              </div>
              <div v-if="stereoEnabled" class="slider-block">
                <div class="slider-header"><span>{{ t('stereo-strength') }}</span><span class="slider-val">{{ Math.round(appearance.stereoStrength * 100) }}%</span></div>
                <v-slider v-model="appearance.stereoStrength" :aria-label="t('stereo-strength')" :aria-valuetext="`${Math.round(appearance.stereoStrength * 100)}%`" :min="0" :max="STEREO_STRENGTH_MAX" :step="0.01" hide-details color="primary" />
              </div>
              <div class="field-row two-col">
                <OptionSelect v-model="targetAudio" :items="SAMPLE_RATES" :label="t('target_audio')" density="compact" variant="outlined" hide-details />
                <OptionTextField
                  v-model.number="bufferSize"
                  :rules="[RULES.positive]"
                  :label="t('buffer_size')"
                  type="number"
                  density="compact"
                  variant="outlined"
                  hide-details />
              </div>
            </div>
          </div>
          <!-- GAME -->
          <div v-show="workbench || activeCategory === 'game'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'game'" :data-workbench-category="workbench ? 'game' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.game') }}</h2>
              <div class="card-label">{{ t('section.speed') }}</div>
              <div class="slider-block">
                <div class="slider-header">
                  <span>{{ t('chart_ratio') }}</span
                  ><span class="slider-val">{{ chartRatio.toFixed(2) }}</span>
                </div>
                <v-slider v-model="chartRatio" :min="0.05" :max="1" :step="0.01" hide-details color="primary" />
              </div>
              <div class="slider-block">
                <div class="slider-header">
                  <span>{{ t('note-speed-factor') }}</span
                  ><span class="slider-val">{{ noteSpeedFactor.toFixed(2) }}</span>
                </div>
                <v-slider v-model="noteSpeedFactor" :min="0.1" :max="2" :step="0.01" hide-details color="primary" />
              </div>
              <div class="switch-grid">
                <OptionSwitch v-model="bar" :label="t('bar')" density="compact" color="primary" hide-details />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.text') }}</div>
              <div class="field-row two-col">
                <OptionTextField v-model="combo" :label="t('combo')" density="compact" variant="outlined" hide-details />
                <OptionTextField v-model="watermark" :label="t('watermark')" density="compact" variant="outlined" hide-details />
              </div>
              <div class="field-row">
                <OptionTextField v-model="endingLength" :rules="[RULES.number]" :label="t('ending-length')" density="compact" variant="outlined" hide-details />
              </div>
            </div>
          </div>
          <!-- GRAPHICS -->
          <div v-show="workbench || activeCategory === 'graphics'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'graphics'" :data-workbench-category="workbench ? 'graphics' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.effect') }}</h2>
              <div class="card-label">{{ t('section.respack') }}</div>
              <div class="respack-row">
                <OptionSelect
                  v-model="respack"
                  :items="respacks"
                  item-title="name"
                  return-object
                  :label="t('respack')"
                  density="compact"
                  variant="outlined"
                  hide-details
                  class="flex-grow-1" />
                <v-btn icon="mdi-refresh" size="small" variant="text" @click="updateRespacks" />
                <v-btn icon="mdi-folder-open" size="small" variant="text" :loading="respackImporting" @click="openRespackFolder" />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.note-scale') }}</div>
              <div class="slider-block">
                <div class="slider-header">
                  <span>{{ t('note-scale') }}</span
                  ><span class="slider-val">{{ noteScale.toFixed(2) }}</span>
                </div>
                <v-slider v-model="noteScale" :min="0" :max="5" :step="0.05" hide-details color="primary" />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.effects') }}</div>
              <div class="switch-grid">
                <TipSwitch v-model="doubleHint" :label="t('double-hint')" density="compact" color="primary" />
                <TipSwitch v-model="aggressive" :label="t('aggressive')" :tooltip="t('aggressive-tips')" density="compact" color="primary" />
                <TipSwitch v-model="disableParticle" :label="t('disable-particle')" density="compact" color="primary" />
                <TipSwitch v-model="disableEffect" :label="t('disable-effect')" density="compact" color="primary" />
                <TipSwitch v-model="appearance.hitEffectEnabled" :label="t('hit-effect-enabled')" density="compact" color="primary" />
              </div>
            </div>
            <div class="md3-card glass fluent-glass judgment-zone-card" :class="{ 'option-grid': !android }" v-glass>
              <div class="switch-grid">
                <TipSwitch v-model="judgmentZoneDisplay" :label="t('judgment-zone-display')" :tooltip="t('judgment-zone-description')" density="compact" color="primary" hide-details />
                <TipSwitch v-model="challengeJudge" :label="t('challenge-judge')" :tooltip="t('challenge-judge-tips')" density="compact" color="primary" hide-details />
              </div>
              <div v-if="judgmentZoneDisplay" class="rhythm-options">
                <TipSwitch v-model="judgmentZoneSweepUnion" :label="t('judgment-zone-sweep-union')" :tooltip="t('judgment-zone-sweep-union-tips')" density="compact" color="primary" hide-details />
                <JudgmentZoneOpacitySlider
                  v-model:min-value="judgmentZoneOpacityMin"
                  v-model:max-value="judgmentZoneOpacityMax"
                  :label="t('judgment-zone-opacity')"
                  :min-label="t('judgment-zone-opacity-min')"
                  :max-label="t('judgment-zone-opacity-max')"
                />
                <div class="card-label">{{ t('judgment-zone-judges') }}</div>
                <div class="jz-judge-grid" role="group" :aria-label="t('judgment-zone-judges')">
                  <button
                    v-for="item in JUDGMENT_ZONE_JUDGE_OPTIONS"
                    :key="item.key"
                    type="button"
                    class="ui-chip rhythm-note-chip"
                    :class="{ 'is-on': judgmentZoneJudges.includes(item.key) }"
                    :aria-pressed="judgmentZoneJudges.includes(item.key)"
                    @click="toggleJudgmentZoneJudge(item.key)"
                  >
                    <v-icon :icon="judgmentZoneJudges.includes(item.key) ? 'mdi-checkbox-marked' : 'mdi-checkbox-blank-outline'" size="16" />
                    <span>{{ item.label }}</span>
                  </button>
                </div>
                <div class="card-label">{{ t('judgment-zone-notes') }}</div>
                <div class="rhythm-note-grid" role="group" :aria-label="t('judgment-zone-notes')">
                  <button
                    v-for="item in JUDGMENT_ZONE_NOTE_OPTIONS"
                    :key="item.key"
                    type="button"
                    class="ui-chip rhythm-note-chip"
                    :class="{ 'is-on': judgmentZoneNotes.includes(item.key) }"
                    :aria-pressed="judgmentZoneNotes.includes(item.key)"
                    @click="toggleJudgmentZoneNote(item.key)"
                  >
                    <v-icon :icon="judgmentZoneNotes.includes(item.key) ? 'mdi-checkbox-marked' : 'mdi-checkbox-blank-outline'" size="16" />
                    <span>{{ item.label }}</span>
                  </button>
                </div>
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.ui') }}</div>
              <OptionSelect v-model="backgroundMode" :items="backgroundOptions" :label="t('background-type')"
                density="compact" variant="outlined" hide-details />
              <div v-if="backgroundMode === 'solid'" class="color-picker-row field-label">
                <span>{{ t('background-color') }}</span>
                <PlatformColorPicker v-model="backgroundColor" :label="t('background-color')" />
              </div>
              <template v-if="backgroundMode === 'video'">
                <div class="field-row background-video-row">
                  <OptionTextField
                    v-if="!mobile"
                    v-model="backgroundVideo"
                    :label="t('background-video-path')"
                    density="compact"
                    variant="outlined"
                    hide-details />
                  <v-btn variant="outlined" prepend-icon="mdi-folder-open-outline" @click="chooseBackgroundVideo">{{ t('background-choose-video') }}</v-btn>
                </div>
                <OptionSelect v-model="backgroundVideoPlayback" :items="backgroundVideoPlaybackOptions" :label="t('background-video-playback')"
                  density="compact" variant="outlined" hide-details />
              </template>
              <div class="ui-grid">
                <component :is="workbench ? 'button' : 'div'" v-for="(item, index) in renderList" :key="index"
                  class="ui-chip" :class="{ 'is-on': render.includes(item) }" :type="workbench ? 'button' : undefined"
                  :aria-pressed="workbench ? render.includes(item) : undefined" @click="toggleRender(item)">
                  <v-icon :icon="render.includes(item) ? 'mdi-checkbox-marked' : 'mdi-checkbox-blank-outline'" size="16" />
                  <span>{{ item }}</span>
                </component>
              </div>
              <div class="switch-grid">
                <TipSwitch v-model="blockAreaUi" :label="t('block-area-ui')" :tooltip="t('block-area-ui-tips')" density="compact" color="primary" />
              </div>
            </div>
          </div>
          <!-- PLAYER -->
          <div v-show="workbench || activeCategory === 'player'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'player'" :data-workbench-category="workbench ? 'player' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.player') }}</h2>
              <div class="card-label">{{ t('section.player') }}</div>
              <div class="avatar-row">
                <v-avatar size="56" color="surface-variant">
                  <v-img v-if="playerAvatar" :src="convertFileSrc(playerAvatar)" />
                  <v-icon v-else icon="mdi-account" size="32" />
                </v-avatar>
                <v-btn @click="chooseAvatar" variant="outlined" size="small">{{ t('player-avatar') }}</v-btn>
              </div>
              <div class="field-row two-col">
                <OptionTextField v-model="playerName" :label="t('player-name')" density="compact" variant="outlined" hide-details />
                <OptionTextField v-model="playerRks" :rules="[RULES.number]" :label="t('player-rks')" density="compact" variant="outlined" hide-details />
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <div class="card-label">{{ t('section.challenge') }}</div>
              <div class="field-row two-col">
                <OptionTextField v-model="challengeRank" :rules="[RULES.positiveInt]" :label="t('challenge-rank')" density="compact" variant="outlined" hide-details />
                <OptionSelect v-model="challengeColor" :items="t('challenge-colors').split(',')" :label="t('challenge-color')" density="compact" variant="outlined" hide-details />
              </div>
            </div>
          </div>
          <!-- RHYTHM / HAND SPLIT -->
          <div v-show="workbench || activeCategory === 'analysis'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'analysis'" :data-workbench-category="workbench ? 'analysis' : undefined">
            <div class="md3-card glass fluent-glass rhythm-card" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.analysis') }}</h2>
              <TipSwitch v-model="rhythmAnalysis" :label="t('rhythm-analysis')" density="compact" color="primary" hide-details />
              <div v-if="rhythmAnalysis" class="rhythm-options">
                <TipSwitch v-model="rhythmAutoBpm" :label="t('rhythm-auto-bpm')" density="compact" color="primary" hide-details />
                <div class="card-label">{{ t('rhythm-note-types') }}</div>
                <div class="rhythm-note-grid" role="group" :aria-label="t('rhythm-note-types')">
                  <button v-for="kind in rhythmNoteTypes" :key="kind" type="button" class="ui-chip rhythm-note-chip"
                    :class="{ 'is-on': rhythmNotes.includes(kind) }" :aria-pressed="rhythmNotes.includes(kind)"
                    @click="toggleRhythmNote(kind)">
                    <v-icon :icon="rhythmNotes.includes(kind) ? 'mdi-checkbox-marked' : 'mdi-checkbox-blank-outline'" size="16" />
                    <span>{{ kind[0].toUpperCase() + kind.slice(1) }}</span>
                  </button>
                </div>
                <p v-if="android && !rhythmNotes.length" class="field-hint">{{ t('rhythm-empty') }}</p>
                <div class="rhythm-speed-control">
                  <div class="field-label">{{ t('rhythm-speed') }} <span>{{ rhythmSpeed.toFixed(1) }}×</span></div>
                  <v-slider v-model="rhythmSpeed" class="rhythm-speed" color="primary" thumb-label="always"
                    :min="RHYTHM_SPEED_MIN" :max="RHYTHM_SPEED_MAX" :step="0.1" :rules="[rhythmSpeedRule]"
                    hide-details density="compact" />
                  <p v-if="android" class="field-hint">{{ t('rhythm-speed-hint') }}</p>
                </div>
                <div class="field-row">
                  <OptionTextField
                    v-model="rhythmTargetResolution"
                    :label="t('rhythm-target-resolution')"
                    :placeholder="t('rhythm-target-resolution-placeholder')"
                    :rules="[rhythmTargetResolutionRule]"
                    clearable
                    density="compact"
                    variant="outlined"
                    hide-details="auto" />
                </div>
                <p v-if="android" class="field-hint">{{ t('rhythm-target-resolution-hint') }}</p>
                <RhythmColorPicker v-model="rhythmColors" :chart-path="chartPath" :chart-label="chartLabel"
                  :chart-cover="chartCover" :revision="rhythmColorRevision" />
                <div v-if="(android || resolutionLockedByRhythm) && rhythmDimensions" class="rhythm-size" aria-live="polite">
                  <span class="rhythm-output">{{ t('rhythm-output', { width: rhythmDimensions.width, height: rhythmDimensions.outputHeight }) }}</span>
                  <p class="field-hint">{{ t('rhythm-canvas', rhythmDimensions) }}</p>
                </div>
              </div>
            </div>
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <TipSwitch v-model="handSplit" :label="t('hand-split')" density="compact" color="primary" hide-details />
              <template v-if="handSplit">
                <fieldset v-for="side in handSides" :key="side.value" class="hand-overlay">
                  <legend class="card-label">{{ t(side.label) }}</legend>
                  <div class="color-picker-row field-label">
                    <span>{{ t('hand-overlay-color') }}</span>
                    <PlatformColorPicker v-model="appearance[side.colorKey]" :label="t('hand-color-for-side', { side: t(side.label) })" />
                  </div>
                  <div class="slider-block">
                    <div class="slider-header">
                      <span>{{ t('hand-overlay-opacity') }}</span>
                      <span class="slider-val">{{ Math.round(appearance[side.opacityKey] * 100) }}%</span>
                    </div>
                    <v-slider v-model="appearance[side.opacityKey]" :aria-label="t('hand-opacity-for-side', { side: t(side.label) })"
                      :aria-valuetext="`${Math.round(appearance[side.opacityKey] * 100)}%`" :min="0" :max="1" :step="0.01" hide-details color="primary" />
                  </div>
                </fieldset>
                <p v-if="android" class="field-hint hand-opacity-hint">{{ t('hand-opacity-hint') }}</p>
              </template>
            </div>
          </div>
          <!-- HDR -->
          <div v-show="workbench || activeCategory === 'hdr'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'hdr'" :data-workbench-category="workbench ? 'hdr' : undefined">
            <div class="md3-card glass fluent-glass hdr-card" :class="{ 'option-grid': !android }" v-glass :aria-disabled="!hdrEnabled">
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.hdr') }}</h2>
              <div class="card-label">{{ t('hdr') }}</div>
              <p v-if="android && !hdrEnabled" class="field-hint">{{ t('hdr-disabled') }}</p>
              <v-tabs v-model="activeHdrSection" :aria-label="t('hdr-section')"
                class="hdr-tabs clear-glass" height="48" :show-arrows="true" :disabled="!hdrEnabled">
                <v-tab v-for="section in hdrSections" :key="section.value" :value="section.value" :ripple="false">
                  {{ section.title }}
                </v-tab>
              </v-tabs>
              <v-tabs v-if="activeHdrSection === 'ui'" v-model="activeHdrUi" :aria-label="t('hdr-ui-element')"
                class="hdr-tabs clear-glass" height="48" :show-arrows="true" :disabled="!hdrEnabled">
                <v-tab v-for="option in hdrUiOptions" :key="option.value" :value="option.value" :ripple="false">
                  {{ option.title }}
                </v-tab>
              </v-tabs>
              <v-tabs v-else-if="activeHdrSection === 'rhythm'" v-model="activeHdrRhythm" :aria-label="t('hdr-rhythm-element')"
                class="hdr-tabs clear-glass" height="48" :show-arrows="true" :disabled="!hdrEnabled">
                <v-tab v-for="option in hdrRhythmOptions" :key="option.value" :value="option.value" :ripple="false">
                  {{ option.title }}
                </v-tab>
              </v-tabs>
              <v-tabs v-else-if="activeHdrSection === 'handIndicator'" v-model="activeHdrHand" :aria-label="t('hdr-hand-side')"
                class="hdr-tabs clear-glass" height="48" :show-arrows="true" :disabled="!hdrEnabled">
                <v-tab v-for="option in hdrHandOptions" :key="option.value" :value="option.value" :ripple="false">
                  {{ option.title }}
                </v-tab>
              </v-tabs>
              <OptionSelect v-model="activeHdrSetting.mode" :items="hdrModes" :label="t('hdr-mode')"
                density="compact" variant="outlined" hide-details :disabled="!hdrEnabled" />
              <template v-if="hdrEnabled && activeHdrSetting.mode === 'custom'">
                <div class="card-label">{{ t('hdr-tone-mapping') }}</div>
                <div class="field-row">
                  <OptionTextField v-model.number="activeHdrSetting.peakNits" :label="t('hdr-peak')" type="number" :min="100" :max="10000" :rules="[RULES.positive]" density="compact" variant="outlined" hide-details />
                </div>
                <div v-for="control in ([
                  { key: 'knee', label: 'hdr-knee', min: 0, max: 1, step: 0.01 },
                  { key: 'power', label: 'hdr-power', min: 0.1, max: 4, step: 0.01 },
                  { key: 'shadowGain', label: 'hdr-shadow', min: 0, max: 4, step: 0.01 },
                ] as const)" :key="control.key" class="slider-block">
                  <div class="slider-header"><span>{{ t(control.label) }}</span><span class="slider-val">{{ activeHdrSetting[control.key].toFixed(2) }}</span></div>
                  <v-slider v-model="activeHdrSetting[control.key]" :aria-label="t(control.label)" :min="control.min" :max="control.max" :step="control.step" hide-details color="primary" />
                </div>
                <div class="card-label">{{ t('hdr-gamut') }}</div>
                <div class="slider-block">
                  <div class="slider-header"><span>{{ t('hdr-chroma') }}</span><span class="slider-val">{{ activeHdrSetting.chromaScale.toFixed(2) }}</span></div>
                  <v-slider v-model="activeHdrSetting.chromaScale" :aria-label="t('hdr-chroma')" :min="0" :max="2" :step="0.01" hide-details color="primary" />
                </div>
                <OptionSelect v-model="activeHdrSetting.gamutClip" :items="[
                  { title: t('hdr-hard'), value: 'hard' }, { title: t('hdr-soft'), value: 'soft' },
                ]" :label="t('hdr-gamut-clip')" density="compact" variant="outlined" hide-details />
              </template>
            </div>
          </div>
          <!-- DEBUG -->
          <div v-show="workbench || activeCategory === 'debug'" class="settings-stack"
            :inert="!workbench && activeCategory !== 'debug'" :data-workbench-category="workbench ? 'debug' : undefined">
            <div class="md3-card glass fluent-glass" :class="{ 'option-grid': !android }" v-glass>
              <h2 v-if="workbench" class="workbench-category-title">{{ t('head-categories.debug') }}</h2>
              <div class="card-label">{{ t('section.debug') }}</div>
              <div class="switch-grid">
                <OptionSwitch v-model="chartDebug" :label="t('chart_debug')" density="compact" color="primary" hide-details />
                <OptionSwitch v-model="flidX" :label="t('flid_x')" density="compact" color="primary" hide-details />
                <TipSwitch v-model="disableLoading" :label="t('disable-loading')" :tooltip="t('disable-loading-tips')" density="compact" color="warning" />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <Teleport :to="props.presetTarget || 'body'" :disabled="!props.presetTarget">
      <div class="preset-controls" :class="{ 'is-expanded': presetExpanded, 'is-inline': !props.presetTarget }" @keydown.esc="presetExpanded = false">
        <button type="button" class="preset-toggle blur-glass" :aria-expanded="presetExpanded" aria-controls="render-preset-drawer" @click="presetExpanded = !presetExpanded">
          <span>{{ t('preset-button') }}</span>
          <RenderActionChevron :left="!presetExpanded" />
        </button>
        <Transition name="preset-reveal">
          <div v-if="presetExpanded" id="render-preset-drawer" class="preset-drawer blur-glass" role="group" :aria-label="t('presets')">
            <OptionSelect
              :model-value="preset"
              @update:model-value="(val: Preset) => { preset = val; applyConfig(val.config); }"
              :items="presets" item-title="name" :label="t('presets')"
              density="compact" variant="outlined" hide-details return-object class="preset-select" />
            <div class="preset-actions">
              <v-btn variant="tonal" color="primary" size="small" prepend-icon="mdi-plus" @click="createPreset">{{ t('preset-new') }}</v-btn>
              <v-btn variant="tonal" color="primary" size="small" prepend-icon="mdi-content-save" @click="preset.key === 'default' ? createPreset() : replacePreset()">{{ t('preset-save') }}</v-btn>
              <v-btn variant="tonal" color="error" size="small" :aria-label="t('preset-delete')" icon="mdi-delete" :disabled="preset.key === 'default'" @click="deletePreset" />
            </div>
          </div>
        </Transition>
      </div>
    </Teleport>

    <!-- Preset name dialog (replaces window.prompt, which iOS WKWebView ignores) -->
    <v-dialog v-model="presetNameDialog" max-width="420">
      <v-card class="glass fluent-glass">
        <v-card-title>{{ t('preset-create-title') }}</v-card-title>
        <v-card-text>
          <OptionTextField
            v-model="presetName"
            :label="android ? undefined : t('preset-name')"
            autofocus
            variant="outlined"
            density="compact"
            :error-messages="presetNameError"
            @keyup.enter="confirmCreatePreset"
          />
        </v-card-text>
        <v-card-actions class="justify-end">
          <v-btn variant="text" @click="presetNameDialog = false">{{ t('cancel') }}</v-btn>
          <v-btn color="primary" @click="confirmCreatePreset">{{ t('confirm') }}</v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </v-form>
</template>

<style scoped>
.config-root {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  background: transparent;
  font-family: inherit;
}

.cat-bar {
  display: flex;
  gap: 8px;
  padding: 10px 16px;
  margin: 0 16px;
  flex-shrink: 0;
  overflow-x: auto;
  overflow-y: hidden;
  overscroll-behavior: none;
}
.cat-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 14px;
  border: 1px solid rgba(var(--main-color-rgb), 0.15);
  border-radius: 20px;
  background: transparent;
  color: rgba(var(--main-color-rgb), 0.55);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: all 0.2s;
  transition-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
  font-family: inherit;
}
.hdr-tabs {
  min-width: 0;
  border-radius: 12px;
}
/* Vuetify scrolls this inner viewport. Hiding its overflow clips the later tabs on touch. */
.hdr-tabs :deep(.v-slide-group__container) {
  min-width: 0;
  overflow-x: auto;
  touch-action: pan-x pan-y;
  overscroll-behavior-x: contain;
}
.hdr-tabs :deep(.v-slide-group__prev),
.hdr-tabs :deep(.v-slide-group__next) {
  min-width: 36px;
  flex-basis: 36px;
}
.hdr-tabs :deep(.v-tab) {
  flex: 0 0 auto;
  padding-inline: 12px;
  color: rgba(var(--main-color-rgb), 0.55);
  white-space: nowrap;
}
.hdr-tabs :deep(.v-btn__overlay) {
  display: none;
}
.cat-chip:hover,
.hdr-tabs :deep(.v-tab:hover) {
  background: rgba(var(--main-color-rgb), 0.08);
  color: rgba(var(--main-color-rgb), 0.85);
}
.cat-chip.is-active,
.hdr-tabs :deep(.v-tab[aria-selected='true']) {
  background: rgba(var(--main-color-rgb), 0.15);
  color: var(--main-color);
}
.cat-chip.is-active {
  border-color: rgba(var(--main-color-rgb), 0.4);
}
.hdr-tabs :deep(.v-tab:focus-visible) {
  outline: 2px solid var(--main-color);
  outline-offset: -2px;
}

.config-body {
  flex: 1;
  display: flex;
  gap: 12px;
  min-height: 0;
  padding: 0 16px;
  overflow: hidden;
}

/* LEFT column */
.settings-col {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.settings-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: none;
  padding-right: 4px;
  position: relative;
}
.settings-stack {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

/* ===== Cards ===== */
.md3-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  transition:
    border-color 0.2s,
    box-shadow 0.2s;
  transition-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
  cursor: default;
}
.md3-card.option-grid { display: grid; }
.option-layout .option-grid :is(.field-row, .switch-grid, .rhythm-options) { display: contents; }
.option-layout .option-grid :is(.card-label, .hdr-tabs, .field-hint, .ui-grid, .rhythm-note-grid, .rhythm-colors, .respack-row) {
  grid-column: 1 / -1;
  min-inline-size: 0;
}
.option-layout .option-grid :is(.jz-opacity-slider, .jz-judge-grid) {
  grid-column: 1 / -1;
  min-inline-size: 0;
}
.option-layout .option-grid :is(.slider-row, .slider-block, .rhythm-speed-control, .color-picker-row) {
  min-inline-size: 0;
  max-inline-size: 280px;
}
.option-layout .option-grid .slider-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  gap: 4px 8px;
}
.option-layout .option-grid .slider-row :deep(.v-slider) { grid-column: 1 / -1; grid-row: 2; }
.option-layout .option-grid .slider-label { min-width: 0; }
.option-layout .option-grid .background-video-row > .v-btn { justify-self: start; max-inline-size: 100%; }
.option-layout .option-grid .respack-row > .option-field { flex: 0 1 450px; }
.preset-drawer .option-field.preset-select { min-inline-size: min(190px, 100%); }
.color-picker-row { display: flex; gap: 8px; align-items: center; justify-content: space-between; }
.background-video-row { align-items: center; }
.background-video-row :deep(.v-input) { min-width: 0; }
.field-label { color: rgba(var(--main-color-rgb), 0.75); font-size: 13px; }
.hand-overlay {
  display: grid;
  gap: 8px;
  min-inline-size: 0;
  margin: 0;
  padding: 8px 12px 4px;
  border: 1px solid rgba(var(--main-color-rgb), 0.22);
  border-radius: 12px;
}
.hand-overlay legend { padding-inline: 4px; }
.hand-opacity-hint { margin-top: 0; }
@media (max-width: 600px) {
  .background-video-row { flex-wrap: wrap; }
  .background-video-row :deep(.v-input) { flex-basis: 100%; }
}
.stereo-option { display: block; }
.card-label {
  font-size: 11px;
  font-weight: 700;
  color: rgba(var(--main-color-rgb), 0.7);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.field-row {
  display: flex;
  gap: 10px;
}
.field-row.two-col {
  display: grid;
  grid-template-columns: 1fr 1fr;
}
.switch-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 8px;
}

.slider-row {
  display: flex;
  align-items: center;
  gap: 10px;
  color: rgba(var(--main-color-rgb), 0.7);
}

.slider-label {
  min-width: 56px;
  font-size: 13px;
  color: rgba(var(--main-color-rgb), 0.55);
}
.slider-val {
  min-width: 40px;
  text-align: right;
  font-size: 13px;
  font-weight: 600;
  color: var(--main-color);
  font-family: 'Consolas', monospace;
}

.slider-block {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.slider-header {
  display: flex;
  justify-content: space-between;
  font-size: 13px;
  color: rgba(var(--main-color-rgb), 0.6);
}

.respack-row {
  display: flex;
  gap: 8px;
  align-items: center;
}
.avatar-row {
  display: flex;
  align-items: center;
  gap: 16px;
}

.ui-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
  gap: 6px;
}
.ui-chip {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 7px 10px;
  background: rgba(var(--bg-color-rgb), 0.5);
  border: 1px solid rgba(var(--main-color-rgb), 0.1);
  border-radius: 12px;
  cursor: pointer;
  font-size: 12px;
  color: rgba(var(--main-color-rgb), 0.5);
  transition: all 0.2s cubic-bezier(0.65, 0, 0.35, 1);
  user-select: none;
  white-space: nowrap;
}
.ui-chip:hover {
  background: rgba(var(--main-color-rgb), 0.08);
}
.ui-chip.is-on {
  background: rgba(var(--main-color-rgb), 0.12);
  border-color: rgba(var(--main-color-rgb), 0.3);
  color: var(--main-color);
}

.preset-controls {
  position: relative;
  width: 112px;
  height: 52px;
  flex: 0 0 auto;
}
.preset-controls.is-inline { margin: 12px 16px; }
.preset-toggle {
  width: 112px;
  height: 52px;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border-radius: 16px;
  font-family: inherit;
  color: var(--main-color);
  font-size: 16px;
  font-weight: 700;
  cursor: pointer;
}
.preset-toggle:focus-visible { outline: 2px solid var(--main-color); outline-offset: 3px; }
.preset-drawer {
  position: absolute;
  left: 124px;
  bottom: 0;
  display: flex;
  align-items: center;
  gap: 10px;
  width: min(460px, calc(100vw - 360px));
  height: 52px;
  padding: 6px 10px;
  border-radius: 16px;
  transform-origin: left center;
}
.preset-select { flex: 1; min-width: 100px; }
.preset-actions { display: flex; align-items: center; gap: 6px; }
.preset-actions :deep(.v-btn--icon) { width: 32px; height: 32px; }
.preset-reveal-enter-active,
  .preset-reveal-leave-active { transition: opacity 0.5s cubic-bezier(0.65, 0, 0.35, 1), transform 0.5s cubic-bezier(0.65, 0, 0.35, 1); }
.preset-reveal-enter-from,
.preset-reveal-leave-to { opacity: 0; transform: translateX(-10px) scaleX(0.96); }
@media (max-width: 900px) {
  .preset-drawer {
    left: 0;
    bottom: 64px;
    width: min(460px, calc(100vw - 24px));
    height: auto;
    min-height: 52px;
    flex-wrap: wrap;
  }
  .preset-select { min-width: 150px; }
  .preset-actions { margin-left: auto; }
  .preset-controls.is-inline .preset-drawer { width: min(460px, calc(100vw - 88px)); }
}
@media (prefers-reduced-motion: reduce) {
  .preset-reveal-enter-active,
  .preset-reveal-leave-active { transition: none; }
}

@media (max-width: 900px) {
  .config-body {
    flex-direction: column;
  }
}
@media (max-width: 600px) {
  .ui-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}
.field-hint {
  margin: 8px 2px 0;
  font-size: 0.75rem;
  opacity: 0.65;
}
.rhythm-description {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  color: rgba(var(--main-color-rgb), 0.65);
}
.rhythm-options {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.rhythm-note-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}
.jz-judge-grid {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 8px;
}
.rhythm-note-chip {
  justify-content: center;
  min-height: 42px;
  font-family: inherit;
}
.rhythm-note-chip:focus-visible {
  outline: 2px solid var(--main-color);
  outline-offset: 2px;
}
.rhythm-size {
  padding: 12px;
  border: 1px solid rgba(var(--main-color-rgb), 0.16);
  border-radius: 12px;
  background: rgba(var(--main-color-rgb), 0.06);
}
.rhythm-output {
  font-size: 13px;
  font-weight: 600;
  color: var(--main-color);
}
@media (max-width: 600px) {
  .rhythm-note-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .jz-judge-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>

<style scoped src="./configWorkbench.css" />
