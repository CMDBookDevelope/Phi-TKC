package com.cnmdbook.chartpicker

import androidx.core.content.FileProvider

/** Keeps the diagnostic share provider distinct from the one in Tauri's app manifest. */
class DiagnosticShareProvider : FileProvider()
