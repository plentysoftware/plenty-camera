package org.plentysoftware.camera

import android.content.Context
import android.net.Uri
import java.io.File

/**
 * The camera over the lock screen only ever shows what was taken in that one visit. The list of those pictures is a small
 * private file; it's cleared the next time Camera opens with the phone unlocked, and it never holds more than the web
 * addresses of the pictures (the pictures themselves are in the normal photo folder like any other).
 */
object SecureSession {
    private fun file(c: Context) = File(c.noBackupFilesDir, "session.txt")

    @Synchronized fun add(c: Context, uri: Uri) {
        try { file(c).appendText(uri.toString() + "\n") } catch (_: Exception) {}
    }

    @Synchronized fun all(c: Context): List<Uri> = try {
        file(c).takeIf { it.exists() }?.readLines()?.filter { it.isNotBlank() }?.map { Uri.parse(it) } ?: emptyList()
    } catch (_: Exception) { emptyList() }

    fun last(c: Context): Uri? = all(c).lastOrNull()

    @Synchronized fun remove(c: Context, uri: Uri) {
        try { file(c).writeText(all(c).filter { it != uri }.joinToString("") { it.toString() + "\n" }) } catch (_: Exception) {}
    }

    @Synchronized fun clear(c: Context) {
        try { file(c).delete() } catch (_: Exception) {}
    }
}
