import type { RenderConfig } from './model';

export const JUDGMENT_ZONE_OPACITY_MIN = 0;
export const JUDGMENT_ZONE_OPACITY_MAX = 100;
export const JUDGMENT_ZONE_OPACITY_GAP = 10;

export type JudgmentZoneJudgeKey =
  | 'earlyBad'
  | 'earlyGood'
  | 'perfect'
  | 'lateGood'
  | 'lateBad';

export type JudgmentZoneNoteKey = 'tap' | 'hold' | 'drag' | 'flick';

export const JUDGMENT_ZONE_JUDGE_OPTIONS: readonly { key: JudgmentZoneJudgeKey; label: string }[] = [
  { key: 'earlyBad', label: 'Early-Bad' },
  { key: 'earlyGood', label: 'Early-Good' },
  { key: 'perfect', label: 'Perfect' },
  { key: 'lateGood', label: 'Late-Good' },
  { key: 'lateBad', label: 'Late-Bad' },
];

export const JUDGMENT_ZONE_NOTE_OPTIONS: readonly { key: JudgmentZoneNoteKey; label: string }[] = [
  { key: 'tap', label: 'Tap' },
  { key: 'hold', label: 'Hold' },
  { key: 'drag', label: 'Drag' },
  { key: 'flick', label: 'Flick' },
];

export const JUDGMENT_ZONE_DEFAULTS = {
  judgmentZoneDisplay: false,
  judgmentZoneSweepUnion: true,
  challengeJudge: false,
  judgmentZoneOpacityMin: JUDGMENT_ZONE_OPACITY_MIN,
  judgmentZoneOpacityMax: JUDGMENT_ZONE_OPACITY_MAX,
  judgmentZoneEarlyBad: true,
  judgmentZoneEarlyGood: true,
  judgmentZonePerfect: true,
  judgmentZoneLateGood: true,
  judgmentZoneLateBad: true,
  judgmentZoneTap: true,
  judgmentZoneHold: true,
  judgmentZoneDrag: true,
  judgmentZoneFlick: true,
};

function clampInt(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, Math.round(value)));
}

/**
 * Normalize an arbitrary `[min, max]` opacity pair into `[0, 100]` while enforcing
 * `max - min >= 10`.
 */
export function normalizeJudgmentZoneOpacity(min: unknown, max: unknown): [number, number] {
  const rawMin = typeof min === 'number' && Number.isFinite(min) ? min : JUDGMENT_ZONE_OPACITY_MIN;
  const rawMax = typeof max === 'number' && Number.isFinite(max) ? max : JUDGMENT_ZONE_OPACITY_MAX;
  let lo = clampInt(rawMin, JUDGMENT_ZONE_OPACITY_MIN, JUDGMENT_ZONE_OPACITY_MAX);
  let hi = clampInt(rawMax, JUDGMENT_ZONE_OPACITY_MIN, JUDGMENT_ZONE_OPACITY_MAX);
  if (lo > hi) [lo, hi] = [hi, lo];
  if (hi - lo < JUDGMENT_ZONE_OPACITY_GAP) {
    hi = Math.min(JUDGMENT_ZONE_OPACITY_MAX, lo + JUDGMENT_ZONE_OPACITY_GAP);
    lo = Math.max(JUDGMENT_ZONE_OPACITY_MIN, hi - JUDGMENT_ZONE_OPACITY_GAP);
  }
  return [lo, hi];
}

/**
 * Resolve a dual-thumb range update with linked push semantics and minimum gap 10:
 * - Dragging `max` left within 10 of `min` pushes `min` left down to `[0, 10]`.
 * - Dragging `min` right within 10 of `max` pushes `max` right up to `[90, 100]`.
 */
export function resolveJudgmentZoneOpacityRange(
  prev: readonly [number, number],
  targetValue: number,
  activeThumb: 'min' | 'max',
): [number, number] {
  const [prevMin, prevMax] = normalizeJudgmentZoneOpacity(prev[0], prev[1]);
  const safeTarget = Number.isFinite(targetValue) ? targetValue : activeThumb === 'min' ? prevMin : prevMax;
  if (activeThumb === 'min') {
    const nextMin = clampInt(safeTarget, JUDGMENT_ZONE_OPACITY_MIN, JUDGMENT_ZONE_OPACITY_MAX - JUDGMENT_ZONE_OPACITY_GAP);
    const nextMax = Math.max(prevMax, nextMin + JUDGMENT_ZONE_OPACITY_GAP);
    return [nextMin, nextMax];
  }
  const nextMax = clampInt(safeTarget, JUDGMENT_ZONE_OPACITY_MIN + JUDGMENT_ZONE_OPACITY_GAP, JUDGMENT_ZONE_OPACITY_MAX);
  const nextMin = Math.min(prevMin, nextMax - JUDGMENT_ZONE_OPACITY_GAP);
  return [nextMin, nextMax];
}

export function withJudgmentZoneDefaults(config: RenderConfig): RenderConfig & typeof JUDGMENT_ZONE_DEFAULTS {
  const [opacityMin, opacityMax] = normalizeJudgmentZoneOpacity(
    config.judgmentZoneOpacityMin,
    config.judgmentZoneOpacityMax,
  );
  return {
    ...config,
    judgmentZoneDisplay: config.judgmentZoneDisplay ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneDisplay,
    judgmentZoneSweepUnion: config.judgmentZoneSweepUnion ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneSweepUnion,
    challengeJudge: config.challengeJudge ?? JUDGMENT_ZONE_DEFAULTS.challengeJudge,
    judgmentZoneOpacityMin: opacityMin,
    judgmentZoneOpacityMax: opacityMax,
    judgmentZoneEarlyBad: config.judgmentZoneEarlyBad ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneEarlyBad,
    judgmentZoneEarlyGood: config.judgmentZoneEarlyGood ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneEarlyGood,
    judgmentZonePerfect: config.judgmentZonePerfect ?? JUDGMENT_ZONE_DEFAULTS.judgmentZonePerfect,
    judgmentZoneLateGood: config.judgmentZoneLateGood ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneLateGood,
    judgmentZoneLateBad: config.judgmentZoneLateBad ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneLateBad,
    judgmentZoneTap: config.judgmentZoneTap ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneTap,
    judgmentZoneHold: config.judgmentZoneHold ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneHold,
    judgmentZoneDrag: config.judgmentZoneDrag ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneDrag,
    judgmentZoneFlick: config.judgmentZoneFlick ?? JUDGMENT_ZONE_DEFAULTS.judgmentZoneFlick,
  };
}
