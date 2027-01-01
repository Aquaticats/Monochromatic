// Whether a volume that was just mounted can be read through the providers yet.

package dev.monochromatic.musicplayer

import android.content.Context
// What:     brings in Android's address type.
// Why:      the provider takes a parsed address, not a string.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: URL
// ```
import android.net.Uri
// What:     brings in the table of Android versions.
// Why:      volumes have names of their own in the media library only from Android 10 on.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: process.versions
// ```
import android.os.Build
// What:     brings in the wrapper of a file another app opened for this one.
// Why:      an open that answers too late still has to be closed.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FileHandle } from "node:fs/promises";
// ```
import android.os.ParcelFileDescriptor
// What:     brings in Android's media library, the database of the audio files on the phone.
// Why:      with no chosen folder the app's tracks come from it, so it is what has to answer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: nothing like it
// ```
import android.provider.MediaStore
import android.util.Log
// What:     brings in the four answers to whether a folder is there.
// Why:      only the answer that it is there counts as an answer of the volume.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderAnswer } from "./core/FolderAnswer";
// ```
import dev.monochromatic.musicplayer.core.FolderAnswer

/** Log tag of the question. */
private const val ANSWERS_TAG: String = "LeavingVolume"

/**
 * Says whether the volume at [folder] answers: the waiting [track] opens, or, with none waiting, what the app reads its
 * library from does. That is the provider of the chosen folder, else the media library: listing the mount folder says
 * nothing about either. Blocks no longer than [LimitedProviderCalls] waits, and runs off the main thread.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function volumeAnswers(app: App, folder: string, track: string | null): boolean
 * ```
 */
internal fun volumeAnswers(context: Context, folder: String, track: String?): Boolean {
    // What:     `return try { ... } catch ...` is one expression in Kotlin; its value is the branch that ran.
    // Why:      a provider that throws or is silent has not answered, and the caller asks again later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return track === null ? libraryAnswers(app, folder) : opens(app, track); } catch { return false; }
    // ```
    return try {
        if (track == null) libraryAnswers(context, folder) else opens(context, track)
    } catch (expectedFailure: Exception) {
        Log.i(ANSWERS_TAG, "the volume does not answer yet", expectedFailure)
        false
    }
}

/** Whether the waiting [track] opens. */
private fun opens(context: Context, track: String): Boolean {
    // What:     `LimitedProviderCalls.call` runs the braces on another thread and gives up after a limit; `discard`
    //           is told an answer that came too late. `?.` acts only when there is a value.
    // Why:      a provider that hangs must not keep the return of the volume waiting for ever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await withTimeout(open(track), (late) => late?.close());
    // ```
    /** The open file, the same call a load makes, or null. */
    val opened: ParcelFileDescriptor? = LimitedProviderCalls.call(
        uri = track,
        discard = { late: ParcelFileDescriptor? -> late?.close() },
    ) { context.contentResolver.openFileDescriptor(Uri.parse(track), "r") }
    // `use` closes the file again at the end of the block; `?:` answers false for no file.
    return opened?.use { true } ?: false
}

/** Whether the library's source answers: the chosen folder's provider, else the media library for this volume. */
private fun libraryAnswers(context: Context, folder: String): Boolean {
    /** The chosen folder, or null when the library is the media library. */
    val tree: Uri? = LibraryRoot.rememberedRoot(context)
    if (tree != null) {
        // The probe has the limit inside. A second one around it, under the same address, would forget the call that
        // still hangs, and every later question would leave one more thread in the provider.
        return probeFolder(context, tree).answer == FolderAnswer.THERE
    }
    /** The media library's name for this volume: the last part of the mount folder, in small letters. */
    val volume: String = folder.substringAfterLast('/').lowercase()
    /** Whether this Android names volumes in the media library (`Q` is Android 10). */
    val named: Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q
    if (named && volume !in MediaStore.getExternalVolumeNames(context)) {
        return false
    }
    /** The table of that volume's audio files; before Android 10 one table holds every volume. */
    val tracks: Uri = if (named) {
        MediaStore.Audio.Media.getContentUri(volume)
    } else {
        MediaStore.Audio.Media.EXTERNAL_CONTENT_URI
    }
    return LimitedProviderCalls.call(tracks.toString()) {
        // A query that returns a result set is the answer; its rows are not read.
        context.contentResolver.query(tracks, arrayOf(MediaStore.Audio.Media._ID), null, null, null)
            ?.use { true } ?: false
    }
}
