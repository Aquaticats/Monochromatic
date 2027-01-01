// Android persistence boundary for the pure Session model. Writes contain one playback-mode key.

// What:     `package ...musicplayer` places this Android-specific object beside the
//           service that calls it.
// Why:      SharedPreferences must stay outside the platform-independent core package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession
import dev.monochromatic.musicplayer.session.defaultAppVolumePercent
import dev.monochromatic.musicplayer.session.defaultAutoPlayOnSelect
import dev.monochromatic.musicplayer.session.defaultInvertTheme
import dev.monochromatic.musicplayer.session.positionBits
import dev.monochromatic.musicplayer.session.resolveAppVolume
import dev.monochromatic.musicplayer.session.resolveMemoryLimit
import dev.monochromatic.musicplayer.session.storedPositionSecs

// What:     Android Context resolves app-private services and storage.
// Why:      Both public operations open this app's SharedPreferences file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     SharedPreferences is Android's primitive key/value store.
// Why:      The session is a small flat record that needs no database.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SharedPreferences } from "android/content";
// ```
import android.content.SharedPreferences

// What:     AndroidX `edit` opens an editor, runs one receiver lambda, and applies it.
// Why:      Save updates related keys in one batch.
//
// In TS you'd write (pseudocode):
// ```ts
// import { edit } from "androidx/core/content";
// ```
import androidx.core.content.edit

// What:     PlaybackMode is the four-state model and owns wire decoding helpers.
// Why:      Persistence converts the stored playback mode into this value before returning a Session.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.queue.playbackModeFromStoredName
import dev.monochromatic.musicplayer.queue.playbackModeStoredName

// What:     Session is the immutable pure value written and restored here.
// Why:      Storage code should not expose raw keys to the controller.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import android.util.Log` writes the warning when a stored template is replaced by its default.
// Why:      A corrupt or refused stored text must leave a trace, so the fallback is visible in the log.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `TemplateKind` and the template bindings validate stored template text.
// Why:      A stored template is used only when it parses and applies, so the store needs the engine and its samples.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateKind, evaluateTemplateText } from "./core/TemplateBridge";
// ```
// What:     `import dev.monochromatic.musicplayer.core.FULL_APP_VOLUME_PERCENT` names the default and ceiling of the
//           app-volume preference.
// Why:      a missing or unreadable kept value uses the same 100% the shared Rust slider ends at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FULL_APP_VOLUME_PERCENT } from "./core/AppVolume";
// ```
import dev.monochromatic.musicplayer.core.PlayingTrackFields
// What:     `import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation` names the remembered read-only folder
//           situations.
// Why:      A stored situation is decoded back to this enum, and an unknown stored name reads as no remembered one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.TEMPLATE_SAMPLE_TRACKS
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.MAX_TEXT_SIZE_SP
import dev.monochromatic.musicplayer.core.MIN_TEXT_SIZE_SP
import dev.monochromatic.musicplayer.core.TextSizeElement
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.core.TrackFields
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.evaluateTemplateText
import dev.monochromatic.musicplayer.core.storedTextSizeIsReadable
import dev.monochromatic.musicplayer.core.storedTextSizeOr
import java.util.concurrent.ConcurrentHashMap

// What:     `object` creates one stateless singleton, unlike an instantiable `class`.
// Why:      Session persistence needs no per-instance state.
//
// In TS you'd write (pseudocode):
// ```ts
// export const SessionStore = { load() {}, save() {} };
// ```
/** Loads and saves the Android playback session. */
object SessionStore {
    /** App-private preferences file name. */
    private const val PREFS_NAME: String = "session"

    // What:     `private const val SETTINGS_PREFS_NAME: String = "settings"` names the preference file that holds the
    //           settings travelling to a new phone.
    // Why:      Android backup rules select whole preference files, so settings must live apart from the session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const SETTINGS_PREFS_NAME = "settings";
    // ```
    /** App-private preferences file name that holds the settings sent to a new phone. */
    private const val SETTINGS_PREFS_NAME: String = "settings"

    // What:     `private const val KEY_SETTINGS_SPLIT_MIGRATED` marks the one-way move out of the old session file.
    // Why:      A moved or reset setting must not be copied back from an old key the update left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_SETTINGS_SPLIT_MIGRATED = "settings_split_migrated";
    // ```
    /** Session preference key marking that the update moved the settings into their own file. */
    private const val KEY_SETTINGS_SPLIT_MIGRATED: String = "settings_split_migrated"

    // What:     `private const val KEY_SETTINGS_MIRROR_COMPLETE` marks that the session file carries a complete copy
    //           of every setting key.
    // Why:      Only with that marker may the session file win over the settings file at the first read of a process;
    //           without it a restored backup or a main build without a mirror supplies the settings instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_SETTINGS_MIRROR_COMPLETE = "settings_mirror_complete";
    // ```
    /** Session preference key marking that the session file mirrors the settings file. */
    private const val KEY_SETTINGS_MIRROR_COMPLETE: String = "settings_mirror_complete"

    // What:     `private val settingsFilesLock: Any = Any()` guards the one-time open and reconciliation of both files.
    // Why:      Warm-up and the first screen may read settings at the same time, and only one may reconcile them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settingsFilesLock = {};
    // ```
    /** Monitor object guarding the one-time open and reconciliation of both preference files. */
    private val settingsFilesLock: Any = Any()

    // What:     `private data class OpenedSettingsFiles` keeps both open preference files for one application process.
    // Why:      Returning the cached handles keeps a start at one open of each file instead of reopening per setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type OpenedSettingsFiles = { application: Context; session: SharedPreferences; settings: SharedPreferences };
    // ```
    /** The open session and settings preference files of one application context. */
    private data class OpenedSettingsFiles(
        /** Application context the handles belong to, compared by identity to notice a new process. */
        val application: Context,
        /** Session preference file, which also mirrors the settings for 0.2.1-alpha.6. */
        val session: SharedPreferences,
        /** Settings preference file, the one Android backup copies to a new phone. */
        val settings: SharedPreferences,
    )

    // What:     `@Volatile private var openedSettingsFiles` holds the preference files opened for this process.
    // Why:      Every read and write shares them after the first open, so the start does not reopen either file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let openedSettingsFiles: OpenedSettingsFiles | null = null;
    // ```
    /** Open preference files for the process, or null before the first read or write. */
    @Volatile
    private var openedSettingsFiles: OpenedSettingsFiles? = null

    /** Base64 AES-256-GCM sealed selected URI and display path. */
    private const val KEY_SELECTED_SEALED: String = "selected_sealed"

    /** Sealing hook defaulting to native AES-256-GCM; JVM tests without the Android .so may swap it. */
    internal var sealBytes: (Context, ByteArray) -> ByteArray? = TruePeakGain::sealSelected

    /** Opening hook defaulting to native AES-256-GCM; JVM tests without the Android .so may swap it. */
    internal var openBytes: (Context, ByteArray) -> ByteArray? = TruePeakGain::openSelected

    // What:     `private const val SAVE_THREAD_NAME: String = "session-save"` names the one background writer thread.
    // Why:      Logcat and thread dumps show which thread seals and writes a captured session off the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const SAVE_THREAD_NAME = "session-save";
    // ```
    /** Name of the single daemon thread that seals and writes captured sessions. */
    private const val SAVE_THREAD_NAME: String = "session-save"

    // What:     `private data class CapturedSave` holds one accepted session capture, its sequence number, and whether
    //           a locked selection must stay stored.
    // Why:      The background writer needs the captured values and the sequence to discard an older capture once a
    //           newer one has arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type CapturedSave = { sequence: number; context: Context; session: Session; keepLockedSelection: boolean };
    // ```
    /** One session capture waiting for the background writer, numbered so a newer capture replaces it. */
    private data class CapturedSave(
        /** Order number of this capture among all saves; a capture is written only while it is the newest. */
        val sequence: Long,
        /** Application context used to open the preference file on the writer thread. */
        val context: Context,
        /** Values captured when the save was requested. */
        val session: Session,
        /** Whether a selection that stayed locked must stay stored instead of being removed. */
        val keepLockedSelection: Boolean,
    )

    // What:     `private data class SealedSelection` pairs the plaintext selection payload with its sealed Base64 text.
    // Why:      A save whose payload is unchanged can reuse the stored sealed text without waiting for the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type SealedSelection = { payload: string; sealedText: string };
    // ```
    /** Plaintext selection payload and the Base64 sealed text written for it. */
    private data class SealedSelection(
        /** Plain text of the selected URI, display path, and optional gain that produced the sealed text. */
        val payload: String,
        /** Base64 of the sealed bytes stored under `selected_sealed`. */
        val sealedText: String,
    )

    // What:     `private val saveLock: ReentrantLock = ReentrantLock()` guards the capture queue, sequence number, and
    //           preference write, and carries a condition the writer and test waits sleep on.
    // Why:      The main thread captures and the writer thread seals, so their handoff and the in-memory preference
    //           write must not interleave; the lock covers no actor wait and no disk wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saveLock = new Mutex();
    // const saveAwait = new ConditionVariable();
    // ```
    /** Guards the pending capture, its sequence number, the writer start flag, and the preference write. */
    private val saveLock: java.util.concurrent.locks.ReentrantLock = java.util.concurrent.locks.ReentrantLock()

    // What:     `private val saveAwait: Condition` wakes the writer and a test waiting for the background write.
    // Why:      `Condition` works with `ReentrantLock` to wait without busy polling or lost wakeups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saveAwait = saveLock.newCondition();
    // ```
    /** Condition signalled whenever a capture is queued or the writer finishes one. */
    private val saveAwait: java.util.concurrent.locks.Condition = saveLock.newCondition()

    // What:     `private var pendingSave: CapturedSave? = null` holds the newest capture the writer has not started.
    // Why:      A newer capture replaces one still waiting, so only the newest unwritten capture is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingSave: CapturedSave | null = null;
    // ```
    /** Newest captured save the writer has not picked up yet, or null when none waits. */
    private var pendingSave: CapturedSave? = null

    // What:     `private var latestSaveSequence: Long = 0L` numbers every accepted save.
    // Why:      A writer that finishes sealing an older capture must discard it when a newer capture already arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let latestSaveSequence = 0;
    // ```
    /** Order number of the newest accepted save, which an older sealing result checks before writing. */
    private var latestSaveSequence: Long = 0L

    // What:     `private var writerStarted: Boolean = false` records whether the one writer thread exists.
    // Why:      The writer thread is created on the first save that needs sealing and waits for later captures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let writerStarted = false;
    // ```
    /** Whether the single background writer thread has been started. */
    private var writerStarted: Boolean = false

    // What:     `private var writeInFlight: Boolean = false` records that the writer is sealing or writing a capture.
    // Why:      Tests wait until no capture is queued and none is in flight, so a read sees the finished write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let writeInFlight = false;
    // ```
    /** Whether the writer thread is sealing or writing a capture right now. */
    private var writeInFlight: Boolean = false

    // What:     `@Volatile private var cachedSealedSelection: SealedSelection? = null` remembers the last sealed
    //           selection payload and its Base64 text.
    // Why:      An unchanged selection can be written at once with `apply()`, which Android flushes before a lifecycle
    //           transition completes, without waiting for the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cachedSealedSelection: SealedSelection | null = null;
    // ```
    /** Last sealed selection payload and Base64 text, or null before one is known. */
    @Volatile
    private var cachedSealedSelection: SealedSelection? = null

    /** Raw Double-bit resume-position key. */
    private const val KEY_POSITION: String = "position_bits"

    /** Key of the mark of the library the stored place belongs to. */
    private const val KEY_PLACE_LIBRARY: String = "place_library"

    /** Key of the time the stored place was written, in nanoseconds since 1970. */
    private const val KEY_PLACE_WRITTEN_AT: String = "place_written_at"

    /** Current single playback-mode key. */
    private const val KEY_PLAYBACK_MODE: String = "playback_mode"

    // What:     `private const val KEY_AUDIO_ACCESS_REQUESTED: String = "audio_access_requested"` names the request
    //           flag.
    // Why:      The first-run decision needs to know whether this app already asked Android for music access, because
    //           Android stops showing its prompt after repeated refusals and the flag tells the two cases apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_AUDIO_ACCESS_REQUESTED = "audio_access_requested";
    // ```
    /** Persisted flag that this app has already asked Android for music access. */
    private const val KEY_AUDIO_ACCESS_REQUESTED: String = "audio_access_requested"

    // What:     `private const val KEY_NOTIFICATION_ACCESS_REQUESTED: String = "notification_access_requested"` names
    //           the flag that records the one notification permission ask.
    // Why:      D107 asks for the notification permission once, so a denial must still be remembered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_NOTIFICATION_ACCESS_REQUESTED = "notification_access_requested";
    // ```
    /** Preference key of the flag that records that the app asked for the notification permission. */
    private const val KEY_NOTIFICATION_ACCESS_REQUESTED: String = "notification_access_requested"

    // What:     `private const val KEY_READ_ONLY_FOLDER_NOTICE_PREFIX` starts each remembered read-only folder key.
    // Why:      D147 remembers the last posted situation per folder; the suffix is the folder's SHA-256 fingerprint,
    //           so the remembered state holds no readable path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_READ_ONLY_FOLDER_NOTICE_PREFIX = "read_only_folder_notice_";
    // ```
    /** Prefix of the preference key that remembers one folder's last posted read-only situation. */
    private const val KEY_READ_ONLY_FOLDER_NOTICE_PREFIX: String = "read_only_folder_notice_"

    // What:     `private const val KEY_TEMPLATE_PREFIX: String = "template_"` starts each template's preference key.
    // Why:      Each template kind keeps its own text, so its key is this prefix followed by the kind's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_TEMPLATE_PREFIX = "template_";
    // ```
    /** Prefix of the preference key that holds one template's stored text. */
    private const val KEY_TEMPLATE_PREFIX: String = "template_"

    // What:     `private const val KEY_AUTO_PLAY_ON_SELECT: String = "auto_play_on_select"` names the setting key.
    // Why:      D129 keeps Auto-play on select beside the templates in this preference file; a file without the key
    //           reads as on (the default).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_AUTO_PLAY_ON_SELECT = "auto_play_on_select";
    // ```
    /** Preference key of the Auto-play on select setting. */
    private const val KEY_AUTO_PLAY_ON_SELECT: String = "auto_play_on_select"

    // What:     `private const val KEY_APP_VOLUME_PERCENT: String = "app_volume_percent"` names the app-volume key.
    // Why:      D194 keeps the slider on the device where it was set, beside Auto-play on select and never in the
    //           music folder; the value is a whole percentage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_APP_VOLUME_PERCENT = "app_volume_percent";
    // ```
    /** Preference key of the app-volume percentage. */
    private const val KEY_APP_VOLUME_PERCENT: String = "app_volume_percent"

    /** Whether to use the opposite of the current system theme. */
    private const val KEY_INVERT_THEME: String = "invert_theme"

    // What:     `private const val KEY_TRACK_LEVEL_MEMORY_LIMIT: String = "track_level_memory_limit"` names the
    //           preference key that holds a chosen memory limit.
    // Why:      D144 stores the setting in this preference file, and an absent key means Automatic, so a fresh
    //           install and a reset both need no stored marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_TRACK_LEVEL_MEMORY_LIMIT = "track_level_memory_limit";
    // ```
    /** Preference key of the chosen memory limit for track levels, absent while Automatic holds. */
    private const val KEY_TRACK_LEVEL_MEMORY_LIMIT: String = "track_level_memory_limit"

    // What:     `private val KEY_TEXT_SIZES` names the four preference keys of the Text size setting.
    // Why:      They are the desktop session file's four flat keys, so one written value means the same in both apps
    //           and a settings backup carries them to a new phone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const KEY_TEXT_SIZES = [
    //   "text_size_pane_title_px", "text_size_group_heading_px",
    //   "text_size_folder_name_px", "text_size_track_title_px",
    // ];
    // ```
    /** The four preference keys of the Text size setting, in page row order. */
    private val KEY_TEXT_SIZES: List<String> = TextSizeElement.entries.map { element -> element.key }

    // What:     `private val TEMPLATE_VALIDATION_TRACKS` are the stand-in tracks plus one track with no values.
    // Why:      A stored template must apply to a track whose duration and peak are unknown, which is every row
    //           before analysis, so the blank track is checked alongside the samples.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const TEMPLATE_VALIDATION_TRACKS = [...TEMPLATE_SAMPLE_TRACKS, blankTrack];
    // ```
    /** Stand-in tracks and one track with no values, which every stored template must apply to. */
    private val TEMPLATE_VALIDATION_TRACKS: List<PlayingTrackFields> = TEMPLATE_SAMPLE_TRACKS + listOf(
        PlayingTrackFields(
            track = TrackFields(
                title = "",
                file = "",
                ext = "",
                folder = "",
                path = "",
                len = null,
                peak = null,
            ),
            placeInFolder = null,
            tracksInFolder = null,
        ),
    )

    // What:     `fun load(context: Context): Session` reads primitives and returns
    //           one typed value. Nullable String reads distinguish missing keys.
    // Why:      A missing current mode falls back to In order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function load(context: Context): Session { /* decode */ }
    // ```
    /** Returns whether this launch's saved session holds a sealed selected-track record. */
    fun hasStoredSealedSelection(context: Context): Boolean =
        prefs(context).contains(KEY_SELECTED_SEALED)

    /**
     * Reads the session's plain values and the sealed selected-track bytes without opening them, so a locked cache
     * keeps its saved selection apart from "nothing saved".
     *
     * @param context any context of this app
     */
    fun read(context: Context): StoredSessionRead {
        /** Preferences handle reused for all reads. */
        val preferences: SharedPreferences = prefs(context)
        /** Stored playback-mode text, or null when absent or unreadable. */
        val storedMode: String? = storedString(preferences, KEY_PLAYBACK_MODE)
        /** Exactly one decoded playback behavior. */
        val playbackMode: PlaybackMode = storedMode?.let { mode -> playbackModeFromStoredName(mode) }
            ?: PlaybackMode.IN_ORDER
        /** Base64 sealed selected-track text, or null when the store holds no sealed selection. */
        val sealedText: String? = storedString(preferences, KEY_SELECTED_SEALED)
        // What:     `val sealedBytes: ByteArray?` decodes the sealed selection bytes without opening them.
        // Why:      opening needs the cache secret, which may still be locked when the library loads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sealedBytes = sealedText === null ? null : base64Decode(sealedText);
        // ```
        /** Sealed selected-track bytes decoded from Base64, or null when the store holds no sealed selection. */
        val sealedBytes: ByteArray? = if (sealedText == null) {
            null
        } else {
            try {
                android.util.Base64.decode(sealedText, android.util.Base64.NO_WRAP)
            } catch (error: IllegalArgumentException) {
                Log.w(LOG_TAG, "stored sealed selection is not valid Base64", error)
                ByteArray(0)
            }
        }
        // What:     Build the plain session and keep the sealed bytes beside it.
        // Why:      the settings and position apply at once while the selection opens off the main thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { session: new playSession(null, null, position, mode), sealedSelection: sealedBytes };
        // ```
        /** Plain session values without a selection until sealed bytes open. */
        val session: Session = playSession(
            selected = null,
            selectedDisplay = null,
            positionSecs = storedPositionSecs(storedLong(preferences, KEY_POSITION)),
            playbackMode = playbackMode,
            placeLibrary = storedString(preferences, KEY_PLACE_LIBRARY),
            // What:     `contains` asks whether the key exists, and the `if` is an expression.
            // Why:      A missing time must stay null, not read as the year 1970.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // placeWrittenAtNanos: preferences.has(KEY) ? preferences.getLong(KEY) : null,
            // ```
            placeWrittenAtNanos = storedLong(preferences, KEY_PLACE_WRITTEN_AT),
        )
        return StoredSessionRead(session = session, sealedSelection = sealedBytes)
    }

    /**
     * Restores a session synchronously; a sealed selection tries the injected byte opener at once, which host tests
     * stub.
     *
     * @param context any context of this app
     */
    fun load(context: Context): Session {
        /** Plain session values and the sealed selection bytes read from the store. */
        val stored: StoredSessionRead = read(context)
        /** Sealed selected-track bytes, or null when the store holds none. */
        val sealed: ByteArray = stored.sealedSelection ?: return stored.session
        // What:     `val opened: ByteArray? = try { openBytes(context, sealed) } catch ...` opens the sealed bytes now.
        // Why:      a synchronous caller expects the selected track beside the plain values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = try { openBytes(context, sealed) } catch { null };
        // return withOpenedSelection(stored.session, opened);
        // ```
        /** Plain UTF-8 selected-track bytes after unsealing, or null when they cannot be opened. */
        val opened: ByteArray? = try {
            openBytes(context, sealed)
        } catch (error: IllegalArgumentException) {
            Log.w(LOG_TAG, "could not open the stored selected track", error)
            null
        }
        return withOpenedSelection(session = stored.session, opened = opened)
    }

    // What:     `internal data class OpenedSelection` holds the three values one sealed selection carries: the
    //           selected track's URI, its display path, and the gain the track is known to have.
    // Why:      One value keeps the parser's three answers together, and the gain stays nullable so an unmeasured
    //           track opens with none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type OpenedSelection = {
    //   selected: string | null;
    //   selectedDisplay: string | null;
    //   selectedGain: number | null;
    // };
    // ```
    /** One sealed selection's decoded values: the URI, the display path, and the optional known gain. */
    internal data class OpenedSelection(
        /** Selected track URI, or null when the sealed bytes held none. */
        val selected: String?,
        /** Selected track display path, or null when the sealed bytes held none. */
        val selectedDisplay: String?,
        /** Gain sealed with the track's address, or null when the store saved none. */
        val selectedGain: Float?,
    )

    // What:     `private const val GAIN_LINE_PREFIX` is the marker of the sealed payload's optional third line, which
    //           carries the gain as its raw 32-bit pattern in decimal.
    // Why:      A marker keeps the gain line apart from a payload without one and lets a malformed line read as
    //           "no gain" without losing the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const GAIN_LINE_PREFIX = "gain=";
    // ```
    /** Marker of the sealed payload's optional third line, which holds the gain's raw bits in decimal. */
    private const val GAIN_LINE_PREFIX: String = "gain="

    // What:     `internal fun selectionPayload(selected, selectedDisplay, selectedGain)` builds the plain text the
    //           sealing hook encrypts: the URI, a newline, the display path, and when the track has a known gain a
    //           third line holding its raw bits as `gain=<bits>`.
    // Why:      Nothing about the track stands in plain text in the preferences, and an unknown gain writes no third
    //           line so an unmeasured track saves none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function selectionPayload(selected, selectedDisplay, selectedGain): string {
    //   const base = `${selected ?? ""}\n${selectedDisplay ?? ""}`;
    //   if (selected === null || selectedGain === null) return base;
    //   return `${base}\ngain=${floatToRawBits(selectedGain)}`;
    // }
    // ```
    /**
     * Returns the plain text sealed under the selected-track record.
     *
     * @param selected selected track URI, or null when nothing is selected
     * @param selectedDisplay display path the library showed for the selected track, or null
     * @param selectedGain gain the track is known to have, or null to write none
     */
    internal fun selectionPayload(
        selected: String?,
        selectedDisplay: String?,
        selectedGain: Float?,
    ): String {
        // What:     `val base: String = "${...}\n${...}"` joins the URI and display path with one newline.
        // Why:      The first two lines carry the track when no gain is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = `${selected ?? ""}\n${selectedDisplay ?? ""}`;
        // ```
        /** URI and display path as the first two newline-separated lines. */
        val base: String = "${selected.orEmpty()}\n${selectedDisplay.orEmpty()}"
        // What:     `if (selected == null || selectedGain == null) return base` omits the gain line when no track is
        //           selected or no gain is known.
        // Why:      An unmeasured track started at the unknown level must not save that level as a measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (selected === null || selectedGain === null) return base;
        // ```
        if (selected == null || selectedGain == null) {
            return base
        }
        // What:     `selectedGain.toRawBits()` reads the `Float`'s 32 IEEE-754 bits as an `Int`; the `toString()`
        //           writes them in decimal after `gain=`.
        // Why:      Raw bits round-trip the exact gain without decimal rounding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${base}\ngain=${floatToRawBits(selectedGain)}`;
        // ```
        return "$base\n$GAIN_LINE_PREFIX${selectedGain.toRawBits()}"
    }

    // What:     `private fun parseSelectionGain(line)` turns the optional third payload line back into a gain, or
    //           null when the line is absent, lacks the marker, is not a decimal integer, or is not a usable gain.
    // Why:      A track with no known gain has two lines and must open, and a damaged gain line must leave the track
    //           without a gain instead of refusing the whole selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function parseSelectionGain(line: string | null): number | null {
    //   if (line === null || !line.startsWith("gain=")) return null;
    //   const bits = Number.parseInt(line.slice(5), 10);
    //   if (Number.isNaN(bits)) return null;
    //   const gain = intBitsToFloat(bits);
    //   if (Number.isNaN(gain) || gain <= 0 || gain > 1) return null;
    //   return gain;
    // }
    // ```
    /** Returns the usable gain on a sealed payload's optional third [line], or null when none is usable. */
    private fun parseSelectionGain(line: String?): Float? {
        // What:     `if (line == null || !line.startsWith(GAIN_LINE_PREFIX)) return null` treats a missing or
        //           unrecognized line as no saved gain.
        // Why:      A payload without a known gain has two lines and must open without a gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line === null || !line.startsWith("gain=")) return null;
        // ```
        if (line == null || !line.startsWith(GAIN_LINE_PREFIX)) {
            return null
        }
        // What:     `line.removePrefix(GAIN_LINE_PREFIX).toIntOrNull() ?: return null` parses the decimal raw bits, or
        //           returns null when the text is not an integer.
        // Why:      A malformed gain line loses only the gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = Number.parseInt(line.slice(5), 10);
        // if (Number.isNaN(bits)) return null;
        // ```
        /** Raw 32-bit pattern of the saved gain, or null when the line was not an integer. */
        val bits: Int = line.removePrefix(GAIN_LINE_PREFIX).toIntOrNull() ?: return null
        // What:     `Float.fromBits(bits)` builds the `Float` whose raw IEEE-754 bits are `bits`.
        // Why:      It is the exact inverse of the `toRawBits()` the payload writer used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gain = intBitsToFloat(bits);
        // ```
        /** Gain decoded from the saved raw bits. */
        val gain: Float = Float.fromBits(bits)
        // What:     `if (gain.isNaN() || gain <= 0.0f || gain > 1.0f) return null` rejects a non-finite, zero,
        //           negative, or above-unity gain.
        // Why:      Attenuation gains lie in `(0, 1]`; a damaged value must not reach the native engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isNaN(gain) || gain <= 0 || gain > 1) return null;
        // ```
        if (gain.isNaN() || gain <= 0.0f || gain > 1.0f) {
            return null
        }
        // What:     Return the decoded gain.
        // Why:      The selection's saved gain is usable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return gain;
        // ```
        return gain
    }

    /**
     * Splits opened selected-track bytes into the selected URI, its display path, and its optional saved gain.
     *
     * @param plainBytes UTF-8 bytes the sealed selection carried
     */
    internal fun parseSelection(plainBytes: ByteArray): OpenedSelection {
        /** The address on the first line, then everything after it. */
        val parts: List<String> = String(plainBytes, Charsets.UTF_8).split('\n', limit = 2)
        /** Selected track URI, or null when the first line is empty. */
        val uri: String? = parts.getOrNull(0)?.takeIf { it.isNotEmpty() }
        /** Display path, and the gain line behind it when there is one; empty when nothing follows the address. */
        val rest: String = parts.getOrNull(1).orEmpty()
        // What:     `rest.substringAfterLast('\n', missingDelimiterValue = "")` takes the text after the last line
        //           break, or nothing when there is no line break.
        // Why:      A file name may hold line breaks of its own, so the gain line is found from the end; counting lines
        //           from the start would cut such a name short and lose its gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gain = parseSelectionGain(rest.includes("\n") ? rest.slice(rest.lastIndexOf("\n") + 1) : "");
        // ```
        /** Saved gain on the last line, or null when that line belongs to the display path. */
        val gain: Float? = parseSelectionGain(line = rest.substringAfterLast('\n', missingDelimiterValue = ""))
        /** Selected track display path with every line of it, or null when there is none. */
        val display: String? = (if (gain == null) rest else rest.substringBeforeLast('\n')).takeIf { it.isNotEmpty() }
        return OpenedSelection(
            selected = uri,
            selectedDisplay = display,
            selectedGain = gain,
        )
    }

    /**
     * Returns [session] with the selection [opened] carries, or with no selection when [opened] is null.
     *
     * @param session plain session values whose selection is filled in
     * @param opened plaintext bytes opened from the sealed selection, or null when none opened
     */
    internal fun withOpenedSelection(session: Session, opened: ByteArray?): Session {
        // What:     `val selection = if (opened == null) null else parseSelection(opened)` parses the selection or
        //           takes null.
        // Why:      an unopened selection leaves the session without a selected track or gain, as before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selection = opened === null ? null : parseSelection(opened);
        // ```
        /** Selection parsed from [opened], or null when nothing opened. */
        val selection: OpenedSelection? = if (opened == null) null else parseSelection(opened)
        return session.copy(
            selected = selection?.selected,
            selectedDisplay = selection?.selectedDisplay,
            selectedGain = selection?.selectedGain,
        )
    }

    /** Persists current state using only the four-state playback schema and sealed selected-track fields. */
    fun save(context: Context, session: Session) {
        save(context = context, session = session, keepLockedSelection = false)
    }

    /**
     * Persists current state, keeping an unopened stored selection when [keepLockedSelection] is true. Captures the
     * values now and returns at once; a selection whose sealed bytes are not known yet is sealed and written by one
     * background thread, so the calling thread never waits for the cache actor or the disk.
     *
     * @param context any context of this app
     * @param session session to write
     * @param keepLockedSelection whether a selection that stayed locked must stay stored instead of being removed
     */
    internal fun save(context: Context, session: Session, keepLockedSelection: Boolean) {
        /** Application context the writer opens the preference file with. */
        val appContext: Context = context.applicationContext
        /** Whether this session names a track that must be sealed into the stored selection record. */
        val needsSeal: Boolean = session.selected != null || session.selectedDisplay != null
        /** Plain text of the selected URI, display path, and known gain, or null when no track is selected. */
        val payload: String? = if (needsSeal) {
            selectionPayload(
                selected = session.selected,
                selectedDisplay = session.selectedDisplay,
                selectedGain = session.selectedGain,
            )
        } else {
            null
        }
        // What:     `saveLock.lock() ... finally { saveLock.unlock() }` numbers this capture and either writes the
        //           values that need no seal now or leaves the newest capture for the writer thread.
        // Why:      The preference write updates the in-memory map at once and queues only the disk write, so it never
        //           waits for the actor or the disk; the lock keeps a newer capture from being overwritten by an older
        //           seal that returns later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // saveLock.lock();
        // try {
        //   const sequence = ++latestSaveSequence;
        //   const cached = cachedSealedSelection;
        //   if (!needsSeal) { pendingSave = null; writeSession(...); saveAwait.signalAll(); return; }
        //   if (cached?.payload === payload && stored === cached.sealedText) {
        //     pendingSave = null; writeSession(..., cached.sealedText, false); saveAwait.signalAll(); return;
        //   }
        //   pendingSave = { sequence, context: appContext, session, keepLockedSelection };
        //   startWriter(); saveAwait.signalAll();
        // } finally { saveLock.unlock(); }
        // ```
        saveLock.lock()
        try {
            latestSaveSequence += 1
            /** Order number of this capture, which the writer compares before writing. */
            val sequence: Long = latestSaveSequence
            /** Sealed text known for this payload, or null when the cache actor must seal it. */
            val cached: SealedSelection? = cachedSealedSelection
            if (!needsSeal) {
                pendingSave = null
                writeSession(
                    context = appContext,
                    session = session,
                    keepLockedSelection = keepLockedSelection,
                    sealedEncoded = null,
                )
                saveAwait.signalAll()
                return
            }
            if (
                cached != null &&
                payload != null &&
                cached.payload == payload &&
                prefs(appContext).getString(KEY_SELECTED_SEALED, null) == cached.sealedText
            ) {
                pendingSave = null
                writeSession(
                    context = appContext,
                    session = session,
                    keepLockedSelection = keepLockedSelection,
                    sealedEncoded = cached.sealedText,
                )
                saveAwait.signalAll()
                return
            }
            pendingSave = CapturedSave(
                sequence = sequence,
                context = appContext,
                session = session,
                keepLockedSelection = keepLockedSelection,
            )
            startWriterLocked()
            saveAwait.signalAll()
        } finally {
            saveLock.unlock()
        }
    }

    /**
     * What:     Stores the playback mode and nothing else. `copy(...)` makes a record with some fields changed;
     *           `?.` acts only on a value that is not null.
     * Why:      While a song opened from outside is showing, the saved track and position must stay those of
     *           the person's own folder (decision D171). A save still waiting for its writer is given the new
     *           settings, so it does not bring back old ones.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * saveSettings(context, session: Session): void
     * ```
     */
    internal fun saveSettings(context: Context, session: Session) {
        saveLock.lock()
        try {
            pendingSave = pendingSave?.let { waiting ->
                waiting.copy(
                    session = waiting.session.copy(playbackMode = session.playbackMode),
                )
            }
            prefs(context.applicationContext).edit {
                putString(KEY_PLAYBACK_MODE, playbackModeStoredName(session.playbackMode))
            }
        } finally {
            saveLock.unlock()
        }
    }

    // What:     `internal fun rememberSealedSelection(sealed, plaintext)` remembers the payload of sealed bytes the
    //           cache opened, with their Base64 text.
    // Why:      A session whose selection did not change can then be saved with `apply()` without asking the actor
    //           to seal it again, so the background and service-end saves finish without waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function rememberSealedSelection(sealed: Uint8Array, plaintext: Uint8Array): void {
    //   cachedSealedSelection = { payload: utf8(plaintext), sealedText: base64(sealed) };
    // }
    // ```
    /**
     * Records the plaintext payload carried by [sealed] bytes so an unchanged selection needs no new seal.
     *
     * @param sealed sealed selection bytes opened by the cache
     * @param plaintext plaintext bytes the sealed bytes opened to
     */
    internal fun rememberSealedSelection(sealed: ByteArray, plaintext: ByteArray) {
        cachedSealedSelection = SealedSelection(
            payload = String(plaintext, Charsets.UTF_8),
            sealedText = android.util.Base64.encodeToString(sealed, android.util.Base64.NO_WRAP),
        )
    }

    // What:     `private fun startWriterLocked()` starts the one daemon writer thread when it does not run yet.
    // Why:      Sealing may wait for the busy cache actor, so it must run off the calling thread; one thread keeps
    //           saves ordered and lets a newer capture replace one still waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function startWriterLocked(): void {
    //   if (writerStarted) return;
    //   writerStarted = true;
    //   new Thread(runWriter, "session-save").start();
    // }
    // ```
    /** Starts the single daemon thread that seals and writes captured sessions; caller holds `saveLock`. */
    private fun startWriterLocked() {
        if (writerStarted) {
            return
        }
        writerStarted = true
        /** Single daemon thread that seals and writes every captured session. */
        val writer: Thread = Thread({ runWriter() }, SAVE_THREAD_NAME)
        writer.isDaemon = true
        writer.start()
    }

    // What:     `private fun runWriter()` is the loop of the one writer thread: wait for a capture, then process it.
    // Why:      The loop keeps every seal and preference write on that one thread, so saves stay ordered and nothing
    //           blocks the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function runWriter(): void {
    //   while (true) {
    //     const capture = takePendingSave();
    //     processCapturedSave(capture);
    //   }
    // }
    // ```
    /** Waits for the newest captured save and writes it until the process ends. */
    private fun runWriter() {
        while (true) {
            /** Newest capture taken from the queue. */
            saveLock.lock()
            /** Capture handed to this pass, removed from the queue so a newer one can replace it. */
            var next: CapturedSave? = null
            try {
                while (pendingSave == null) {
                    saveAwait.await()
                }
                next = pendingSave
                pendingSave = null
                writeInFlight = true
            } finally {
                saveLock.unlock()
            }
            // What:     `val capture: CapturedSave = next ?: continue` takes the capture and continues the loop when
            //           none was there.
            // Why:      The compiler needs a non-null value while the try block above still clears the lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const capture = next; if (capture === null) continue;
            // ```
            /** Capture this pass seals and writes. */
            val capture: CapturedSave = next ?: continue
            // What:     `try { processCapturedSave(capture) } finally { ... }` clears the in-flight flag even when the
            //           capture throws.
            // Why:      Tests waiting for the writer to finish must not hang after a failed save.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { processCapturedSave(capture); } finally { writeInFlight = false; saveAwait.signalAll(); }
            // ```
            try {
                processCapturedSave(capture)
            } finally {
                saveLock.lock()
                try {
                    writeInFlight = false
                    saveAwait.signalAll()
                } finally {
                    saveLock.unlock()
                }
            }
        }
    }

    // What:     `private fun processCapturedSave(capture)` seals the capture's selection when needed and writes the
    //           session unless a newer capture arrived meanwhile.
    // Why:      A slow seal of an old capture must never overwrite the newest state; every failure leaves a log line
    //           with its cause instead of killing the writer thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function processCapturedSave(capture: CapturedSave): void {
    //   try {
    //     let sealedEncoded = null;
    //     if (capture.session.selected !== null || capture.session.selectedDisplay !== null) {
    //       const payload = selectionPayload(
    //         capture.session.selected, capture.session.selectedDisplay, capture.session.selectedGain,
    //       );
    //       const bytes = sealBytes(capture.context, utf8(payload));
    //       sealedEncoded = bytes === null ? null : base64(bytes);
    //     }
    //     saveLock.lock();
    //     try {
    //       if (capture.sequence !== latestSaveSequence) return;
    //       writeSession(capture.context, capture.session, capture.keepLockedSelection, sealedEncoded);
    //     } finally { saveLock.unlock(); }
    //   } catch (error) {
    //     Log.w(LOG_TAG, "session save failed", error);
    //   }
    // }
    // ```
    /** Seals and writes one captured save unless a newer capture has already replaced it. */
    private fun processCapturedSave(capture: CapturedSave) {
        // What:     `runCatching { ... }.exceptionOrNull()` runs the seal and write and hands back any throwable
        //           instead of letting it escape; `Log.w` then writes that throwable with its cause.
        // Why:      An unexpected failure in the background must not lose later saves silently or crash the process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let failure: unknown = null;
        // try { /* seal and write */ } catch (error) { failure = error; }
        // if (failure !== null) console.warn("session save failed", failure);
        // ```
        /** Throwable raised while sealing or writing this capture, or null when it finished without one. */
        val failure: Throwable? = runCatching {
            /** Base64 sealed selection with its optional gain, or null when nothing is selected or sealing failed. */
            var sealedEncoded: String? = null
            /**
             * What: `val needsSeal: Boolean` checks whether this capture names a track whose selection must be
             * sealed into the stored record.
             * Why: A session with no selection saves no seal and keeps the stored record untouched unless asked.
             *
             * In TS you'd write (pseudocode):
             * ```ts
             * const needsSeal = capture.session.selected !== null || capture.session.selectedDisplay !== null;
             * ```
             */
            val needsSeal: Boolean = capture.session.selected != null || capture.session.selectedDisplay != null
            if (needsSeal) {
                /** Plain text of the selected URI, display path, and known gain, the gain inside the seal only. */
                val payload: String = selectionPayload(
                    selected = capture.session.selected,
                    selectedDisplay = capture.session.selectedDisplay,
                    selectedGain = capture.session.selectedGain,
                )
                /** Sealed bytes from the cache actor, or null when no unlocked generation can seal them. */
                val sealedBytes: ByteArray? = sealBytes(capture.context, payload.toByteArray(Charsets.UTF_8))
                if (sealedBytes != null) {
                    sealedEncoded = android.util.Base64.encodeToString(sealedBytes, android.util.Base64.NO_WRAP)
                    cachedSealedSelection = SealedSelection(payload = payload, sealedText = sealedEncoded)
                }
            }
            saveLock.lock()
            try {
                if (capture.sequence != latestSaveSequence) {
                    return@runCatching
                }
                writeSession(
                    context = capture.context,
                    session = capture.session,
                    keepLockedSelection = capture.keepLockedSelection,
                    sealedEncoded = sealedEncoded,
                )
            } finally {
                saveLock.unlock()
            }
        }.exceptionOrNull()
        if (failure != null) {
            Log.w(LOG_TAG, "session save failed", failure)
        }
    }

    // What:     `private fun writeSession(context, session, keepLockedSelection, sealedEncoded)` writes
    //           the captured values to the preference file with `apply()`.
    // Why:      `apply()` updates the in-memory map at once and lets Android finish the disk write before a lifecycle
    //           transition completes, so no calling thread waits for the disk; caller holds `saveLock`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function writeSession(context, session, keepLockedSelection, sealedEncoded): void {
    //   const keepStored = sealedEncoded === null && keepLockedSelection
    //     && session.selected === null && session.selectedDisplay === null
    //     && prefs(context).contains(KEY);
    //   prefs(context).edit { /* session keys only */ }.apply();
    // }
    // ```
    /** Writes one session's preference keys with `apply()`; caller holds `saveLock`. */
    private fun writeSession(
        context: Context,
        session: Session,
        keepLockedSelection: Boolean,
        sealedEncoded: String?,
    ) {
        // What:     `val keepStored: Boolean` keeps the stored sealed selection and its saved position only when
        //           this save names no track and a locked cache could not open the saved selection.
        // Why:      A save of plain values after a locked load must not overwrite the stored track and its second;
        //           a track that could not be sealed must not bring back an older stored track instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keepStored = sealedEncoded === null && keepLockedSelection
        //   && session.selected === null && session.selectedDisplay === null
        //   && prefs.contains("selected_sealed");
        // ```
        // What:     `val hasStoredSelection: Boolean` checks whether the preferences hold a sealed selection record.
        // Why:      the stored record must stay untouched when this save keeps an unresolved stored selection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasStoredSelection = prefs.contains("selected_sealed");
        // ```
        /** Whether the store holds a stored selection record to keep. */
        val hasStoredSelection: Boolean = prefs(context).contains(KEY_SELECTED_SEALED)
        /** Whether the store holds a selection this save must leave in place. */
        val keepStored: Boolean = sealedEncoded == null &&
            keepLockedSelection &&
            session.selected == null &&
            session.selectedDisplay == null &&
            hasStoredSelection
        // The mirror keys stay untouched by this editor: settings writes keep them in both files and a session
        // save must not copy an older settings value over a newer one.
        prefs(context).edit {
            if (sealedEncoded != null) {
                putString(KEY_SELECTED_SEALED, sealedEncoded)
            } else if (!keepStored) {
                remove(KEY_SELECTED_SEALED)
            }
            if (!keepStored) {
                putLong(KEY_POSITION, positionBits(session.positionSecs))
                // The library and time belong to the track and position, so they are kept or replaced with them.
                putString(KEY_PLACE_LIBRARY, session.placeLibrary)
                // What:     `val x = session.a` copies a nullable field, so the compiler knows it cannot change.
                // Why:      `putLong` takes no null; a save without a time removes the key.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (writtenAt === null) storage.remove(KEY); else storage.setLong(KEY, writtenAt);
                // ```
                /** Time of the place being saved, or null. */
                val writtenAt: Long? = session.placeWrittenAtNanos
                if (writtenAt == null) {
                    remove(KEY_PLACE_WRITTEN_AT)
                } else {
                    putLong(KEY_PLACE_WRITTEN_AT, writtenAt)
                }
            }
            putString(KEY_PLAYBACK_MODE, playbackModeStoredName(session.playbackMode))
        }
    }

    // What:     `internal fun awaitPendingSaves(limitMs: Long = ...): Boolean` waits for the writer to finish the
    //           newest capture and any capture still being written.
    // Why:      Host tests need a bounded wait for the background write before they read the preference file;
    //           production code never waits on the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function awaitPendingSaves(limitMs = 1000): boolean { /* wait until pendingSave is null and no write runs */ }
    // ```
    /**
     * Waits up to [limitMs] for the background writer to finish every captured save, returning whether it did.
     *
     * @param limitMs longest wall-clock wait in milliseconds
     */
    internal fun awaitPendingSaves(limitMs: Long = 1_000L): Boolean {
        /** Wall-clock deadline in monotonic nanoseconds after which the wait gives up. */
        val deadline: Long = System.nanoTime() + limitMs * 1_000_000L
        saveLock.lock()
        try {
            while (pendingSave != null || writeInFlight) {
                /** Remaining wait in nanoseconds before the deadline passes. */
                val remainingNs: Long = deadline - System.nanoTime()
                if (remainingNs <= 0L) {
                    return false
                }
                saveAwait.awaitNanos(remainingNs)
            }
            return true
        } finally {
            saveLock.unlock()
        }
    }

    // What:     `fun startReading(context: Context)` opens the session and settings files, which Android then reads
    //           on its own thread.
    // Why:      The process start needs saved values early and has other work to do while the files are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function startReading(): void { void storage.readAll(); }
    // ```
    /** Starts reading the saved session and settings values without waiting for them. */
    fun startReading(context: Context) {
        prefs(context)
        settingsPrefs(context)
    }

    // What:     `fun warmUp(context: Context)` reads the session and settings files in full.
    // Why:      The first-run decision and the restore read them on the main thread; reading them first on a worker
    //           thread leaves them in memory, so those reads do not touch the disk (StrictMode flagged 529 ms there).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function warmUp(): void { storage.readAll(); }
    // ```
    /** Reads every saved session value, off the main thread, so a later read on the main thread finds it in memory. */
    fun warmUp(context: Context) {
        Log.i(LOG_TAG, "warm-up read ${prefs(context).all.size} saved values")
        audioAccessRequestedCache = prefs(context).getBoolean(KEY_AUDIO_ACCESS_REQUESTED, false)
        // The player host reads both templates on its first frame; checking a saved template parses and evaluates it
        // (StrictMode flagged 435 ms on the main thread), so the check runs here once and the host finds the answer.
        TemplateKind.entries.forEach { kind -> loadTemplate(context, kind) }
    }

    /** The template text of each kind as last read or written here, so the main thread never checks one again. */
    private val templateCache: ConcurrentHashMap<TemplateKind, String> = ConcurrentHashMap()

    /** The music-access request flag as last read or written here; the first-run decision asks on every frame. */
    @Volatile
    private var audioAccessRequestedCache: Boolean? = null

    // What:     `fun loadAudioAccessRequested(context: Context): Boolean` reads the request flag.
    // Why:      The first-run decision reads it on every composition, and a missing flag means no request was made yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadAudioAccessRequested(context: Context): boolean { return storage.getBoolean(KEY, false); }
    // ```
    /** Returns whether this app has already asked Android for music access, or false when nothing was saved. */
    fun loadAudioAccessRequested(context: Context): Boolean {
        /** The flag as it was last read or written in this process, or null before the first of either. */
        val known: Boolean? = audioAccessRequestedCache
        if (known != null) {
            return known
        }
        /** The flag read from the preference file. */
        val stored: Boolean = prefs(context).getBoolean(KEY_AUDIO_ACCESS_REQUESTED, false)
        audioAccessRequestedCache = stored
        return stored
    }

    // What:     `fun saveAudioAccessRequested(context: Context, requested: Boolean)` writes the request flag.
    // Why:      The flag is written before the permission prompt opens, so a process death during the prompt still
    //           leaves the request on record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveAudioAccessRequested(context: Context, requested: boolean): void { storage.setBoolean(KEY,
    //           requested); }
    // ```
    /** Records whether this app has asked Android for music access. */
    fun saveAudioAccessRequested(context: Context, requested: Boolean) {
        audioAccessRequestedCache = requested
        prefs(context).edit {
            putBoolean(KEY_AUDIO_ACCESS_REQUESTED, requested)
        }
    }

    // What:     `fun loadTextSizes(context): TextSizes` reads the four text sizes from the settings file.
    // Why:      A missing key is today's default and logs nothing; a corrupt or out-of-range value falls back to the
    //           default of that text alone, with a warning naming the key and the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadTextSizes(context: Context): TextSizes { /* each key through storedTextSizeOr */ }
    // ```
    /** Returns the four saved text sizes, each falling back to its default when absent or unreadable. */
    fun loadTextSizes(context: Context): TextSizes {
        /** Settings file the four keys live in. */
        val values: Map<String, *> = settingsPrefs(context).all
        /** The resolved size of each element, in page row order. */
        val resolved: Map<TextSizeElement, Int> = TextSizeElement.entries.associateWith { element ->
            /** Raw stored value of this key, or null when absent. */
            val raw: Any? = values[element.key]
            if (!storedTextSizeIsReadable(raw)) {
                Log.w(
                    LOG_TAG,
                    "stored text size is unreadable; using ${element.defaultSp} key=${element.key} value=$raw",
                )
            }
            storedTextSizeOr(element = element, raw = raw)
        }
        return TextSizes(
            paneTitleSp = resolved.getValue(TextSizeElement.PANE_TITLE),
            groupHeadingSp = resolved.getValue(TextSizeElement.GROUP_HEADING),
            folderNameSp = resolved.getValue(TextSizeElement.FOLDER_NAME),
            trackTitleSp = resolved.getValue(TextSizeElement.TRACK_TITLE),
        )
    }

    // What:     `fun saveTextSizes(context, sizes)` writes all four sizes whole.
    // Why:      Saving a size reads and writes the four flat keys together, so the settings file and its session
    //           mirror carry one complete setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveTextSizes(context: Context, sizes: TextSizes): void {
    //   saveSetting(context, (editor) => {
    //     for (const e of TextSizeElement.values) editor.putInt(e.key, sizes.get(e));
    //   });
    // }
    // ```
    /** Persists the four text sizes under their shared keys, each held inside the limits. */
    fun saveTextSizes(context: Context, sizes: TextSizes) {
        saveSetting(context) {
            for (element in TextSizeElement.entries) {
                putInt(element.key, sizes.get(element).coerceIn(MIN_TEXT_SIZE_SP, MAX_TEXT_SIZE_SP))
            }
        }
    }

    /** An absent preference keeps following the system theme. */
    fun loadInvertTheme(context: Context): Boolean =
        storedBoolean(settingsPrefs(context), KEY_INVERT_THEME, defaultInvertTheme())

    /** Write the appearance preference in the settings file and the released session key. */
    fun saveInvertTheme(context: Context, enabled: Boolean) {
        saveSetting(context) { putBoolean(KEY_INVERT_THEME, enabled) }
    }

    // What:     `fun loadAutoPlayOnSelect(context: Context): Boolean` reads the Auto-play on select setting.
    // Why:      The host reads it when it first composes, and a missing key means on (D133). `warmUp` has already
    //           loaded the preference file, so the read is from memory and needs no cache of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadAutoPlayOnSelect(context: Context): boolean { return storage.getBoolean(KEY, true); }
    // ```
    /** Returns whether selecting a track also starts it, or true when nothing was saved. */
    fun loadAutoPlayOnSelect(context: Context): Boolean =
        storedBoolean(settingsPrefs(context), KEY_AUTO_PLAY_ON_SELECT, defaultAutoPlayOnSelect())

    // What:     `fun saveAutoPlayOnSelect(context: Context, enabled: Boolean)` writes the setting.
    // Why:      The Settings switch calls this on every toggle, so the choice survives a restart; it sits outside
    //           `Session`, so the controller's session saves cannot overwrite it with an older value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveAutoPlayOnSelect(context: Context, enabled: boolean): void { storage.setBoolean(KEY, enabled); }
    // ```
    /** Persists the Auto-play on select setting under its own preference key. */
    fun saveAutoPlayOnSelect(context: Context, enabled: Boolean) {
        saveSetting(context) { putBoolean(KEY_AUTO_PLAY_ON_SELECT, enabled) }
    }

    // What:     `fun loadAppVolumePercent(context: Context): Int` reads the whole-percent app volume.
    // Why:      D194 defaults to 100%, and an unreadable kept value counts as 100% so the device still plays; a
    //           value over 100 counts as 100.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadAppVolumePercent(context: Context): number {
    //   const stored = preferences.all["app_volume_percent"];
    //   if (stored === undefined) return 100;
    //   if (typeof stored !== "number" || !Number.isInteger(stored) || stored < 0) return 100;
    //   return Math.min(100, stored);
    // }
    // ```
    /** Returns the kept app-volume percentage, or 100 when nothing readable was saved. */
    fun loadAppVolumePercent(context: Context): Int {
        /** Raw value the preference file holds under the key, or null when the key is absent. */
        val stored: Any? = settingsPrefs(context).all[KEY_APP_VOLUME_PERCENT]
        /** Whole percentage when the raw value is an integer, otherwise null. */
        val percent: Int? = stored as? Int
        if (stored != null && percent == null) {
            Log.w(LOG_TAG, "stored app volume is unreadable; using ${defaultAppVolumePercent()}%")
        }
        return resolveAppVolume(percent)
    }

    // What:     `fun saveAppVolumePercent(context: Context, percent: Int)` writes the slider's whole percentage.
    // Why:      the Settings drag calls it when the drag ends, and the value sits outside `Session` so a playback
    //           save cannot overwrite it with an older one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveAppVolumePercent(context: Context, percent: number): void {
    //   preferences.edit().putInt("app_volume_percent", Math.min(100, Math.max(0, percent))).apply();
    // }
    // ```
    /** Persists the app-volume [percent] under its own preference key. */
    fun saveAppVolumePercent(context: Context, percent: Int) {
        /** Percentage held inside both slider ends. */
        val held: Int = percent.coerceIn(0, defaultAppVolumePercent())
        saveSetting(context) { putInt(KEY_APP_VOLUME_PERCENT, held) }
    }

    // What:     `fun loadTrackLevelMemoryLimit(context, deviceMemoryMb)` reads the memory limit setting.
    // Why:      D144 stores a chosen whole-MB size in the settings preferences; a missing or unreadable value means
    //           Automatic, and a readable size above this device's memory is clamped to the device's own memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadMemoryLimit(context: Context, deviceMemoryMb: number): TrackLevelMemoryLimit {
    //   const raw = preferences.all["track_level_memory_limit"];
    //   if (typeof raw !== "number" || raw < 1) return Automatic;
    //   return Chosen(clamp(raw, deviceMemoryMb));
    // }
    // ```
    /** Returns the saved memory limit for track levels, or Automatic when the value is missing or unreadable. */
    fun loadTrackLevelMemoryLimit(context: Context, deviceMemoryMb: Int): TrackLevelMemoryLimit {
        /** Raw preference value, or null when absent. */
        val stored: Any? = settingsPrefs(context).all[KEY_TRACK_LEVEL_MEMORY_LIMIT]
        /** Whole megabytes when the raw value is an integer, otherwise null. */
        val megabytes: Int? = stored as? Int
        if (stored != null && megabytes == null) {
            Log.w(LOG_TAG, "stored memory limit is unreadable; using Automatic")
        }
        /** Shared rule result: null means Automatic, otherwise a clamped whole-MB limit. */
        val chosen: Int? = resolveMemoryLimit(megabytes, deviceMemoryMb)
        if (chosen == null) {
            return TrackLevelMemoryLimit.Automatic
        }
        return TrackLevelMemoryLimit.Chosen(megabytes = chosen)
    }

    // What:     `fun saveTrackLevelMemoryLimit(context, limit)` writes the memory limit setting.
    // Why:      The Settings control saves each choice; Automatic removes the key so a reset stores no size, and a
    //           chosen size survives a restart under its own key outside the session record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveMemoryLimit(context: Context, limit: TrackLevelMemoryLimit): void {
    //   if (limit.kind === "automatic") preferences.edit().remove(KEY).apply();
    //   else preferences.edit().putInt(KEY, limit.megabytes).apply();
    // }
    // ```
    /** Persists the memory limit for track levels, removing the key when the choice is Automatic. */
    fun saveTrackLevelMemoryLimit(context: Context, limit: TrackLevelMemoryLimit) {
        saveSetting(context) {
            when (limit) {
                TrackLevelMemoryLimit.Automatic -> remove(KEY_TRACK_LEVEL_MEMORY_LIMIT)
                is TrackLevelMemoryLimit.Chosen -> putInt(KEY_TRACK_LEVEL_MEMORY_LIMIT, limit.megabytes)
            }
        }
    }

    // What:     `fun loadNotificationAccessRequested(context: Context): Boolean` reads the notification ask flag.
    // Why:      The analysis asks for the notification permission once, so a missing flag means not asked yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadNotificationAccessRequested(context: Context): boolean { return storage.getBoolean(KEY, false); }
    // ```
    /** Returns whether this app has already shown the notification permission prompt, or false when unsaved. */
    fun loadNotificationAccessRequested(context: Context): Boolean =
        prefs(context).getBoolean(KEY_NOTIFICATION_ACCESS_REQUESTED, false)

    // What:     `fun saveNotificationAccessRequested(context: Context, requested: Boolean)` writes the ask flag.
    // Why:      The flag is written before the prompt opens, so a denial or a process death never asks again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveNotificationAccessRequested(context: Context, requested: boolean): void {
    //   storage.setBoolean(KEY, requested);
    // }
    // ```
    /** Records whether this app has shown the notification permission prompt. */
    fun saveNotificationAccessRequested(context: Context, requested: Boolean) {
        prefs(context).edit {
            putBoolean(KEY_NOTIFICATION_ACCESS_REQUESTED, requested)
        }
    }

    // What:     `fun loadReadOnlyFolderNoticeSituation(context, folderFingerprint)` reads a folder's remembered
    //           situation.
    // Why:      D147 posts once for a folder and a situation and keeps that across restarts; a missing key or an
    //           unknown stored name means nothing was posted for that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadReadOnlyFolderNoticeSituation(context, fingerprint): ReadOnlyFolderSituation | null {
    //   const stored = prefs(context).getString(KEY_PREFIX + fingerprint, null);
    //   return ReadOnlyFolderSituation.entries.find((entry) => entry.name === stored) ?? null;
    // }
    // ```
    /**
     * Returns the last posted read-only situation remembered for a folder fingerprint, or null when none is stored.
     *
     * @param context any context of this app
     * @param folderFingerprint SHA-256 fingerprint of the folder, never its readable path
     * @return the remembered situation, or null when absent or not a known situation name
     */
    fun loadReadOnlyFolderNoticeSituation(context: Context, folderFingerprint: String): ReadOnlyFolderSituation? {
        // What:     `val stored` reads the enum name under the fingerprint-prefixed key, or null when absent.
        // Why:      The value names only the situation; the key suffix is already a one-way digest of the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stored = prefs(context).getString(KEY_READ_ONLY_FOLDER_NOTICE_PREFIX + folderFingerprint, null);
        // ```
        /** Stored situation name, or null when this folder has no remembered post. */
        val stored: String? = prefs(context).getString(KEY_READ_ONLY_FOLDER_NOTICE_PREFIX + folderFingerprint, null)
        // What:     The tail expression finds the enum entry whose name equals [stored], or null when none matches.
        // Why:      An unknown stored name reads as no remembered situation instead of crashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ReadOnlyFolderSituation.entries.find((entry) => entry.name === stored) ?? null;
        // ```
        return ReadOnlyFolderSituation.entries.firstOrNull { situation -> situation.name == stored }
    }

    // What:     `fun saveReadOnlyFolderNoticeSituation(context, folderFingerprint, situation)` writes a folder's
    //           last posted situation.
    // Why:      D147 remembers a successful post across restarts; only the situation name is stored, never a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveReadOnlyFolderNoticeSituation(context, fingerprint, situation): void {
    //   prefs(context).edit { putString(KEY_PREFIX + fingerprint, situation.name); };
    // }
    // ```
    /**
     * Stores [situation] as the last posted read-only situation for a folder fingerprint.
     *
     * @param context any context of this app
     * @param folderFingerprint SHA-256 fingerprint of the folder, never its readable path
     * @param situation the situation that was just posted
     */
    fun saveReadOnlyFolderNoticeSituation(
        context: Context,
        folderFingerprint: String,
        situation: ReadOnlyFolderSituation,
    ) {
        prefs(context).edit {
            // What:     `putString(key, situation.name)` stores only the enum's name under the fingerprint key.
            // Why:      The next pass can compare the situation without any readable folder text in storage.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // prefs.putString(KEY_PREFIX + fingerprint, situation.name);
            // ```
            putString(KEY_READ_ONLY_FOLDER_NOTICE_PREFIX + folderFingerprint, situation.name)
        }
    }

    // What:     `fun clearReadOnlyFolderNoticeSituation(context, folderFingerprint)` forgets one folder's remembered
    //           read-only situation.
    // Why:      When a write works again the next failure must be told anew, so the remembered situation has to go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function clearReadOnlyFolderNoticeSituation(context, fingerprint): void {
    //   prefs(context).edit { remove(KEY_PREFIX + fingerprint); };
    // }
    // ```
    /**
     * Removes the remembered read-only situation for a folder fingerprint.
     *
     * @param context any context of this app
     * @param folderFingerprint SHA-256 fingerprint of the folder, never its readable path
     */
    fun clearReadOnlyFolderNoticeSituation(context: Context, folderFingerprint: String) {
        prefs(context).edit {
            // What:     `remove(key)` deletes only this folder's remembered situation key.
            // Why:      The next failed write of this folder posts its situation again after a working write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // prefs.remove(KEY_PREFIX + fingerprint);
            // ```
            remove(KEY_READ_ONLY_FOLDER_NOTICE_PREFIX + folderFingerprint)
        }
    }

    // What:     `fun loadTemplate(context: Context, kind: TemplateKind): String` reads one template's stored text.
    // Why:      The rows, the deck line, and Settings all read a template, and each gets only a text that applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function loadTemplate(context: Context, kind: TemplateKind): string { /* stored text, or the default */ }
    // ```
    /** Returns the stored text of one template, or its default when nothing valid is stored. */
    fun loadTemplate(context: Context, kind: TemplateKind): String {
        /** Text this kind answered before, which a read or a save in this process already settled. */
        val cached: String? = templateCache[kind]
        if (cached != null) {
            return cached
        }
        /** Text saved under this template's key, or null when nothing is saved. */
        val stored: String? = settingsPrefs(context).getString(templateKey(kind), null)
        /** Text the screens use: the stored text when it applies, otherwise the kind's default. */
        val text: String = templateOrDefault(stored = stored, kind = kind)
        if (stored != null && text != stored) {
            Log.w(LOG_TAG, "stored template did not apply, default used kind=${kind.name}")
        }
        templateCache[kind] = text
        return text
    }

    // What:     `fun saveTemplate(context: Context, kind: TemplateKind, text: String)` writes one template's text.
    // Why:      The editor calls this only for a draft that applies, so the store holds no refused template.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function saveTemplate(context: Context, kind: TemplateKind, text: string): void { /* one key per kind */ }
    // ```
    /** Persists the text of one template under its own preference key. */
    fun saveTemplate(context: Context, kind: TemplateKind, text: String) {
        templateCache[kind] = text
        /** Preference key holding this template kind. */
        val key: String = templateKey(kind)
        saveSetting(context) { putString(key, text) }
    }

    // What:     `internal fun templateOrDefault(stored: String?, kind: TemplateKind): String` picks the text to use.
    // Why:      A missing text or one that does not apply falls back to the default, so no screen receives a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function templateOrDefault(stored: string | null, kind: TemplateKind): string {
    //   return stored !== null && templateApplies(stored, kind) ? stored : kind.defaultTemplate;
    // }
    // ```
    /** Returns the stored text when it parses and applies to every validation track, or the default otherwise. */
    internal fun templateOrDefault(stored: String?, kind: TemplateKind): String {
        if (stored == null) {
            return kind.defaultTemplate
        }
        if (!templateApplies(text = stored, kind = kind)) {
            return kind.defaultTemplate
        }
        return stored
    }

    // What:     `internal fun templateApplies(text: String, kind: TemplateKind): Boolean` checks one template text.
    // Why:      The check is the editor's own rule, a text that parses and shows on every track, so a saved text
    //           can never be refused later on a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function templateApplies(text: string, kind: TemplateKind): boolean { /* parse, then every track shows */ }
    // ```
    /** Whether the text parses and shows on every validation track for the given template kind. */
    internal fun templateApplies(text: String, kind: TemplateKind): Boolean {
        /** Whether the template is the playing template with place and folder total. */
        val playing: Boolean = kind == TemplateKind.PLAYING_TRACK
        return TEMPLATE_VALIDATION_TRACKS.all { track ->
            evaluateTemplateText(
                template = text,
                fields = track.track,
                playing = playing,
                placeInFolder = track.placeInFolder,
                tracksInFolder = track.tracksInFolder,
            ) != null
        }
    }

    // What:     `private fun templateKey(kind: TemplateKind): String` names the preference key of one template.
    // Why:      Every template reads and writes through the same key rule, so the two directions cannot drift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const templateKey = (kind: TemplateKind): string => `template_${kind.name}`;
    // ```
    /** Returns the preference key that holds one template's text. */
    private fun templateKey(kind: TemplateKind): String = KEY_TEMPLATE_PREFIX + kind.name

    /** Writes one setting into the session file first and the settings file second, so a crash keeps the new value. */
    private fun saveSetting(context: Context, write: SharedPreferences.Editor.() -> Unit) {
        // Reconciliation runs before the first write, so the old session key cannot overwrite the new setting.
        /** Both preference files opened for this application process. */
        val files: OpenedSettingsFiles = settingsFiles(context)
        files.session.edit { write() }
        files.settings.edit { write() }
    }

    /** Reads one stored boolean, falling back on a missing or wrong-typed value. */
    private fun storedBoolean(preferences: SharedPreferences, key: String, default: Boolean): Boolean {
        /** Raw value the preference file holds, or null when absent. */
        val raw: Any? = preferences.all[key]
        if (raw == null) {
            return default
        }
        if (raw is Boolean) {
            return raw
        }
        Log.w(LOG_TAG, "stored switch is unreadable; using default key=$key")
        return default
    }

    /** Reads one stored string, falling back on a missing or wrong-typed value. */
    private fun storedString(preferences: SharedPreferences, key: String): String? {
        /** Raw value the preference file holds, or null when absent. */
        val raw: Any? = preferences.all[key]
        if (raw == null) {
            return null
        }
        if (raw is String) {
            return raw
        }
        Log.w(LOG_TAG, "stored text is unreadable; ignoring it key=$key")
        return null
    }

    /** Reads one stored long, falling back on a missing or wrong-typed value. */
    private fun storedLong(preferences: SharedPreferences, key: String): Long? {
        /** Raw value the preference file holds, or null when absent. */
        val raw: Any? = preferences.all[key]
        if (raw == null) {
            return null
        }
        if (raw is Long) {
            return raw
        }
        Log.w(LOG_TAG, "stored number is unreadable; ignoring it key=$key")
        return null
    }

    // What:     `private fun prefs(context: Context): SharedPreferences` returns the session file opened for this
    //           application process.
    // Why:      Every session read and write shares the one handle opened by the first process read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function prefs(context: Context): SharedPreferences { /* open private store once */ }
    // ```
    /** Returns the app-private session preference file after the one-time settings reconciliation. */
    private fun prefs(context: Context): SharedPreferences = settingsFiles(context).session

    // What:     `private fun settingsPrefs(context: Context): SharedPreferences` returns the settings file opened for
    //           this application process after reconciliation.
    // Why:      Every settings read and write goes through one place, so the update migration cannot be skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function settingsPrefs(context: Context): SharedPreferences { /* open settings file once */ }
    // ```
    /** Returns the app-private settings preference file after the one-time settings reconciliation. */
    private fun settingsPrefs(context: Context): SharedPreferences = settingsFiles(context).settings

    // What:     `private fun settingsFiles(context)` opens both preference files once per application process and
    //           reconciles them before returning.
    // Why:      One start opens each file once, and the session mirror must be settled before the first value is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function settingsFiles(context: Context): OpenedSettingsFiles {
    //   if (opened?.application === context.applicationContext) return opened;
    //   synchronized(lock, () => { /* open both files, reconcile, cache */ });
    // }
    // ```
    /** Opens both preference files for [context]'s application process and reconciles them once. */
    private fun settingsFiles(context: Context): OpenedSettingsFiles {
        /** Application context whose identity names this process. */
        val appContext: Context = context.applicationContext
        /** Handles already opened for this application context, or null before the first read. */
        val known: OpenedSettingsFiles? = openedSettingsFiles
        if (known != null && known.application === appContext) {
            return known
        }
        synchronized(settingsFilesLock) {
            /** Handles opened by another thread while this one waited for the lock, or null. */
            val lockedKnown: OpenedSettingsFiles? = openedSettingsFiles
            if (lockedKnown != null && lockedKnown.application === appContext) {
                return lockedKnown
            }
            /** Session preference file opened for this process. */
            val session: SharedPreferences =
                appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            /** Settings preference file opened for this process. */
            val settings: SharedPreferences =
                appContext.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE)
            reconcileSettingsFiles(session = session, settings = settings)
            /** Both files and their application identity kept for later calls. */
            val opened: OpenedSettingsFiles =
                OpenedSettingsFiles(application = appContext, session = session, settings = settings)
            openedSettingsFiles = opened
            return opened
        }
    }

    // What:     `private fun reconcileSettingsFiles(session, settings)` settles both preference files once per
    //           process.
    // Why:      An update, a restored backup, a main build without a mirror, a return to 0.2.1-alpha.6 and a crash
    //           between two writes all reach the same consistent state here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function reconcileSettingsFiles(session, settings) {
    //   if (!splitMigrated) migrateSplitFromSession(session, settings);
    //   if (!mirrorComplete) mirrorSettingsIntoSession(session, settings);
    //   else syncSettingsFromSession(session, settings);
    // }
    // ```
    /** Splits old settings if needed, then mirrors or syncs them once per process. */
    private fun reconcileSettingsFiles(session: SharedPreferences, settings: SharedPreferences) {
        if (!session.getBoolean(KEY_SETTINGS_SPLIT_MIGRATED, false)) {
            if (!migrateSplitFromSession(session = session, settings = settings)) {
                return
            }
        }
        if (!session.getBoolean(KEY_SETTINGS_MIRROR_COMPLETE, false)) {
            mirrorSettingsIntoSession(session = session, settings = settings)
            return
        }
        syncSettingsFromSession(session = session, settings = settings)
    }

    // What:     `private fun migrateSplitFromSession(session, settings): Boolean` copies settings keys out of the
    //           old session file and removes them once.
    // Why:      An update keeps every stored setting, and the split marker stops an old key being moved twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function migrateSplitFromSession(session, settings): boolean {
    //   const keys = [...session.keys()].filter(isSettingKey);
    //   copyMissing(settings, session, keys); remove(keys); set(KEY_SETTINGS_SPLIT_MIGRATED, true);
    //   return true;
    // }
    // ```
    /** Moves old settings keys from [session] into [settings] once, returning whether the move may continue. */
    private fun migrateSplitFromSession(session: SharedPreferences, settings: SharedPreferences): Boolean {
        /** All values as the old session file holds them. */
        val oldValues: Map<String, *> = session.all
        /** Old keys that belong to the settings file. */
        val settingKeys: List<String> = oldValues.keys.filter { key -> isSettingKey(key) }
        if (settingKeys.isEmpty()) {
            // A fresh install has nothing to move; mark the split done so mirrored keys written later stay.
            if (!session.edit().putBoolean(KEY_SETTINGS_SPLIT_MIGRATED, true).commit()) {
                Log.w(LOG_TAG, "could not record the settings split")
                return false
            }
            return true
        }
        /** Editor that writes the missing settings into their own file. */
        val settingsEditor: SharedPreferences.Editor = settings.edit()
        for (key in settingKeys) {
            if (settings.contains(key)) {
                continue
            }
            /** Old value copied under its own key. */
            val value: Any? = oldValues[key]
            putSettingValue(editor = settingsEditor, key = key, value = value)
        }
        // What:     `if (!settingsEditor.commit()) { ... return }` writes the new file before the old keys go.
        // Why:      A crash or failed write must leave the old values in place for the next launch to retry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!settingsEditor.commit()) return;
        // ```
        if (!settingsEditor.commit()) {
            Log.w(LOG_TAG, "could not write the settings file after the split")
            return false
        }
        /** Editor that removes the moved keys from the session file and records the move. */
        val oldEditor: SharedPreferences.Editor = session.edit()
        for (key in settingKeys) {
            oldEditor.remove(key)
        }
        oldEditor.putBoolean(KEY_SETTINGS_SPLIT_MIGRATED, true)
        if (!oldEditor.commit()) {
            Log.w(LOG_TAG, "could not finish moving the settings out of the session file")
        }
        return true
    }

    // What:     `private fun mirrorSettingsIntoSession(session, settings)` writes the settings file's exact setting
    //           keys into the session file and marks the mirror complete.
    // Why:      A restored backup or a main build with no mirror supplies settings and takes nothing back from
    //           session, while 0.2.1-alpha.6 can still read them from the session file it uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function mirrorSettingsIntoSession(session, settings) {
    //   copySettingKeys(session, settings); session.set(KEY_SETTINGS_MIRROR_COMPLETE, true);
    // }
    // ```
    /** Copies the settings file's setting keys exactly into [session] and marks the mirror complete. */
    private fun mirrorSettingsIntoSession(session: SharedPreferences, settings: SharedPreferences) {
        /** All values as the session file holds them before mirroring. */
        val sessionValues: Map<String, *> = session.all
        /** All values as the settings file holds them. */
        val settingsValues: Map<String, *> = settings.all
        /** Editor updating the session file's setting keys to match settings. */
        val editor: SharedPreferences.Editor = session.edit()
        for (key in sessionValues.keys) {
            if (isSettingKey(key) && !settingsValues.containsKey(key)) {
                editor.remove(key)
            }
        }
        for ((key, value) in settingsValues) {
            // Only a setting key whose session value differs needs copying.
            /** Whether session lacks this key or holds another value. */
            val differs: Boolean = !sessionValues.containsKey(key) || sessionValues[key] != value
            if (isSettingKey(key) && differs) {
                putSettingValue(editor = editor, key = key, value = value)
            }
        }
        editor.putBoolean(KEY_SETTINGS_MIRROR_COMPLETE, true)
        if (!editor.commit()) {
            Log.w(LOG_TAG, "could not write the settings mirror into the session file")
        }
    }

    // What:     `private fun syncSettingsFromSession(session, settings)` makes the settings file match the session
    //           file wherever the two differ, a missing key included.
    // Why:      A setting changed in 0.2.1-alpha.6 wins once the mirror was complete, and a write that died after
    //           the session file but before settings keeps the new choice at the next start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function syncSettingsFromSession(session, settings) {
    //   for each setting key: settings[key] = session[key]; // remove when session lacks it
    // }
    // ```
    /** Copies every differing setting key of [session] into [settings], removing keys session lacks. */
    private fun syncSettingsFromSession(session: SharedPreferences, settings: SharedPreferences) {
        /** All values as the session file holds them. */
        val sessionValues: Map<String, *> = session.all
        /** All values as the settings file holds them. */
        val settingsValues: Map<String, *> = settings.all
        /** Editor that updates only differing settings. */
        val editor: SharedPreferences.Editor = settings.edit()
        /** Whether any setting key differed and needs committing. */
        var changed: Boolean = false
        for (key in settingsValues.keys) {
            if (isSettingKey(key) && !sessionValues.containsKey(key)) {
                editor.remove(key)
                changed = true
            }
        }
        for ((key, value) in sessionValues) {
            // Only a setting key absent from settings or holding another value needs copying.
            /** Whether settings lacks this key or holds another value. */
            val differs: Boolean = !settingsValues.containsKey(key) || settingsValues[key] != value
            if (isSettingKey(key) && differs) {
                putSettingValue(editor = editor, key = key, value = value)
                changed = true
            }
        }
        if (changed && !editor.commit()) {
            Log.w(LOG_TAG, "could not sync the settings file from the session file")
        }
    }

    // What:     `private fun putSettingValue(editor, key, value)` puts one stored scalar under [key].
    // Why:      The move and mirror both copy stored values without changing their type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function putSettingValue(editor, key, value) { /* type switch */ }
    // ```
    /** Copies one stored preference [value] under [key], logging an unsupported type and leaving it out. */
    private fun putSettingValue(editor: SharedPreferences.Editor, key: String, value: Any?) {
        when (value) {
            is Boolean -> editor.putBoolean(key, value)
            is Int -> editor.putInt(key, value)
            is Long -> editor.putLong(key, value)
            is Float -> editor.putFloat(key, value)
            is String -> editor.putString(key, value)
            else -> Log.w(LOG_TAG, "settings value of unknown type left out key=$key")
        }
    }

    // What:     `private fun isSettingKey(key: String): Boolean` recognizes every key that moves to the settings file.
    // Why:      One list keeps the move and the settings file's own keys in agreement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function isSettingKey(key: string): boolean {
    //   const exact = ["auto_play_on_select", "app_volume_percent", "invert_theme", "track_level_memory_limit"];
    //   return key.startsWith("template_") || exact.includes(key);
    // }
    // ```
    /** Whether [key] is a settings key that must move out of the session preference file. */
    private fun isSettingKey(key: String): Boolean =
        key.startsWith(KEY_TEMPLATE_PREFIX) ||
            KEY_TEXT_SIZES.contains(key) ||
            key == KEY_AUTO_PLAY_ON_SELECT ||
            key == KEY_APP_VOLUME_PERCENT ||
            key == KEY_INVERT_THEME ||
            key == KEY_TRACK_LEVEL_MEMORY_LIMIT
}
