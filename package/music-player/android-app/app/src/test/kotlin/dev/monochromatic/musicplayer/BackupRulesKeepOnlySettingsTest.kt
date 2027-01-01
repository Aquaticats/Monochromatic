// Reads the app's backup and device-transfer rules as Android applies them and checks them against every
// file and preference the player writes. Only the settings preference file may survive; the opened folder,
// the saved song and its place, the ledger, caches and the session preference file must not.

// What:     `package dev.monochromatic.musicplayer` places this test beside the stores it drives.
// Why:      `SessionStore`, `LibraryRoot` and `SweepLookStore` are internal to this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `android.content.Context` gives the test the app's preference files and storage folders.
// Why:      The stores open their files through this context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `android.content.res.XmlResourceParser` walks a compiled XML resource one event at a time.
// Why:      The backup rules under test are the compiled resources the app ships.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: XML resource pull parser.
// ```
import android.content.res.XmlResourceParser

// What:     `android.net.Uri` parses the invented folder address the folder store remembers.
// Why:      `LibraryRoot.save` takes a `Uri`, not a string.
//
// In TS you'd write (pseudocode):
// ```ts
// const uri = new URL("content://invented/tree");
// ```
import android.net.Uri

// What:     `ApplicationProvider` hands the test Robolectric's application context.
// Why:      The app stores use the real Android preference and file directories through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `MediaStoreMark` is the pair of index values the sweep look store records.
// Why:      Writing a real sweep look makes sure its preference file is part of the checked data.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `PlaybackMode` is the saved playback mode value.
// Why:      A saved session carries one mode beside its track and place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.queue.playbackModeStoredName

// What:     `ReadOnlyFolderSituation` names the remembered read-only folder notice value.
// Why:      The test saves one notice so the session preference file holds every kind of state it stores.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation

// What:     `Session` is the immutable saved playback session value.
// Why:      Saving one makes the sealed track, position, place and mode land in the session preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `TemplateKind` names the two stored templates.
// Why:      Both template texts must come along to a new phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateKind } from "./core/TrackTemplate";
// ```
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `TrackLevelMemoryLimit` is the saved memory limit value.
// Why:      A chosen limit must survive the split from the session preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `java.io.File` names the storage paths and preference files the test inspects.
// Why:      The rules match files by their relative path under each Android storage domain.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File

// What:     `DocumentBuilderFactory` parses the SharedPreferences XML files the app wrote.
// Why:      The test reads their keys and values to see what a new phone receives.
//
// In TS you'd write (pseudocode):
// ```ts
// const parser = new DOMParser();
// ```
import javax.xml.parsers.DocumentBuilderFactory

// What:     `org.w3c.dom.Element` is one element of a parsed preference file.
// Why:      Each inner element is one stored preference entry.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: the DOM's Element type.
// ```
import org.w3c.dom.Element

// What:     `org.junit.Assert` holds the assertions the test makes.
// Why:      The output names the setting or storage path that disagreed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue

// What:     `org.junit.Before` marks the method that runs before each case.
// Why:      Each case starts from empty app storage.
//
// In TS you'd write (pseudocode):
// ```ts
// beforeEach(clearStorage);
// ```
import org.junit.Before

// What:     `org.junit.Test` marks a test method.
// Why:      JUnit runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `org.junit.runner.RunWith` attaches a runner to the class.
// Why:      The test reads compiled Android resources and SharedPreferences files.
//
// In TS you'd write (pseudocode):
// ```ts
// // test runner annotation
// ```
import org.junit.runner.RunWith

// What:     `org.robolectric.RobolectricTestRunner` supplies Android's framework on the host JVM.
// Why:      Resources, SharedPreferences and the app storage directories exist only there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `XmlPullParser` holds the event constants the resource reader compares.
// Why:      START_TAG and END_DOCUMENT name the parser events the rule walk reads.
//
// In TS you'd write (pseudocode):
// ```ts
// // XML pull parser event constants.
// ```
import org.xmlpull.v1.XmlPullParser

/** Preference file holding the playback session and other per-installation state. */
private const val SESSION_PREFS: String = "session"

/** Preference file holding the settings that travel to a new phone. */
private const val SETTINGS_PREFS: String = "settings"

/** Preference file holding the opened folder and its remembered names. */
private const val LIBRARY_ROOT_PREFS: String = "library_root"

/** Preference file holding the last complete media-index look. */
private const val SWEEP_LOOK_PREFS: String = "sweep_look"

/** Preference file holding the last notification question's measured total. */
private const val NOTIFICATION_QUESTION_PREFS: String = "notification-question"

/** All preference files the app opens, so each case clears every one. */
private val ALL_PREFS: List<String> = listOf(
    SESSION_PREFS,
    SETTINGS_PREFS,
    LIBRARY_ROOT_PREFS,
    SWEEP_LOOK_PREFS,
    NOTIFICATION_QUESTION_PREFS,
)

/** Invented folder address the folder store remembers. */
private const val INVENTED_FOLDER_URI: String = "content://invented.tree/tree/primary%3AInventedMusic"

/** Invented folder name the folder store remembers beside its address. */
private const val INVENTED_FOLDER_NAME: String = "Invented Album"

/** Invented track URI the sealed selection saves. */
private const val INVENTED_TRACK_URI: String = "content://invented.tree/document/primary%3AInventedMusic%2Ftrack-1.flac"

/** Invented track display path saved beside its URI. */
private const val INVENTED_TRACK_DISPLAY: String = "Invented Album/track-1.flac"

/** Invented library mark saved with the track's place. */
private const val INVENTED_LIBRARY_MARK: String = "invented-library-mark"

/** Invented folder fingerprint used for a remembered read-only notice. */
private const val INVENTED_FOLDER_FINGERPRINT: String = "invented-folder-fingerprint"

/** Track rows template text that applies to every track. */
private const val STORED_TRACK_ROWS_TEMPLATE: String = "\$mi(title)\$ by \$mi(folder)\$"

/** Playing track template text that applies to every track. */
private const val STORED_PLAYING_TEMPLATE: String = "\$mi(track)\$ of \$mi(total)\$"

/** Old track rows template text used only by the update migration case. */
private const val OLD_TRACK_ROWS_TEMPLATE: String = "\$mi(ext)\$"

/** Old playing track template text used only by the update migration case. */
private const val OLD_PLAYING_TEMPLATE: String = "\$mi(track)\$ of \$mi(total)\$ in \$mi(folder)\$"

/** Settings keys expected in the restored preference file. */
private val EXPECTED_SETTING_KEYS: Set<String> = setOf(
    "template_TRACK_ROWS",
    "template_PLAYING_TRACK",
    "auto_play_on_select",
    "app_volume_percent",
    "invert_theme",
    "track_level_memory_limit",
)

// What:     `StoredEntry` names one file under one Android backup domain.
// Why:      Backup rules select files by domain and relative path, never by their content.
//
// In TS you'd write (pseudocode):
// ```ts
// type StoredEntry = { domain: string; path: string };
// ```
/** One stored file whose domain and path the backup rules are applied to. */
private data class StoredEntry(
    /** Android backup domain name: file, sharedpref, database, cache or no_backup. */
    val domain: String,
    /** Path relative to that domain's folder, with forward slashes. */
    val path: String,
)

// What:     `BackupRule` is one `<include>` or `<exclude>` element.
// Why:      Each rule names one domain and one path or folder.
//
// In TS you'd write (pseudocode):
// ```ts
// type BackupRule = { domain: string; path: string };
// ```
/** One include or exclude rule from the backup XML resources. */
private data class BackupRule(
    /** Domain attribute: file, sharedpref, database or external. */
    val domain: String,
    /** Path attribute relative to the domain's folder. */
    val path: String,
)

// What:     `RuleSection` holds the includes and excludes of one backup mode.
// Why:      Android backs up everything by default when a section has no includes, and only includes when it has some.
//
// In TS you'd write (pseudocode):
// ```ts
// type RuleSection = { includes: BackupRule[]; excludes: BackupRule[] };
// ```
/** One mode's include and exclude rules. */
private class RuleSection {
    /** Every `<include>` rule in this section. */
    val includes: MutableList<BackupRule> = mutableListOf()

    /** Every `<exclude>` rule in this section. */
    val excludes: MutableList<BackupRule> = mutableListOf()
}

// What:     `BackupRulesKeepOnlySettingsTest` pins what Auto Backup and device transfer carry.
// Why:      A listener moving to a new phone expects the settings and no old folder, song or place.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("backup rules", () => { /* cases below */ });
// ```
/** Checks the backup rules against the files the app writes and checks the update keeps every setting. */
@RunWith(RobolectricTestRunner::class)
class BackupRulesKeepOnlySettingsTest {
    /** Robolectric application context whose storage the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from empty app storage and no pending preference writes. */
    @Before
    fun emptyAppStorage() {
        for (name in ALL_PREFS) {
            context.getSharedPreferences(name, Context.MODE_PRIVATE).edit().clear().commit()
        }
        /** App data folder Robolectric gave this case. */
        val dataDir = File(context.applicationInfo.dataDir)
        /** Shared preference files left by an earlier case. */
        val prefsDir = File(dataDir, "shared_prefs")
        prefsDir.listFiles()?.forEach { file -> if (file.isFile) file.delete() }
        for (folderName in listOf("files", "cache", "no_backup", "databases", "code_cache")) {
            /** One storage folder the app writes into. */
            val folder = File(dataDir, folderName)
            folder.listFiles()?.forEach { child -> child.deleteRecursively() }
            folder.mkdirs()
        }
        context.filesDir.mkdirs()
        context.cacheDir.mkdirs()
        context.noBackupFilesDir.mkdirs()
    }

    /** Every saved setting reaches a new phone and nothing else does, in every transfer mode. */
    @Test
    fun backupAndDeviceTransferCarryOnlyTheSettingsPreferenceFile() {
        populateAllAppStorage()
        /** Every file the app wrote, grouped by the Android backup domain it sits in. */
        val entries: List<StoredEntry> = storedEntries()
        /** Every backup or transfer mode with its parsed rules. */
        val modes: Map<String, RuleSection> = rulesByMode()
        for ((mode, rules) in modes) {
            /** Files this mode would copy to the new phone. */
            val copied: Set<String> = entries
                .filter { entry -> isBackedUp(entry = entry, section = rules) }
                .map { entry -> "${entry.domain}/${entry.path}" }
                .toSet()
            assertEquals(
                "$mode must copy only the settings preference file",
                setOf("sharedpref/$SETTINGS_PREFS.xml"),
                copied,
            )
        }
        assertTrue(
            "the session preference file was written",
            entries.any { entry -> entry.domain == "sharedpref" && entry.path == "$SESSION_PREFS.xml" },
        )
        assertTrue(
            "the settings preference file was written",
            entries.any { entry -> entry.domain == "sharedpref" && entry.path == "$SETTINGS_PREFS.xml" },
        )
        assertTrue(
            "a file was written under files",
            entries.any { entry -> entry.domain == "file" && entry.path == "peak-cache/secret.sealed" },
        )
        /** Settings preference file a new phone receives from the backup or transfer. */
        val settingsFile = File(File(File(context.applicationInfo.dataDir), "shared_prefs"), "$SETTINGS_PREFS.xml")
        /** Keys and values the restored settings file holds. */
        val values: Map<String, String> = preferenceValues(settingsFile)
        assertEquals("the restored file holds every saved setting and nothing else", EXPECTED_SETTING_KEYS, values.keys)
        assertEquals(STORED_TRACK_ROWS_TEMPLATE, values["template_TRACK_ROWS"])
        assertEquals(STORED_PLAYING_TEMPLATE, values["template_PLAYING_TRACK"])
        assertEquals("false", values["auto_play_on_select"])
        assertEquals("40", values["app_volume_percent"])
        assertEquals("true", values["invert_theme"])
        assertEquals("64", values["track_level_memory_limit"])
    }

    /** An update from today's version moves every setting to the new file and keeps the session apart. */
    @Test
    fun splittingSettingsFromTheSessionPreferenceFileKeepsEveryStoredValue() {
        /** Session preference file as today's version writes it: settings and session together. */
        val oldPrefs = context.getSharedPreferences(SESSION_PREFS, Context.MODE_PRIVATE)
        oldPrefs.edit()
            .putString("template_TRACK_ROWS", OLD_TRACK_ROWS_TEMPLATE)
            .putString("template_PLAYING_TRACK", OLD_PLAYING_TEMPLATE)
            .putBoolean("auto_play_on_select", false)
            .putInt("app_volume_percent", 40)
            .putBoolean("invert_theme", true)
            .putInt("track_level_memory_limit", 64)
            .putLong("position_bits", 12.5.toRawBits())
            .putString("playback_mode", playbackModeStoredName(PlaybackMode.SHUFFLE_ALL))
            .putString("place_library", INVENTED_LIBRARY_MARK)
            .putLong("place_written_at", 42L)
            .putBoolean("audio_access_requested", true)
            .putString("read_only_folder_notice_$INVENTED_FOLDER_FINGERPRINT", ReadOnlyFolderSituation.FULL_DRIVE.name)
            .commit()
        // A new process starts with an empty template cache and an unread permission flag; the update runs before
        // any setting was read in this case.
        clearSessionCaches()
        assertFalse(
            "the settings file does not exist before the update reads a setting",
            File(File(File(context.applicationInfo.dataDir), "shared_prefs"), "$SETTINGS_PREFS.xml").isFile,
        )
        /** First setting read after the update triggers the one-way move into the settings file. */
        val autoPlay: Boolean = SessionStore.loadAutoPlayOnSelect(context)
        assertFalse("the saved Auto-play on select value is kept", autoPlay)
        assertEquals(
            "the saved track rows template is kept",
            OLD_TRACK_ROWS_TEMPLATE,
            SessionStore.loadTemplate(context, TemplateKind.TRACK_ROWS),
        )
        assertEquals(
            "the saved playing template is kept",
            OLD_PLAYING_TEMPLATE,
            SessionStore.loadTemplate(context, TemplateKind.PLAYING_TRACK),
        )
        assertEquals("the saved volume is kept", 40, SessionStore.loadAppVolumePercent(context))
        assertTrue("the saved inverted theme is kept", SessionStore.loadInvertTheme(context))
        assertEquals(
            "the saved memory limit is kept",
            TrackLevelMemoryLimit.Chosen(megabytes = 64),
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
        assertTrue(
            "the music access request flag stays in the session file",
            SessionStore.loadAudioAccessRequested(context),
        )
        assertEquals(
            "the read-only folder notice stays in the session file",
            ReadOnlyFolderSituation.FULL_DRIVE,
            SessionStore.loadReadOnlyFolderNoticeSituation(context, INVENTED_FOLDER_FINGERPRINT),
        )
        /** Saved session read back after the settings moved out of its file. */
        val session: Session = SessionStore.read(context).session
        assertEquals("the saved position is kept", 12.5, session.positionSecs, 0.0)
        assertEquals("the saved playback mode is kept", PlaybackMode.SHUFFLE_ALL, session.playbackMode)
        assertEquals("the saved library mark is kept", INVENTED_LIBRARY_MARK, session.placeLibrary)
        assertEquals("the saved place time is kept", 42L, session.placeWrittenAtNanos)
        /** New settings preference file the update creates. */
        val newPrefs = context.getSharedPreferences(SETTINGS_PREFS, Context.MODE_PRIVATE)
        assertEquals(OLD_TRACK_ROWS_TEMPLATE, newPrefs.getString("template_TRACK_ROWS", null))
        assertEquals(OLD_PLAYING_TEMPLATE, newPrefs.getString("template_PLAYING_TRACK", null))
        assertEquals(false, newPrefs.getBoolean("auto_play_on_select", true))
        assertEquals(40, newPrefs.getInt("app_volume_percent", 100))
        assertEquals(true, newPrefs.getBoolean("invert_theme", false))
        assertEquals(64, newPrefs.getInt("track_level_memory_limit", 0))
        for (key in EXPECTED_SETTING_KEYS) {
            assertTrue("the session file mirrors $key for 0.2.1-alpha.6", oldPrefs.contains(key))
            assertEquals("the session mirror equals the settings file for $key", newPrefs.all[key], oldPrefs.all[key])
        }
        assertTrue("the session file still holds the music access flag", oldPrefs.contains("audio_access_requested"))
        assertTrue(
            "the session file still holds the read-only notice",
            oldPrefs.contains("read_only_folder_notice_$INVENTED_FOLDER_FINGERPRINT"),
        )
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Automatic)
        assertFalse("a reset removes the chosen size from the new file", newPrefs.contains("track_level_memory_limit"))
        assertFalse("a reset leaves no old size to migrate back", oldPrefs.contains("track_level_memory_limit"))
        assertEquals(
            TrackLevelMemoryLimit.Automatic,
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
    }

    /** Drops SessionStore's in-memory settings cache so a case reads the preference files as a new process would. */
    private fun clearSessionCaches() {
        /** Field holding the process-wide template text cache. */
        val templateField = SessionStore::class.java.getDeclaredField("templateCache")
        templateField.isAccessible = true
        // Template cache map stored on SessionStore, cast after reflection erased it to Any.
        @Suppress("UNCHECKED_CAST")
        val templateCache: MutableMap<TemplateKind, String> =
            templateField.get(SessionStore) as MutableMap<TemplateKind, String>
        templateCache.clear()
        /** Field holding the cached music-access request flag. */
        val audioAccessField = SessionStore::class.java.getDeclaredField("audioAccessRequestedCache")
        audioAccessField.isAccessible = true
        audioAccessField.set(SessionStore, null)
    }

    /** Writes every kind of state the app stores, through the production store functions where they exist. */
    private fun populateAllAppStorage() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, STORED_TRACK_ROWS_TEMPLATE)
        SessionStore.saveTemplate(context, TemplateKind.PLAYING_TRACK, STORED_PLAYING_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveAppVolumePercent(context, percent = 40)
        SessionStore.saveInvertTheme(context, enabled = true)
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 64))
        /** Sealing hook before the case swaps it for a reversible stand-in. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swaps it for a reversible stand-in. */
        val previousOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.save(
                context,
                playSession(
                    selected = INVENTED_TRACK_URI,
                    selectedDisplay = INVENTED_TRACK_DISPLAY,
                    positionSecs = 12.5,
                    playbackMode = PlaybackMode.SHUFFLE_ALL,
                    placeLibrary = INVENTED_LIBRARY_MARK,
                    placeWrittenAtNanos = 42L,
                ),
            )
            SessionStore.awaitPendingSaves()
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
        SessionStore.saveAudioAccessRequested(context, requested = true)
        SessionStore.saveNotificationAccessRequested(context, requested = true)
        SessionStore.saveReadOnlyFolderNoticeSituation(
            context,
            INVENTED_FOLDER_FINGERPRINT,
            ReadOnlyFolderSituation.FULL_DRIVE,
        )
        /** Invented folder address the folder store remembers. */
        val treeUri = Uri.parse(INVENTED_FOLDER_URI)
        LibraryRoot.save(context, treeUri)
        LibraryRoot.keepFolderName(context, treeUri, INVENTED_FOLDER_NAME)
        writeSweepLook(
            context = context,
            folderKey = INVENTED_FOLDER_URI,
            mark = MediaStoreMark(version = "invented-version", generation = 7L),
            trackCount = 3,
        )
        // Same file and key NotificationQuestion writes; its writer runs from the analysis flow, not from this case.
        context.getSharedPreferences(NOTIFICATION_QUESTION_PREFS, Context.MODE_PRIVATE).edit()
            .putInt("measuredTotal", 3)
            .commit()
        for (name in ALL_PREFS) {
            flushPreferences(name)
        }
        writeRepresentativeFiles()
    }

    /** Writes one stand-in file in every file storage folder the app uses, named as the app names them. */
    private fun writeRepresentativeFiles() {
        /** File domain files holding the sealed key, cache generations, folder library and ledger. */
        val fileDomainFiles: List<String> = listOf(
            "peak-cache/secret.sealed",
            "peak-cache/generation-1/check",
            "music-folder-library/notes",
            "sweep-ledger.bin",
            "decisions.db",
        )
        for (relativePath in fileDomainFiles) {
            /** One stand-in file inside the app files folder. */
            val file = File(context.filesDir, relativePath)
            file.parentFile?.mkdirs()
            file.writeText("invented stand-in file")
        }
        /** Held-list file the app keeps under no_backup. */
        val heldList = File(context.noBackupFilesDir, "music-folder-lists/list.bin")
        heldList.parentFile?.mkdirs()
        heldList.writeText("invented stand-in held list")
        /** Trash copy the app keeps under cache. */
        val trashCopy = File(context.cacheDir, "trash/invented-id/song.bin")
        trashCopy.parentFile?.mkdirs()
        trashCopy.writeText("invented stand-in trash copy")
    }

    /** Forces Android to write one preference file to disk so the rule check sees the same file names. */
    private fun flushPreferences(name: String) {
        /** Preferences handle holding the values production code wrote. */
        val preferences = context.getSharedPreferences(name, Context.MODE_PRIVATE)
        /** Editor that rewrites every value to trigger a durable file write. */
        val editor = preferences.edit()
        for ((key, value) in preferences.all) {
            when (value) {
                is Boolean -> editor.putBoolean(key, value)
                is Int -> editor.putInt(key, value)
                is Long -> editor.putLong(key, value)
                is Float -> editor.putFloat(key, value)
                is String -> editor.putString(key, value)
                else -> assertEquals("unexpected preference value type for $key", String::class.java, value?.javaClass)
            }
        }
        assertTrue("preference file $name could be written", editor.commit())
    }

    /** Reads every stored file under the app data folder, grouped by backup domain. */
    private fun storedEntries(): List<StoredEntry> {
        /** App data folder holding all storage domains. */
        val dataDir = File(context.applicationInfo.dataDir)
        /** Collected files with their domain names. */
        val entries = mutableListOf<StoredEntry>()
        /** Domain folder name, Android domain name pairs to scan. */
        val folders: List<Pair<String, String>> = listOf(
            "shared_prefs" to "sharedpref",
            "files" to "file",
            "databases" to "database",
            "cache" to "cache",
            "no_backup" to "no_backup",
            "code_cache" to "cache",
        )
        for ((folderName, domain) in folders) {
            /** One storage domain folder under the app data folder. */
            val folder = File(dataDir, folderName)
            if (!folder.isDirectory) {
                continue
            }
            for (file in folder.walkTopDown()) {
                if (!file.isFile) {
                    continue
                }
                /** File path relative to its domain folder, with forward slashes. */
                val relative = file.relativeTo(folder).path.replace(File.separatorChar, '/')
                if (domain == "sharedpref" && !relative.endsWith(".xml")) {
                    continue
                }
                entries += StoredEntry(domain = domain, path = relative)
            }
        }
        return entries.toList()
    }

    /** Reads the rules of the legacy, cloud-backup, device-transfer and cross-platform-transfer modes. */
    private fun rulesByMode(): Map<String, RuleSection> {
        /** Sections of the API 30 and older backup rules. */
        val legacySections: Map<String, List<RuleSection>> = readRuleSections(
            context = context,
            resourceId = R.xml.backup_rules,
        )
        /** Sections of the API 31 and newer data extraction rules. */
        val extractionSections: Map<String, List<RuleSection>> = readRuleSections(
            context = context,
            resourceId = R.xml.data_extraction_rules,
        )
        /** Empty section is Android's fully enabled default when a mode has no rules. */
        val enabledByDefault = RuleSection()
        /** Every mode with the section Android applies; a missing section is fully enabled. */
        val modes = linkedMapOf<String, RuleSection>()
        modes["legacy backup"] = legacySections["legacy"]?.singleOrNull() ?: enabledByDefault
        modes["cloud backup"] = extractionSections["cloud-backup"]?.singleOrNull() ?: enabledByDefault
        modes["device transfer"] = extractionSections["device-transfer"]?.singleOrNull() ?: enabledByDefault
        /** Cross-platform transfer sections; several platforms may have one. */
        val crossSections: List<RuleSection> = extractionSections["cross-platform-transfer"]
            ?: listOf(enabledByDefault)
        for ((index, section) in crossSections.withIndex()) {
            modes["cross-platform transfer $index"] = section
        }
        return modes
    }

    /** Parses one compiled backup XML resource into its include and exclude rules by section. */
    private fun readRuleSections(context: Context, resourceId: Int): Map<String, List<RuleSection>> {
        /** Collected sections keyed by their XML tag name. */
        val sections = linkedMapOf<String, MutableList<RuleSection>>()
        /** Section currently being collected, or null before the first section tag. */
        var current: RuleSection? = null
        /** Pull parser over the compiled XML resource. */
        val parser: XmlResourceParser = context.resources.getXml(resourceId)
        /** Current parser event. */
        var event: Int = parser.eventType
        while (event != XmlPullParser.END_DOCUMENT) {
            if (event == XmlPullParser.START_TAG) {
                when (parser.name) {
                    "full-backup-content" -> {
                        current = RuleSection()
                        sections.getOrPut("legacy") { mutableListOf() }.add(current)
                    }
                    "cloud-backup", "device-transfer", "cross-platform-transfer" -> {
                        current = RuleSection()
                        sections.getOrPut(parser.name) { mutableListOf() }.add(current)
                    }
                    "include", "exclude" -> {
                        /** Section the rule belongs to, or null outside any known section. */
                        val target: RuleSection? = current
                        if (target != null) {
                            /** Rule parsed from the domain and path attributes. */
                            val rule = BackupRule(
                                domain = parser.getAttributeValue(null, "domain") ?: "",
                                path = parser.getAttributeValue(null, "path") ?: "",
                            )
                            if (parser.name == "include") {
                                target.includes += rule
                            } else {
                                target.excludes += rule
                            }
                        }
                    }
                }
            }
            event = parser.next()
        }
        parser.close()
        return sections
    }

    /** Applies one mode's rules as Android does: includes narrow the default, then excludes subtract. */
    private fun isBackedUp(entry: StoredEntry, section: RuleSection): Boolean {
        if (entry.domain == "cache" || entry.domain == "no_backup") {
            return false
        }
        /** Whether an include allows this entry; no includes means the default includes everything. */
        val included: Boolean = section.includes.isEmpty() || section.includes.any { rule -> ruleMatches(rule, entry) }
        if (!included) {
            return false
        }
        return section.excludes.none { rule -> ruleMatches(rule, entry) }
    }

    /** Whether one rule names this entry's domain and path or a folder holding it. */
    private fun ruleMatches(rule: BackupRule, entry: StoredEntry): Boolean {
        if (rule.domain != entry.domain) {
            return false
        }
        if (rule.path == "." || rule.path.isEmpty()) {
            return true
        }
        /** Rule path without its trailing folder slash. */
        val folderPath = rule.path.trimEnd('/')
        if (entry.path == rule.path || entry.path == folderPath) {
            return true
        }
        return entry.path.startsWith("$folderPath/")
    }

    /** Reads every key and value from one SharedPreferences XML file the app wrote. */
    private fun preferenceValues(file: File): Map<String, String> {
        assertTrue("the restored preference file exists at ${file.path}", file.isFile)
        /** Parsed XML document of the preference file. */
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file)
        /** Values keyed by each stored preference name. */
        val values = linkedMapOf<String, String>()
        /** Direct children of the map element, one per stored value. */
        val children = document.documentElement.childNodes
        for (index in 0 until children.length) {
            /** One child node of the map element. */
            val node = children.item(index)
            if (node !is Element) {
                continue
            }
            /** Preference key the element stores. */
            val name: String = node.getAttribute("name")
            /** Stored value: text for strings, the value attribute for primitives. */
            val value: String = when (node.tagName) {
                "string" -> node.textContent
                else -> node.getAttribute("value")
            }
            values[name] = value
        }
        return values
    }
}
