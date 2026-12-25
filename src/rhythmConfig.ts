import type { RenderConfig } from './model';

export type RhythmColors = [string, string, string];

export function isRhythmColors(value: unknown): value is RhythmColors {
  return Array.isArray(value) && value.length === 3 && value.every((color) => typeof color === 'string' && /^#[0-9a-f]{6}$/i.test(color));
}

export function isResolutionPair(value: unknown): value is [number, number] {
  return Array.isArray(value)
    && value.length === 2
    && value.every((n) => typeof n === 'number' && Number.isInteger(n) && n >= 16 && n % 2 === 0);
}

/// Exact match with Rust `RhythmLayout::new`: `(((width + 10) / 20) * 2).max(2)`.
export function rhythmStripHeight(width: number): number {
  return Math.max(2, Math.floor((width + 10) / 20) * 2);
}

export function parseEvenResolution(text: string): [number, number] | null {
  const match = text.trim().match(/^(\d+)\s*[xX×]\s*(\d+)$/);
  if (!match) return null;
  const width = Number(match[1]);
  const height = Number(match[2]);
  if (!Number.isInteger(width) || !Number.isInteger(height) || width < 16 || height < 16 || width % 2 !== 0 || height % 2 !== 0) {
    return null;
  }
  return [width, height];
}

export function deriveChartResolutionFromTarget(targetWidth: number, targetHeight: number) {
  if (!Number.isInteger(targetWidth) || !Number.isInteger(targetHeight) || targetWidth < 16 || targetHeight < 16 || targetWidth % 2 !== 0 || targetHeight % 2 !== 0) {
    return null;
  }
  const strip = rhythmStripHeight(targetWidth);
  const height = targetHeight - strip;
  if (height < 16 || height % 2 !== 0) return null;
  return { width: targetWidth, height, strip, outputHeight: targetHeight };
}

export const RHYTHM_DEFAULTS = {
  rhythmAnalysis: false,
  rhythmAutoBpm: true,
  rhythmTap: true,
  rhythmDrag: false,
  rhythmHold: true,
  rhythmFlick: false,
  rhythmSpeed: 1.0,
  rhythmColors: null as RhythmColors | null,
  rhythmTargetResolution: null as [number, number] | null,
};

export const RHYTHM_SPEED_MIN = 0.1;
export const RHYTHM_SPEED_MAX = 10;

export function isRhythmSpeed(value: unknown): boolean {
  if (typeof value !== 'number' && (typeof value !== 'string' || value.trim() === '')) return false;
  const speed = Number(value);
  return Number.isFinite(speed) && speed >= RHYTHM_SPEED_MIN && speed <= RHYTHM_SPEED_MAX;
}

// Saved presets and local batch configurations from older versions have no
// rhythm fields. Keep their existing output and seed the same note selection
// that a newly opened render form uses.
export function withRhythmDefaults(config: RenderConfig): RenderConfig & typeof RHYTHM_DEFAULTS {
  return {
    ...config,
    rhythmAnalysis: config.rhythmAnalysis ?? RHYTHM_DEFAULTS.rhythmAnalysis,
    rhythmAutoBpm: config.rhythmAutoBpm ?? RHYTHM_DEFAULTS.rhythmAutoBpm,
    rhythmTap: config.rhythmTap ?? RHYTHM_DEFAULTS.rhythmTap,
    rhythmDrag: config.rhythmDrag ?? RHYTHM_DEFAULTS.rhythmDrag,
    rhythmHold: config.rhythmHold ?? RHYTHM_DEFAULTS.rhythmHold,
    rhythmFlick: config.rhythmFlick ?? RHYTHM_DEFAULTS.rhythmFlick,
    rhythmSpeed: config.rhythmSpeed ?? RHYTHM_DEFAULTS.rhythmSpeed,
    rhythmColors: isRhythmColors(config.rhythmColors) ? [...config.rhythmColors] as RhythmColors : null,
    rhythmTargetResolution: isResolutionPair(config.rhythmTargetResolution)
      ? [config.rhythmTargetResolution[0], config.rhythmTargetResolution[1]]
      : null,
  };
}

export function rhythmNoteNames(config: RenderConfig): string[] {
  const settings = withRhythmDefaults(config);
  return [
    settings.rhythmTap ? 'Tap' : '',
    settings.rhythmDrag ? 'Drag' : '',
    settings.rhythmHold ? 'Hold' : '',
    settings.rhythmFlick ? 'Flick' : '',
  ].filter(Boolean);
}

export function rhythmOutputResolution(config: RenderConfig): number[] {
  if (config.rhythmAnalysis && isResolutionPair(config.rhythmTargetResolution)) {
    return [config.rhythmTargetResolution[0], config.rhythmTargetResolution[1]];
  }
  const [width, height] = config.resolution;
  // Video encoders require even dimensions. Round W / 10 to the nearest even
  // height, matching the Rust renderer; the original chart canvas stays intact.
  return [width, height + (config.rhythmAnalysis ? rhythmStripHeight(width) : 0)];
}
