import { invoke } from '@tauri-apps/api/core';
import { readonly, shallowRef } from 'vue';

export const DEFAULT_LOG_LIMIT_KB = 2048;
export const MIN_LOG_LIMIT_KB = 64;
export const MAX_LOG_LIMIT_KB = 8192;

export type LoggingStatus = {
  enabled: boolean;
  maxKb: number;
  path?: string;
  startupError?: string | null;
};
type MobileLoggingStatus = LoggingStatus & { previousCrash: boolean };

const mobileStatus = shallowRef<MobileLoggingStatus>();
export const mobileLoggingStatus = readonly(mobileStatus);
let loadingMobileStatus: Promise<MobileLoggingStatus> | undefined;

// The app shell and Settings share the initial request. Route changes must not
// fetch a new crash alert or resurrect a crash that was already acknowledged.
export function loadMobileLoggingStatus(): Promise<MobileLoggingStatus> {
  if (mobileStatus.value) return Promise.resolve(mobileStatus.value);
  loadingMobileStatus ??= invoke<MobileLoggingStatus>('mobile_logging_status')
    .then((status) => (mobileStatus.value = status))
    .finally(() => { loadingMobileStatus = undefined; });
  return loadingMobileStatus;
}

export async function setMobileLogging(enabled: boolean): Promise<void> {
  const status = await invoke<MobileLoggingStatus>('mobile_set_logging', { enabled });
  // If acknowledgement completed while this request was pending, don't let
  // the older response reopen the crash alert.
  mobileStatus.value = { ...status, previousCrash: mobileStatus.value?.previousCrash ?? status.previousCrash };
}

export async function setLogLimit(maxKb: number): Promise<number> {
  const actualKb = await invoke<number>('set_log_limit', { maxKb });
  if (mobileStatus.value) mobileStatus.value = { ...mobileStatus.value, maxKb: actualKb };
  return actualKb;
}

export function exportMobileLog(previous: boolean): Promise<void> {
  return invoke('mobile_export_log', { previous });
}

export async function acknowledgeMobileCrash(): Promise<void> {
  await invoke('mobile_acknowledge_crash');
  if (mobileStatus.value) mobileStatus.value = { ...mobileStatus.value, previousCrash: false };
}
