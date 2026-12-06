<i18n>
en:
  title: "The app crashed"
  description: "Phi-TKC crashed in the previous session. You can export its diagnostic log before you continue."
  confirm: "Confirm"
  export: "Export Log"
  confirmFailed: "Could not acknowledge the crash: {error}"
  exportFailed: "Could not export the log: {error}"
zh-CN:
  title: "崩溃啦"
  description: "Phi-TKC 上次运行时发生了崩溃。你可以先导出该次运行的诊断日志。"
  confirm: "确定"
  export: "导出日志"
  confirmFailed: "无法确认崩溃通知：{error}"
  exportFailed: "无法导出日志：{error}"
</i18n>

<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { acknowledgeMobileCrash, exportMobileLog, mobileLoggingStatus } from '../logging';

const { t } = useI18n();
const action = ref<'confirm' | 'export' | null>(null);
const crashError = ref('');

async function handleCrash(choice: NonNullable<typeof action.value>) {
  if (action.value || !mobileLoggingStatus.value?.previousCrash) return;
  action.value = choice;
  crashError.value = '';
  try {
    if (choice === 'confirm') {
      await acknowledgeMobileCrash();
    } else {
      // Opening or cancelling the system share sheet does not acknowledge the crash.
      await exportMobileLog(true);
    }
  } catch (error) {
    crashError.value = t(choice === 'confirm' ? 'confirmFailed' : 'exportFailed', { error: String(error) });
  } finally {
    action.value = null;
  }
}
</script>

<template>
  <v-dialog
    :model-value="mobileLoggingStatus?.previousCrash === true"
    role="alertdialog"
    aria-labelledby="mobile-crash-title"
    aria-describedby="mobile-crash-description"
    max-width="420"
    persistent
    no-click-animation>
    <v-card>
      <v-card-title id="mobile-crash-title" tag="h2">{{ t('title') }}</v-card-title>
      <v-card-text>
        <p id="mobile-crash-description">{{ t('description') }}</p>
        <p v-if="crashError" class="crash-error" role="alert">{{ crashError }}</p>
      </v-card-text>
      <v-card-actions class="crash-actions">
        <v-btn :aria-disabled="action !== null" @click="handleCrash('confirm')">
          {{ t('confirm') }}
        </v-btn>
        <v-btn color="primary" :aria-disabled="action !== null" @click="handleCrash('export')">
          {{ t('export') }}
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.crash-error {
  margin-top: 12px;
  overflow-wrap: anywhere;
  color: rgb(var(--v-theme-error));
}
.crash-actions {
  justify-content: flex-end;
  flex-wrap: wrap;
}
.crash-actions [aria-disabled='true'] {
  opacity: 0.6;
}
</style>
