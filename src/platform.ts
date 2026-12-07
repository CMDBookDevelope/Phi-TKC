// Runtime platform detection.
//
// `isMobile()` means the Tauri mobile targets (iOS/iPadOS, Android). On those the
// desktop render pipeline cannot run at all — it spawns a copy of the app binary
// and an external FFmpeg executable, which iOS forbids — so the UI hides those
// features behind an explanation instead of letting them fail at runtime.
// Mobile rendering uses the native platform pipelines.
import { platform } from '@tauri-apps/plugin-os';

let cached: string | null = null;

function currentPlatform(): string {
  if (cached !== null) return cached;
  try {
    cached = platform();
    return cached;
  } catch {
    // Not running inside Tauri (e.g. plain `vite dev` in a browser) or the OS plugin
    // is not ready yet. Don't cache the fallback, so a later call can retry instead of
    // permanently classifying a phone as a desktop.
    return 'unknown';
  }
}

/**
 * Android renders in-process with the NDK MediaCodec pipeline (`android_render`),
 * so — unlike iOS — the desktop render routes are usable there.
 */
export function isAndroid(): boolean {
  if (currentPlatform() === 'android') return true;
  return currentPlatform() === 'unknown' && /android/i.test(navigator.userAgent);
}

export function isApple(): boolean {
  const p = currentPlatform();
  if (p !== 'unknown') return p === 'macos' || p === 'ios';
  return /macintosh|mac os x|iphone|ipad|ipod/i.test(navigator.userAgent) && !/android/i.test(navigator.userAgent);
}

export function isIpad(): boolean {
  const p = currentPlatform();
  if (p !== 'ios' && p !== 'unknown') return false;

  // iPadOS can identify as a Mac in desktop browsing mode. Touch alone is
  // insufficient, since iPhones and Android tablets also report touch points.
  const { platform: device, userAgent, maxTouchPoints } = navigator;
  if (/android/i.test(`${device} ${userAgent}`)) return false;
  if (/ipad/i.test(`${device} ${userAgent}`)) return true;
  if (/iphone|ipod/i.test(`${device} ${userAgent}`)) return false;
  return maxTouchPoints > 1 && (/^Mac/i.test(device) || /Macintosh/i.test(userAgent));
}

export function isMobile(): boolean {
  const p = currentPlatform();
  if (p === 'ios' || p === 'android') return true;
  // Last-resort fallback when the OS plugin is unavailable; iPadOS may report a
  // desktop UA, in which case the plugin path above is what makes it work.
  if (p === 'unknown') return /android|iphone|ipad|ipod/i.test(navigator.userAgent);
  return false;
}
