// Result codes, JNI-visible result shapes and provider lookup values shared by the music-folder cache files.

// What:     `package dev.monochromatic.musicplayer` places these values beside the cache class and the JNI bridge.
// Why:      the Kotlin and Rust sides exchange these fixed names and numbers across JNI.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * Hidden folder every library cache lives in; the same name the desktop app uses.
 *
 * What:
 * `const val CACHE_FOLDER_NAME: String` is the single hidden folder name inside a chosen music folder.
 * `String` (sibling `StringBuilder`) is immutable text, so every file and provider call shares one value.
 * Why:
 * the desktop app and every Android installation look for this exact name under the library root.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const CACHE_FOLDER_NAME = ".monochromatic-music-player";
 * ```
 */
internal const val CACHE_FOLDER_NAME: String = ".monochromatic-music-player"

/**
 * App-private folder holding this installation's writer number and notes.
 *
 * What:
 * `const val MUSIC_FOLDER_APP_FOLDER_NAME: String` names the private folder under the app's files directory.
 * Why:
 * the folder stays out of backup and device transfer while holding the notes and the writer number.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MUSIC_FOLDER_APP_FOLDER_NAME = "music-folder-library";
 * ```
 */
internal const val MUSIC_FOLDER_APP_FOLDER_NAME: String = "music-folder-library"

/** Result code for success. */
internal const val MUSIC_FOLDER_ERROR_NONE: Int = 0

/** Result code for a missing opened or cache folder. */
internal const val MUSIC_FOLDER_ERROR_MISSING_FOLDER: Int = 1

/** Result code for a missing cache file. */
internal const val MUSIC_FOLDER_ERROR_MISSING_FILE: Int = 2

/** Result code for a provider whose folder flags do not offer file creation. */
internal const val MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED: Int = 3

/** Result code for a write the provider refused. */
internal const val MUSIC_FOLDER_ERROR_REFUSED_WRITE: Int = 4

/** Result code for a full card or exceeded quota. */
internal const val MUSIC_FOLDER_ERROR_FULL_CARD: Int = 5

/** Result code for a provider that gave a file another name than asked. */
internal const val MUSIC_FOLDER_ERROR_RENAMED_FILE: Int = 6

/** Result code for a rename target that already exists. */
internal const val MUSIC_FOLDER_ERROR_ALREADY_EXISTS: Int = 7

/** Result code for an app-folder key outside the safe alphabet. */
internal const val MUSIC_FOLDER_ERROR_INVALID_KEY: Int = 8

/** Result code for an unexpected input/output failure. */
internal const val MUSIC_FOLDER_ERROR_IO: Int = 9

/**
 * JNI-readable listing result.
 *
 * What:
 * `class MusicFolderListResult` carries one `list()` answer across JNI through public fields.
 * Why:
 * the Rust bridge reads fields by name instead of calling Kotlin getters for every list entry.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderListResult {
 *   errorCode = 0;
 *   names: string[] = [];
 *   sizes: number[] = [];
 *   modifiedNanos: number[] = [];
 * }
 * ```
 */
class MusicFolderListResult {
    /** Result code of the listing. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** File names in the cache folder. */
    @JvmField var names: Array<String> = emptyArray()
    /** Byte sizes matching [names]. */
    @JvmField var sizes: LongArray = longArrayOf()
    /** Modification times in nanoseconds matching [names]. */
    @JvmField var modifiedNanos: LongArray = longArrayOf()
}

/**
 * JNI-readable byte-array result.
 *
 * What:
 * `class MusicFolderBytesResult` carries one note read answer across JNI through public fields.
 * Why:
 * Rust needs both the error code and the optional note bytes from one object.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderBytesResult {
 *   errorCode = 0;
 *   bytes: number[] | null = null;
 * }
 * ```
 */
class MusicFolderBytesResult {
    /** Result code of the read. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** Bytes read, or null when the note is absent. */
    @JvmField var bytes: ByteArray? = null
}

/**
 * JNI-readable 64-bit value result.
 *
 * What:
 * `class MusicFolderLongResult` carries one writer-number answer across JNI through public fields.
 * Why:
 * Rust reads the result code and the 64-bit number from one object without another call.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderLongResult {
 *   errorCode = 0;
 *   value = 0;
 * }
 * ```
 */
class MusicFolderLongResult {
    /** Result code of the call. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** Value the call answered. */
    @JvmField var value: Long = 0L
}

/**
 * One child lookup outcome.
 *
 * What:
 * `class ChildLookup(val errorCode: Int, val documentId: String?)` holds either a found document id or a failure code.
 * Why:
 * the lookup returns both facts without throwing provider text into the caller.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ChildLookup {
 *   constructor(readonly errorCode: number, readonly documentId: string | null) {}
 * }
 * ```
 */
internal class ChildLookup(
    /** Result code, zero when the query itself succeeded. */
    val errorCode: Int,
    /** Document id when found. */
    val documentId: String?,
)

/**
 * One document metadata query outcome.
 *
 * What:
 * `class DocumentInfo` holds one row's error code, display name, MIME type and document flags.
 * Why:
 * folder flags and display names decide creation support and created-name guards from one row read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class DocumentInfo {
 *   constructor(
 *     readonly errorCode: number,
 *     readonly name: string,
 *     readonly mime: string,
 *     readonly flags: number,
 *   ) {}
 * }
 * ```
 */
internal class DocumentInfo(
    /** Result code, zero when the row was read. */
    val errorCode: Int,
    /** Display name of the document. */
    val name: String,
    /** MIME type of the document. */
    val mime: String,
    /** Document flags. */
    val flags: Long,
)

/**
 * One provider call outcome whose failure is already mapped and logged.
 *
 * What:
 * `class ProviderAttempt<T>` pairs the call value with a result code that is zero on success.
 * Why:
 * one helper catches the provider's documented exceptions and callers only branch on the mapped code.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ProviderAttempt<T> {
 *   constructor(readonly value: T | null, readonly errorCode: number) {}
 * }
 * ```
 */
internal class ProviderAttempt<T>(
    /** Value when the call succeeded, or null after a mapped failure. */
    val value: T?,
    /** Mapped folder result code, zero on success. */
    val errorCode: Int,
)
