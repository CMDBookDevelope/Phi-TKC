import { invoke, isTauri } from '@tauri-apps/api/core';
import { isMobile } from './platform';
import { initializeSettings } from './settingsStore';

const native = isTauri();
const reportCommand = native ? (isMobile() ? 'mobile_report_ui_error' : 'desktop_report_ui_error') : null;
let fatalReported = false;

function reportError(error: unknown, fatal = false) {
  let detail = String(error);
  if (error instanceof Error && error.stack) {
    // WebKit stacks need not include the message, unlike Chromium stacks.
    detail = error.stack.startsWith(detail) ? error.stack : `${detail}\n${error.stack}`;
  }
  if (fatal) {
    if (fatalReported) return;
    fatalReported = true;
    // The application and its component library may not have loaded at all.
    const status = document.createElement('pre');
    status.textContent = `Phi-TKC failed to start / 无法启动\n\n${detail.slice(0, 2000)}`;
    status.style.cssText = 'color:white;white-space:pre-wrap;margin:24px;font:16px system-ui';
    document.querySelector('#app')?.replaceChildren(status);
  }
  if (reportCommand) {
    void invoke(reportCommand, { detail: detail.slice(0, 8000), fatal })
      .catch((failure) => console.error('Could not report the UI error', failure));
  }
}

if (reportCommand) {
  window.addEventListener('error', (event) => reportError(event.error ?? event.message));
  window.addEventListener('unhandledrejection', (event) => reportError(event.reason));
}

async function start() {
  const settingsError = await initializeSettings();
  const { mount } = await import('./bootstrap');
  await mount(reportError, settingsError);
}

void start().catch((error) => {
  console.error(error);
  reportError(error, true);
});
