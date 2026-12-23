// Reads and writes the media index mark of the last complete library look in a plain preference file, so the worker
// can compare it before opening the encrypted peak cache or reading any library row.

// What:     `package dev.monochromatic.musicplayer` places this store beside the worker, the analysis service and the
//           launch walk that record complete looks.
// Why:      all three write the same preference file the worker reads first.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` supplies the private preference file.
// Why:      the look lives under the app's private storage and survives process restarts.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.core.content.edit` is the block form of a preference change.
// Why:      writing the three keys together commits one complete look.
//
// In TS you'd write (pseudocode):
// ```ts
// import { edit } from "androidx/core/content";
// ```
import androidx.core.content.edit

// What:     `import dev.monochromatic.musicplayer.core.MediaStoreMark` is the pair of values read from MediaStore.
// Why:      recording a complete look stores the mark that was captured when that look started.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `import dev.monochromatic.musicplayer.core.SweepLook` is the stored folder and mark value.
// Why:      the store converts only between that value and the preference keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLook } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.SweepLook

/** Private preference file holding the last complete look. */
private const val SWEEP_LOOK_PREFS: String = "sweep_look"

/** Preference key of the granted folder tree URI text. */
private const val KEY_FOLDER: String = "folder"

/** Preference key of the media index version text. */
private const val KEY_VERSION: String = "version"

/** Preference key of the media index generation number. */
private const val KEY_GENERATION: String = "generation"

/**
 * Reads the last complete look, or null when none was recorded or the stored values are incomplete.
 *
 * @param context any context of this app
 */
internal fun readSweepLook(context: Context): SweepLook? {
    /** Preference file holding the last complete look. */
    val preferences = context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE)
    /** Folder key stored with the look, or null when no complete look was recorded. */
    val folder: String = preferences.getString(KEY_FOLDER, null) ?: return null
    /** Version text stored with the look, or null when the record is incomplete. */
    val version: String = preferences.getString(KEY_VERSION, null) ?: return null
    if (!preferences.contains(KEY_GENERATION)) {
        return null
    }
    /** Generation number stored with the look. */
    val generation: Long = preferences.getLong(KEY_GENERATION, 0L)
    return SweepLook(folderKey = folder, version = version, generation = generation)
}

/**
 * Records one complete look of [folderKey] at [mark], replacing the earlier record.
 *
 * A listing without tracks is no look: a folder scan that failed answers with an empty list too, and recorded as
 * complete it would keep the background check from ever looking there again.
 *
 * @param context any context of this app
 * @param folderKey text of the granted folder tree URI
 * @param mark media index version and generation the complete look started with
 * @param trackCount number of tracks the look listed
 * @param complete whether the walk listed every folder; an incomplete walk is no complete look
 */
internal fun writeSweepLook(
    context: Context,
    folderKey: String,
    mark: MediaStoreMark,
    trackCount: Int,
    complete: Boolean = true,
) {
    if (!complete) {
        return
    }
    if (trackCount == 0) {
        return
    }
    context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE).edit {
        putString(KEY_FOLDER, folderKey)
        putString(KEY_VERSION, mark.version)
        putLong(KEY_GENERATION, mark.generation)
    }
}
