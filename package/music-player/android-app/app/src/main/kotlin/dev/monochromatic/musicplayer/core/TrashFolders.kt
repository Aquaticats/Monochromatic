// File summary: which folders are a drive's trash, and which file names Android's own trash writes.
// Nothing matched here is a track.
//
// What:     A deleted file is not gone at once: every system first moves it into a trash, which travels with the
//           drive. This file knows those names. The folder walk (`SafTreeSource`), the media index of a chosen
//           folder (`FolderIndexSource`), the device library (`MediaStoreSource`) and `isAudioFile` all ask here.
// Why:      A memory card or USB drive opened whole holds its trash, and a deleted song must not come back into the
//           list. A drive travels between systems, so the folders of all of them are skipped. The names are the
//           desktop app's (`desktop-app/src/trash_folders.rs`).
//
// The folder names, with what names them:
//
// - `.Trash` and `.Trash-<user number>`: the freedesktop.org trash specification, "Trash directories"
//   (https://specifications.freedesktop.org/trash/latest/).
// - `$RECYCLE.BIN`: Windows, as Microsoft's Azure File Sync documentation names it among the folders of a volume
//   (https://learn.microsoft.com/en-us/azure/storage/file-sync/file-sync-planning). Microsoft also spells it
//   `$Recycle.bin`
//   (https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/recycle-bin-corrupted), so this
//   one name is compared without regard to case.
// - `.Trashes`: macOS. No Apple document naming it was found; the source is GitHub's list of files macOS makes
//   (https://github.com/github/gitignore/blob/2dd7806f98e9d52e8568c52afe126c0721f38dcf/Global/macOS.gitignore).
//
// The folder names count at any depth below the opened folder: the opened folder may hold several drives or a copy
// of a whole drive, and only names these systems reserve are matched. Names above the opened folder never count: a
// folder opened on purpose inside a trash lists its songs.
//
// Android's own trash has no folder. It renames the file, where it lies, to `.trashed-<expiry time>-<name>`
// (MediaProvider's `FileUtils.PATTERN_EXPIRES_FILE`, which ignores case:
// https://android.googlesource.com/platform/packages/providers/MediaProvider/+/refs/heads/main/src/com/android/providers/media/util/FileUtils.java).
// Both listings can meet such a file:
//
// - The media index marks it `IS_TRASHED`, and a query leaves trashed rows out by default
//   (https://developer.android.com/reference/android/provider/MediaStore#QUERY_ARG_MATCH_TRASHED).
// - The folder walk is answered by the storage provider, whose child query hides no dot file
//   (`FileSystemProvider.queryChildDocuments`,
//   https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/com/android/internal/content/FileSystemProvider.java)
//   and which holds all-files access
//   https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/packages/ExternalStorageProvider/AndroidManifest.xml
//   On Android 17 it answers such a file under its old name, and only the document's id keeps the real one
//   (`content query` on an emulator, 2026-12-24), so the walk asks `realFileName`.

// What:     `package dev.monochromatic.musicplayer.core` names the namespace these functions live in.
// Why:      It puts them beside the other file-name rules, `isAudioFile` among them.
//
// In TS you'd write (pseudocode):
// ```ts
// // The file path is the module; there is no package line.
// ```
package dev.monochromatic.musicplayer.core

/**
 * What: `private const val` is a file-private constant fixed while compiling.
 * Why: the start of the name of one person's trash at the top of a drive; the person's number follows.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const PERSONS_TRASH_PREFIX = ".Trash-";
 * ```
 */
private const val PERSONS_TRASH_PREFIX: String = ".Trash-"

/**
 * What: `Regex("...")` compiles a regular expression. `"""..."""` is a raw string, where a backslash is just a
 * backslash. `RegexOption.IGNORE_CASE` is TS's `i` flag.
 * Why: the name Android's trash gives a file: `.trashed-`, a number, a dash, the old name.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const ANDROID_TRASHED_NAME = /^\.trashed-\d+-[^\/]+$/i;
 * ```
 */
private val ANDROID_TRASHED_NAME: Regex = Regex("""\.trashed-\d+-[^/]+""", RegexOption.IGNORE_CASE)

/**
 * Says whether a folder of this name is a trash.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const isTrashFolderName = (name: string): boolean =>
 *   name === '.Trash' || name === '.Trashes' || name.toUpperCase() === '$RECYCLE.BIN' || /^\.Trash-\d+$/.test(name);
 * ```
 */
fun isTrashFolderName(name: String): Boolean {
    // What:     `equals(..., ignoreCase = true)` compares without regard to case; `\$` is a literal dollar sign,
    //           which would otherwise start a placeholder in a Kotlin string.
    // Why:      Only the Windows name is compared so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (name === ".Trash" || name === ".Trashes" || name.toUpperCase() === "$RECYCLE.BIN") return true;
    // ```
    if (name == ".Trash" || name == ".Trashes" || name.equals("\$RECYCLE.BIN", ignoreCase = true)) {
        return true
    }
    // What:     `removePrefix` cuts the start off. `all { it in '0'..'9' }` is `every` with a test for a plain
    //           digit; `it` is the closure's unnamed argument and `'0'..'9'` the range of those characters.
    // Why:      The specification writes the person's number after the dash; `.Trash-old` is someone's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /^\.Trash-\d+$/.test(name);
    // ```
    /** What follows the prefix, or the whole name without it. */
    val number: String = name.removePrefix(PERSONS_TRASH_PREFIX)
    return name.startsWith(PERSONS_TRASH_PREFIX) && number.isNotEmpty() && number.all { it in '0'..'9' }
}

/**
 * Says whether a file in these folders lies in a trash. Takes only the folder names below the opened folder, outermost
 * first, so that a trash name above it cannot hide the folder the person chose.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const liesInATrashFolder = (foldersBelowOpened: readonly string[]): boolean =>
 *   foldersBelowOpened.some(isTrashFolderName);
 * ```
 */
fun liesInATrashFolder(foldersBelowOpened: List<String>): Boolean {
    // What:     `any(::isTrashFolderName)` is `some`; `::name` passes a named function as a value.
    // Why:      One trash folder anywhere on the way down is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return foldersBelowOpened.some(isTrashFolderName);
    // ```
    return foldersBelowOpened.any(::isTrashFolderName)
}

/**
 * Says whether this is a file name Android's own trash wrote.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const isAndroidTrashedName = (name: string): boolean => ANDROID_TRASHED_NAME.test(name);
 * ```
 */
fun isAndroidTrashedName(name: String): Boolean {
    // What:     `matches` asks whether the whole text fits the expression.
    // Why:      A name that merely starts with `.trashed-`, with no number, is someone's own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ANDROID_TRASHED_NAME.test(name);
    // ```
    return ANDROID_TRASHED_NAME.matches(name)
}

/**
 * The name to ask a document's file rules with: the name the file really has where the provider's ids hold it, and the
 * display name everywhere else.
 *
 * Android's own documents provider answers a file in Android's trash with the name it had before,
 * `Gone.flac` for `.trashed-1900000000-Gone.flac`, and keeps the real name only as the end of the document's id,
 * `primary:Music/.trashed-1900000000-Gone.flac`. Another provider's ids promise nothing about names.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function realFileName({ authority, documentId, displayName }): string {
 *   return authority === EXTERNAL_STORAGE ? documentId.split(':').at(-1).split('/').at(-1) : displayName;
 * }
 * ```
 */
fun realFileName(authority: String?, documentId: String, displayName: String): String {
    // What:     `if (...) { return ... }` leaves early; `!=` on a `String?` (text or nothing) is true for nothing.
    // Why:      Only Android's own provider spells the file's path in its ids.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (authority !== EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) return displayName;
    // ```
    if (authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
        return displayName
    }
    // What:     `substringAfter(':')` cuts the drive's name and its colon off (a text without a colon stays whole);
    //           `substringAfterLast('/')` keeps what follows the last slash.
    // Why:      The end of the id is the file's name on the drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return documentId.slice(documentId.indexOf(':') + 1).split('/').at(-1);
    // ```
    return documentId.substringAfter(':').substringAfterLast('/')
}
