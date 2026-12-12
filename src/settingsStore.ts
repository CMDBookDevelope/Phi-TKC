import { invoke, isTauri } from '@tauri-apps/api/core';
import type { RenderConfig } from './model';
import { isMobile } from './platform';

interface Settings {
  locale: string;
  outputPath: string;
  mainColor: string;
  bgColor: string;
  subColor: string;
  customBackground: string;
  autoColorOnRefresh: boolean;
  serverHost: string;
  serverPort: number;
  remoteRenderer: string;
  remoteConnected: boolean;
  glassBlur: number;
  glassTint: number;
  defaultRenderConfig: RenderConfig;
}

type Key = keyof Settings;
type Changes = { [K in Key]?: Settings[K] | null };
const keys: Key[] = [
  'locale', 'outputPath', 'mainColor', 'bgColor', 'subColor', 'customBackground',
  'autoColorOnRefresh', 'serverHost', 'serverPort', 'remoteRenderer', 'remoteConnected',
  'glassBlur', 'glassTint', 'defaultRenderConfig',
];

let desktop = false;
let values: Partial<Settings> = {};
let loadError: unknown;
let pendingWrite = Promise.resolve();

function legacyValue(key: Key): Settings[Key] | null {
  let value: string | null;
  try { value = localStorage.getItem(key); } catch { return null; }
  if (value === null) return null;
  switch (key) {
    case 'remoteConnected': return value === '1';
    case 'autoColorOnRefresh': return value !== 'false';
    case 'serverPort': {
      const port = Number(value);
      return Number.isInteger(port) && port >= 0 && port <= 65535 ? port : null;
    }
    case 'glassBlur':
    case 'glassTint': {
      const strength = Number(value);
      return Number.isFinite(strength) && strength >= 0 && strength <= 3 ? strength : null;
    }
    case 'defaultRenderConfig':
      try { return objectConfig(JSON.parse(value)); } catch { return null; }
    default: return value;
  }
}

function objectConfig(value: unknown): RenderConfig | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value) ? value as RenderConfig : null;
}

/** Called before importing Vue views, so initial refs use the disk settings. */
export async function initializeSettings() {
  desktop = isTauri() && !isMobile();
  if (!desktop) return null;
  const legacy = Object.fromEntries(keys.map((key) => [key, legacyValue(key)]).filter(([, v]) => v !== null));
  try {
    values = await invoke<Partial<Settings>>('desktop_load_settings', { legacy });
    return null;
  } catch (error) {
    // A corrupt/unwritable YAML file must not prevent starting the UI. Keep the
    // old preferences available for this launch, but do not silently save to them.
    loadError = error ?? new Error('Failed to load desktop settings');
    values = legacy as Partial<Settings>;
    return loadError;
  }
}

export function getSetting<K extends Key>(key: K): Settings[K] | null {
  if (!desktop) return legacyValue(key) as Settings[K] | null;
  const v = values[key];
  switch (key) {
    case 'remoteConnected':
    case 'autoColorOnRefresh': return typeof v === 'boolean' ? v : null;
    case 'serverPort': return typeof v === 'number' && Number.isInteger(v) && v >= 0 && v <= 65535 ? v : null;
    case 'glassBlur':
    case 'glassTint': return typeof v === 'number' && Number.isFinite(v) && v >= 0 && v <= 3 ? v : null;
    case 'defaultRenderConfig': return objectConfig(v) as Settings[K] | null;
    default: return typeof v === 'string' ? v : null;
  }
}

export function saveSettings(changes: Changes): Promise<void> {
  if (!desktop) {
    return Promise.resolve().then(() => {
      for (const [key, value] of Object.entries(changes)) {
        if (value == null || (key === 'remoteConnected' && !value)) localStorage.removeItem(key);
        else if (key === 'remoteConnected') localStorage.setItem(key, '1');
        else localStorage.setItem(key, typeof value === 'object' ? JSON.stringify(value) : String(value));
      }
    });
  }
  if (loadError) return Promise.reject(loadError);
  // Retain invocation order even when a caller doesn't wait for the next change.
  const write = pendingWrite.then(async () => {
    await invoke('desktop_write_settings', { changes });
    for (const key of keys) {
      if (changes[key] === null) delete values[key];
    }
    Object.assign(values, Object.fromEntries(Object.entries(changes).filter(([, value]) => value != null)));
  });
  pendingWrite = write.catch(() => {});
  return write;
}
