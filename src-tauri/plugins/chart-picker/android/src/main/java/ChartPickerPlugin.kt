package com.cnmdbook.chartpicker

import android.app.Activity
import android.app.ActivityManager
import android.app.Application
import android.app.ApplicationExitInfo
import android.Manifest
import android.content.ClipData
import android.content.Intent
import android.os.Build
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.PermissionState
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.util.concurrent.Executors

@TauriPlugin(permissions = [Permission(alias = "legacyVideoStorage", strings = [Manifest.permission.WRITE_EXTERNAL_STORAGE])])
class ChartPickerPlugin(private val activity: Activity) : Plugin(activity) {
    init {
        VideoPublisher.initialize(activity.applicationContext)
    }

    private val importer = Executors.newSingleThreadExecutor()
    private var preview: PreviewDialog? = null

    private fun shareFile(args: org.json.JSONObject): File {
        val path = args.optString("path", "")
        val file = File(path)
        val shareDir = File(activity.cacheDir, "diagnostic-share")
        val shareRoot = shareDir.canonicalFile
        val canonical = file.canonicalFile
        check(canonical.parentFile == shareRoot) { "Diagnostic logs must be in the app diagnostic-share cache" }
        check(canonical.name.matches(Regex("[A-Za-z0-9][A-Za-z0-9._-]*\\.log"))) {
            "Invalid diagnostic log name"
        }
        check(canonical.isFile) { "Diagnostic log is unavailable" }
        return canonical
    }

    @Command
    fun shareLog(invoke: Invoke) {
        val file = try { shareFile(invoke.getArgs()) } catch (error: Exception) {
            invoke.reject(error.message ?: "Invalid diagnostic log")
            return
        }
        activity.runOnUiThread {
            try {
                val uri = FileProvider.getUriForFile(
                    activity,
                    "${activity.packageName}.chartpicker.fileprovider",
                    file
                )
                val intent = Intent(Intent.ACTION_SEND)
                    .setType("text/plain")
                    .putExtra(Intent.EXTRA_STREAM, uri)
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                intent.clipData = ClipData.newRawUri("Diagnostic log", uri)
                activity.startActivity(Intent.createChooser(intent, "Share diagnostic log"))
                invoke.resolve(JSObject())
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Unable to open the system share sheet")
            }
        }
    }

    @Command
    fun previousExitReason(invoke: Invoke) {
        val args = invoke.getArgs()
        val pid = args.optInt("pid", -1)
        val startedAtMs = args.optLong("startedAtMs", -1L)
        if (pid <= 0 || startedAtMs < 0L) {
            invoke.reject("Invalid process identity")
            return
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            invoke.resolve(JSObject().put("value", org.json.JSONObject.NULL))
            return
        }
        try {
            val manager = activity.getSystemService(ActivityManager::class.java)
            // A reused PID can have multiple exits. Match this process name
            // and use the first exit after the recorded session started.
            val processName = Application.getProcessName()
            val exit = manager?.getHistoricalProcessExitReasons(activity.packageName, pid, 32)
                ?.filter { it.pid == pid && it.processName == processName && it.timestamp >= startedAtMs }
                ?.minByOrNull { it.timestamp }
            if (exit == null || exit.reason == ApplicationExitInfo.REASON_UNKNOWN) {
                invoke.resolve(JSObject().put("value", org.json.JSONObject.NULL))
                return
            }
            val cause = when (exit.reason) {
                ApplicationExitInfo.REASON_CRASH -> "Java/Kotlin crash"
                ApplicationExitInfo.REASON_CRASH_NATIVE -> "native crash"
                ApplicationExitInfo.REASON_ANR -> "ANR (application not responding)"
                ApplicationExitInfo.REASON_LOW_MEMORY -> "low memory"
                ApplicationExitInfo.REASON_SIGNALED -> "terminated by signal"
                else -> null
            }
            val interrupted = exit.reason == ApplicationExitInfo.REASON_LOW_MEMORY ||
                exit.reason == ApplicationExitInfo.REASON_SIGNALED
            val result = JSObject().put("crashed", cause != null && !interrupted)
                .put("interrupted", interrupted)
            if (cause != null) {
                result.put("cause", cause)
                result.put("reason", exit.reason)
                result.put("status", exit.status)
                result.put("timestampMs", exit.timestamp)
                result.put("description", exit.description?.take(2048))
                // ANR traces are text. Native crash traces can be binary
                // tombstones, which cannot be appended to the text report.
                if (exit.reason == ApplicationExitInfo.REASON_ANR) {
                    result.put("trace", readAnrTrace(exit))
                }
            }
            invoke.resolve(JSObject().put("value", result))
        } catch (error: Exception) {
            invoke.reject(error.message ?: "Unable to read process exit history")
        }
    }

    @android.annotation.TargetApi(Build.VERSION_CODES.R)
    private fun readAnrTrace(exit: ApplicationExitInfo): String? {
        return try {
            exit.traceInputStream?.bufferedReader(Charsets.UTF_8)?.use { reader ->
                val limit = 8 * 1024
                val text = StringBuilder()
                val buffer = CharArray(1024)
                while (text.length <= limit) {
                    val count = reader.read(buffer, 0, minOf(buffer.size, limit + 1 - text.length))
                    if (count < 0) break
                    text.append(buffer, 0, count)
                }
                if (text.length > limit) {
                    text.setLength(if (Character.isHighSurrogate(text[limit - 1])) limit - 1 else limit)
                    text.append("\n[Android ANR trace truncated]")
                }
                text.toString()
            }
        } catch (_: Exception) {
            null
        }
    }

    @Command
    fun preview(invoke: Invoke) {
        val args = invoke.getArgs()
        val session = args.getLong("session")
        val width = args.getInt("width")
        val height = args.getInt("height")
        val showFps = args.optBoolean("showFps", false)
        val colorSpace = args.optString("colorSpace", "rec709")
        activity.runOnUiThread {
            if (preview != null) { invoke.reject("A preview is already open"); return@runOnUiThread }
            try {
                val dialog = PreviewDialog(activity, session, width, height, showFps, colorSpace) {
                    preview = null
                    invoke.resolve(JSObject())
                }
                preview = dialog
                dialog.show()
            } catch (error: Exception) {
                preview = null
                invoke.reject(error.message ?: "Cannot open preview")
            }
        }
    }

    override fun onPause() { preview?.setActive(false) }
    override fun onResume() { preview?.setActive(true) }
    override fun onDestroy() { preview?.dismiss(); preview = null }


    @Command
    fun prepareAssets(invoke: Invoke) {
        if (invoke.getArgs().optBoolean("saveVideo", false) && Build.VERSION.SDK_INT <= Build.VERSION_CODES.P &&
            getPermissionState("legacyVideoStorage") != PermissionState.GRANTED) {
            requestPermissionForAlias("legacyVideoStorage", invoke, "videoStoragePermission")
            return
        }
        copyAssets(invoke)
    }

    @PermissionCallback
    fun videoStoragePermission(invoke: Invoke) {
        if (getPermissionState("legacyVideoStorage") == PermissionState.GRANTED) {
            copyAssets(invoke)
        } else {
            invoke.reject("Storage permission is required to save rendered videos on Android 9 and earlier.")
        }
    }

    private fun copyAssets(invoke: Invoke) {
        importer.execute {
            try {
                val version = activity.packageManager.getPackageInfo(activity.packageName, 0).lastUpdateTime
                val dir = File(activity.filesDir, "render-assets-$version")
                val ready = File(dir, ".ready")
                if (!ready.exists()) {
                    fun copy(source: String, target: File) {
                        val entries = activity.assets.list(source) ?: emptyArray()
                        if (entries.isNotEmpty()) {
                            check(target.isDirectory || target.mkdirs())
                            entries.forEach { copy("$source/$it", File(target, it)) }
                        } else {
                            activity.assets.open(source).use { input ->
                                target.outputStream().use { output -> input.copyTo(output) }
                            }
                        }
                    }
                    copy("assets", dir)
                    check(File(dir, "font.ttf").isFile && File(dir, "ending.mp3").isFile)
                    ready.writeText("ready")
                }
                invoke.resolve(JSObject().put("path", dir.absolutePath))
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Failed to prepare renderer assets")
            }
        }
    }

    @Command
    fun pick(invoke: Invoke) {
        // GET_CONTENT can be intercepted by the Android photo picker. Charts
        // are documents, including archives whose extensions have no MIME type.
        pickDocument(invoke, "*/*")
    }

    @Command
    fun pickVideo(invoke: Invoke) {
        pickDocument(invoke, "video/*")
    }

    private fun pickDocument(invoke: Invoke, mimeType: String) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(mimeType)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivityForResult(invoke, intent, "picked")
    }

    @Command
    fun pickFolder(invoke: Invoke) {
        // A document tree has no filesystem path. Import its contents while
        // the result grant is valid, preserving the chart's relative paths.
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivityForResult(invoke, intent, "folderPicked")
    }

    @ActivityCallback
    fun folderPicked(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode == Activity.RESULT_CANCELED) {
            invoke.resolve(JSObject().put("path", org.json.JSONObject.NULL))
            return
        }
        val tree = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || tree == null) {
            invoke.reject("Failed to select a chart folder")
            return
        }
        importer.execute {
            var importDir: File? = null
            try {
                val resolver = activity.contentResolver
                val rootId = DocumentsContract.getTreeDocumentId(tree)
                val rootUri = DocumentsContract.buildDocumentUriUsingTree(tree, rootId)
                val rootName = resolver.query(
                    rootUri, arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME), null, null, null
                )?.use {
                    if (it.moveToFirst()) it.getString(0) else null
                } ?: "chart"
                fun checkedName(name: String?): String {
                    check(!name.isNullOrBlank() && name != "." && name != ".." &&
                        name.none { it == '/' || it == '\\' || it == '\u0000' }) {
                        "The selected folder contains an invalid file name"
                    }
                    return name!!
                }
                val dir = File(activity.cacheDir, "charts/${java.util.UUID.randomUUID()}")
                importDir = dir
                check(dir.mkdirs()) { "Cannot create the chart import directory" }
                val target = File(dir, checkedName(rootName))
                val ancestors = mutableSetOf<String>()
                fun copyFolder(documentId: String, destination: File) {
                    check(ancestors.add(documentId)) { "The selected folder contains a directory cycle" }
                    try {
                        check(destination.mkdir()) { "Cannot create a chart folder" }
                        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, documentId)
                        resolver.query(children, arrayOf(
                            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                            DocumentsContract.Document.COLUMN_MIME_TYPE
                        ), null, null, null)?.use { cursor ->
                            while (cursor.moveToNext()) {
                                val childId = cursor.getString(0)
                                val file = File(destination, checkedName(cursor.getString(1)))
                                check(!file.exists()) { "The selected folder contains duplicate file names" }
                                if (cursor.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR) {
                                    copyFolder(childId, file)
                                } else {
                                    val childUri = DocumentsContract.buildDocumentUriUsingTree(tree, childId)
                                    resolver.openInputStream(childUri)?.use { input ->
                                        file.outputStream().use { output -> input.copyTo(output) }
                                    } ?: error("A file in the selected folder cannot be read")
                                }
                            }
                        } ?: error("The selected folder cannot be read")
                    } finally {
                        ancestors.remove(documentId)
                    }
                }
                copyFolder(rootId, target)
                invoke.resolve(JSObject().put("path", target.absolutePath))
            } catch (error: Exception) {
                importDir?.deleteRecursively()
                invoke.reject(error.message ?: "Failed to import the chart folder")
            }
        }
    }

    @ActivityCallback
    fun picked(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode == Activity.RESULT_CANCELED || uri == null) {
            invoke.resolve(JSObject().put("path", org.json.JSONObject.NULL))
            return
        }
        if (result.resultCode != Activity.RESULT_OK) {
            invoke.reject("Failed to select a chart")
            return
        }
        // Copy while the activity result's read grant is valid, off the UI
        // thread. Each import gets a new directory; reselecting an edited file
        // cannot overwrite a chart a queued render is still reading.
        importer.execute {
            var target: File? = null
            try {
                val resolver = activity.contentResolver
                val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                    if (it.moveToFirst()) it.getString(0) else null
                } ?: "chart.pez"
                val dir = File(activity.cacheDir, "charts/${java.util.UUID.randomUUID()}")
                check(dir.mkdirs()) { "Cannot create the chart import directory" }
                val safeName = name.replace(Regex("[\\\\/:\\x00]"), "_").ifBlank { "chart.pez" }
                val file = File(dir, safeName)
                target = file
                resolver.openInputStream(uri)?.use { input ->
                    file.outputStream().use { output -> input.copyTo(output) }
                } ?: error("The selected document cannot be read")
                invoke.resolve(JSObject().put("path", file.absolutePath))
            } catch (error: Exception) {
                target?.parentFile?.deleteRecursively()
                invoke.reject(error.message ?: "Failed to import the chart")
            }
        }
    }
}
