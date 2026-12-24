// Host tests of the Android gathering that feeds the pure read-only folder write failure decision.

// What:     `package dev.monochromatic.musicplayer` places these tests beside the gathering they exercise.
// Why:      They use Robolectric for grant state, providers and SharedPreferences without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.Application` gives the Robolectric application context.
// Why:      LibraryRoot, ContentResolver and package manager all come from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application

// What:     `import android.content.Intent` carries the persistable grant flags.
// Why:      The test grants the remembered folder's persisted read permission through the real resolver.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.content.pm.ApplicationInfo` builds the other app's label record.
// Why:      The provider's application supplies the label the notice names.
//
// In TS you'd write (pseudocode):
// ```ts
// // The application record's label is a plain string.
// ```
import android.content.pm.ApplicationInfo

// What:     `import android.content.pm.ProviderInfo` registers the invented provider's application.
// Why:      resolveContentProvider must return an application carrying the invented label.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ProviderInfo } from "android/content/pm";
// ```
import android.content.pm.ProviderInfo
import android.os.Environment
import android.os.Process
import android.os.storage.StorageManager

// What:     `import android.net.Uri` addresses the invented tree folders.
// Why:      LibraryRoot stores a Uri, and the fake provider keys documents by its document id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` builds tree URIs and names provider columns.
// Why:      The test provider and the gathering both speak the documents contract.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import androidx.test.core.app.ApplicationProvider` supplies the Robolectric application.
// Why:      Each case gets the process's test context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import ...EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names Android's own storage provider.
// Why:      The cases check that this provider is never called another app.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import ...ReadOnlyFolderSituation` names the expected notice situation.
// Why:      Each case compares the gathered answer with the audited situation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation

// What:     `import ...ReadOnlyFolderWriteFailure` is the answer type of the one-call function.
// Why:      Cases read its situation or chosen-folder-gone variant.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderWriteFailure } from "./core/ReadOnlyFolderWriteFailure";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailure

// What:     `import java.io.File` builds backing folders for the fake provider documents.
// Why:      The MusicFolderTestProvider stores its documents over real disposable files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "java/io";
// ```
import java.io.File

// What:     `import java.io.FileNotFoundException` supplies provider refusal words for the privacy case.
// Why:      The case must show that a provider's own message with names never reaches the notice.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileNotFoundException } from "java/io";
// ```
import java.io.FileNotFoundException

// What:     `import java.io.IOException` is the failure of a stream, whatever caused it
// Why:      An error that does not come from the drive has to be told apart from one that does
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException


// What:     `import android.system.ErrnoException` carries the error number of the operating system
// Why:      Only two numbers say that the drive itself takes no more writes
//
// In TS you'd write (pseudocode):
// ```ts
// import { ErrnoException } from "android/system";
// ```
import android.system.ErrnoException

// What:     `import android.system.OsConstants` names the error numbers of the operating system
// Why:      The test gives the numbers by their names
//
// In TS you'd write (pseudocode):
// ```ts
// import { OsConstants } from "android/system";
// ```
import android.system.OsConstants



// What:     `import org.junit.After` removes disposable folders after each case.
// Why:      Backing files must not leak between tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from "vitest";
// ```
import org.junit.After

// What:     `import org.junit.Assert` supplies equality and truth assertions.
// Why:      Each case checks the exact answer and the absence of provider names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` resets the remembered folder and provider before each case.
// Why:      Every case starts from no remembered choice and a fresh fake provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "vitest";
// ```
import org.junit.Before

// What:     `import org.junit.Test` declares one test method.
// Why:      JUnit reports each guard and audited case separately.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric runner.
// Why:      Android's resolver, package manager and preferences run on the host JVM through shadows.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom-like environment annotation
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.Robolectric` registers fake providers.
// Why:      setupContentProvider installs the provider under the authority the test asks for.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setupContentProvider } from "robolectric";
// ```
import org.robolectric.Robolectric

// What:     `import org.robolectric.RobolectricTestRunner` runs the cases with Android shadows.
// Why:      The gathering calls real Android classes through Robolectric's framework jar.
//
// In TS you'd write (pseudocode):
// ```ts
// // environment annotation
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.Shadows.shadowOf` reaches Robolectric's package-manager shadow.
// Why:      The test registers the invented provider's application label on that shadow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shadowOf } from "robolectric";
// ```
import org.robolectric.Shadows.shadowOf
import org.robolectric.shadows.StorageVolumeBuilder

/** Authority of the invented non-system provider in the app-name case. */
private const val OTHER_APP_AUTHORITY: String = "dev.invented.docprovider.docs"

/** Pins the Android gathering's answers against a fake provider and real preferences. */
@RunWith(RobolectricTestRunner::class)
class ReadOnlyFolderWriteFailureGatherTest {
    /** Test application. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Disposable folder holding the fake provider's backing files. */
    private lateinit var baseDir: File

    /** Fake provider registered under Android's storage authority. */
    private lateinit var provider: MusicFolderTestProvider

    /** Prepares a fresh provider and an empty remembered folder. */
    @Before
    fun setUp() {
        LibraryRoot.clear(application)
        baseDir = File(application.filesDir, "read-only-folder-test-" + System.nanoTime())
        baseDir.mkdirs()
        provider = Robolectric.setupContentProvider(
            MusicFolderTestProvider::class.java,
            EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY,
        )
        provider.baseDir = baseDir
        addFolder("primary:Music", "primary:", "Music", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
    }

    /** Removes the backing folder after each case. */
    @After
    fun tearDown() {
        LibraryRoot.clear(application)
        baseDir.deleteRecursively()
    }

    /** Adds one fake folder document under the provider. */
    private fun addFolder(id: String, parentId: String, name: String, flags: Long) {
        /** Backing folder of the fake document. */
        val file = File(baseDir, "dir-" + id.hashCode())
        file.mkdirs()
        provider.documents[id] = FakeDocument(
            id = id,
            parentId = parentId,
            name = name,
            mime = DocumentsContract.Document.MIME_TYPE_DIR,
            flags = flags,
            file = file,
        )
    }

    /** Tree URI of one folder on the test provider's authority. */
    private fun treeUri(id: String, authority: String = EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY): Uri =
        DocumentsContract.buildTreeDocumentUri(authority, id)

    /** Saves [treeUri] as the remembered folder and grants its persisted read permission. */
    private fun rememberAndGrant(treeUri: Uri) {
        LibraryRoot.save(application, treeUri)
        application.contentResolver.takePersistableUriPermission(treeUri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    /** With no remembered folder the library is Android's media library. */
    @Test(timeout = 30_000L)
    fun rememberedFolderAbsentIsTheMediaLibrary() {
        /** Answer for an empty remembered-folder preference. */
        val answer: ReadOnlyFolderWriteFailure = readOnlyFolderWriteFailure(application)
        assertTrue(answer is ReadOnlyFolderWriteFailure.Situation)
        assertEquals(
            ReadOnlyFolderSituation.MEDIA_LIBRARY,
            (answer as ReadOnlyFolderWriteFailure.Situation).situation,
        )
    }

    /** A remembered folder whose grant was taken away is gone, never the media library. */
    @Test(timeout = 30_000L)
    fun rememberedFolderWithoutGrantIsChosenFolderGone() {
        LibraryRoot.save(application, treeUri("primary:Music"))
        assertEquals(
            ReadOnlyFolderWriteFailure.ChosenFolderGone,
            readOnlyFolderWriteFailure(application, errorCode = MUSIC_FOLDER_ERROR_REFUSED_WRITE),
        )
    }

    /** A folder that answers but whose write found no root is gone, so no notice is shown. */
    @Test(timeout = 30_000L)
    fun missingRootWithGrantIsChosenFolderGone() {
        rememberAndGrant(treeUri("primary:Music"))
        assertEquals(
            ReadOnlyFolderWriteFailure.ChosenFolderGone,
            readOnlyFolderWriteFailure(
                application,
                errorCode = MUSIC_FOLDER_ERROR_MISSING_FOLDER,
                failure = FileNotFoundException("No root for primary:Music"),
            ),
        )
    }

    private fun cardVolume(state: String) {
        val volume = StorageVolumeBuilder(
            "public:253,80",
            File(baseDir, "card"),
            "Invented card",
            Process.myUserHandle(),
            state,
        ).setFsUuid("1A2B-3C4D").setIsRemovable(true).build()
        shadowOf(application.getSystemService(StorageManager::class.java)).addStorageVolume(volume)
    }

    /** A write of a folder on the card failed after an earlier one worked, as when playing moves the place. */
    private fun answerAfterAFailedCardWrite(): ReadOnlyFolderWriteFailure {
        addFolder("1A2B-3C4D:Music", "1A2B-3C4D:", "Music", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        rememberAndGrant(treeUri("1A2B-3C4D:Music"))
        return readOnlyFolderWriteFailure(
            application,
            errorCode = MUSIC_FOLDER_ERROR_REFUSED_WRITE,
            earlierWriteWorked = true,
        )
    }

    @Test(timeout = 30_000L)
    fun onlyATrackOfAFolderThatIsNotThereNamesThatFolder() {
        addFolder("primary:Music/Card Album", "primary:Music", "Card Album", 0L)
        val tree = treeUri("primary:Music/Card Album")
        rememberAndGrant(tree)
        val track = "$tree/document/primary%3AMusic%2FCard%20Album%2Fsong.flac"
        assertNull("the folder is there, so the file is the trouble", nameOfFolderNotThere(application, track))
        provider.queryReturnNullAtCall = provider.queryCallCount + 1
        assertNull("no answer says nothing about the folder", nameOfFolderNotThere(application, track))
        provider.queryFailure = IllegalArgumentException("java.io.FileNotFoundException: No root for primary")
        assertEquals("Card Album", nameOfFolderNotThere(application, track))
        assertNull("a track of no chosen folder", nameOfFolderNotThere(application, "content://media/external/7"))
    }

    /** Another app's full drive: the words come in a missing-file failure, and no volume's room can be read. */
    @Test(timeout = 30_000L)
    fun aFullDriveBehindAnotherAppsProviderIsCalledFull() {
        val other = Robolectric.setupContentProvider(MusicFolderTestProvider::class.java, OTHER_APP_AUTHORITY)
        other.baseDir = baseDir
        other.documents["root:Full"] = FakeDocument(
            id = "root:Full",
            parentId = "root:",
            name = "Full",
            mime = DocumentsContract.Document.MIME_TYPE_DIR,
            flags = DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
            file = File(baseDir, "full").also { folder -> folder.mkdirs() },
        )
        rememberAndGrant(treeUri("root:Full", OTHER_APP_AUTHORITY))
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE),
            readOnlyFolderWriteFailure(
                application,
                errorCode = MUSIC_FOLDER_ERROR_FULL_CARD,
                failure = FileNotFoundException("open failed: ENOSPC (No space left on device)"),
            ),
        )
    }

    /** A card that was write-protected before the folder was first opened is said to be, not the provider blamed. */
    @Test(timeout = 30_000L)
    fun aCardReadOnlyAtItsFirstOpeningIsCalledWriteProtected() {
        cardVolume(Environment.MEDIA_MOUNTED_READ_ONLY)
        addFolder("1A2B-3C4D:Music", "1A2B-3C4D:", "Music", 0L)
        rememberAndGrant(treeUri("1A2B-3C4D:Music"))
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.CARD_WRITE_PROTECTED),
            readOnlyFolderWriteFailure(application, errorCode = MUSIC_FOLDER_ERROR_REFUSED_WRITE),
        )
    }

    /** The table of mounts tells of a card remounted read only, whose volume still says it is mounted. */
    @Test
    fun aReadOnlyMountIsReadFromTheTableOfMounts() {
        val mounts = "/dev/block/vold/public:253,80 /mnt/media_rw/1A2B-3C4D vfat ro,dirsync,nosuid 0 0\n" +
            "/dev/fuse /storage/5E6F-7A8B fuse rw,nosuid 0 0\n" +
            "/dev/block/other /mnt/vendor/9C0D-1E2F vfat ro 0 0\n"
        assertTrue(mountsReadOnly(mounts, "1a2b-3c4d"))
        assertFalse(mountsReadOnly(mounts, "5E6F-7A8B"))
        assertFalse(mountsReadOnly(mounts, "9C0D-1E2F"))
    }

    @Test(timeout = 30_000L)
    fun aCardThatIsOutBringsNoMessage() {
        cardVolume(Environment.MEDIA_UNMOUNTED)
        assertEquals(ReadOnlyFolderWriteFailure.FolderNotThere, answerAfterAFailedCardWrite())
    }

    @Test(timeout = 30_000L)
    fun aFolderTheProviderDoesNotFindBringsNoMessage() {
        // The wording of Android 17's provider for a card that is out, from the logcat of 2026-12-24.
        provider.queryFailure = IllegalArgumentException(
            "Failed to determine if 1A2B-3C4D:Music is child of 1A2B-3C4D:Music: " +
                "java.io.FileNotFoundException: No root for 1A2B-3C4D",
        )
        assertEquals(ReadOnlyFolderWriteFailure.FolderNotThere, answerAfterAFailedCardWrite())
    }

    @Test(timeout = 30_000L)
    fun aProviderThatAnswersNothingBringsNoMessage() {
        provider.queryReturnNullAtCall = 1
        assertEquals(ReadOnlyFolderWriteFailure.FolderNotThere, answerAfterAFailedCardWrite())
    }

    @Test(timeout = 30_000L)
    fun aFolderTheAppMayNotReadBringsNoMessage() {
        // A stand-in for the system's refusal.
        provider.queryFailure = SecurityException("Permission Denial: invented")
        assertEquals(ReadOnlyFolderWriteFailure.FolderNotThere, answerAfterAFailedCardWrite())
    }

    @Test(timeout = 30_000L)
    fun aCardThatIsThereAndReadOnlyBringsTheMessage() {
        cardVolume(Environment.MEDIA_MOUNTED_READ_ONLY)
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE),
            answerAfterAFailedCardWrite(),
        )
    }

    /** Android's own storage provider without create support is never called another app. */
    @Test(timeout = 30_000L)
    fun systemStorageProviderWithoutCreateSupportIsNotAnotherApp() {
        addFolder("primary:NoCreate", "primary:", "NoCreate", 0L)
        rememberAndGrant(treeUri("primary:NoCreate"))
        /** Answer for the system provider's folder with no create flag. */
        val answer: ReadOnlyFolderWriteFailure = readOnlyFolderWriteFailure(
            application,
            errorCode = MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED,
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = "The provider does not offer adding files",
            ),
            answer,
        )
    }

    /** Another app's provider with no create flag is named from its provider application. */
    @Test(timeout = 30_000L)
    fun otherAppsProviderWithoutCreateSupportIsNamed() {
        /** Provider registered under the invented app's authority. */
        val other = Robolectric.setupContentProvider(MusicFolderTestProvider::class.java, OTHER_APP_AUTHORITY)
        other.baseDir = baseDir
        /** Application record carrying the invented label of the other app. */
        val otherApplication = ApplicationInfo().apply {
            packageName = "dev.invented.docprovider"
            nonLocalizedLabel = "Probe Docs Provider"
        }
        shadowOf(application.packageManager).addOrUpdateProvider(
            ProviderInfo().apply {
                authority = OTHER_APP_AUTHORITY
                name = "dev.invented.docprovider.ProbeDocsProvider"
                packageName = "dev.invented.docprovider"
                applicationInfo = otherApplication
            },
        )
        /** Backing folder of the invented provider's folder document. */
        val file = File(baseDir, "dir-other-app")
        file.mkdirs()
        other.documents["root:NoCreate"] = FakeDocument(
            id = "root:NoCreate",
            parentId = "root:",
            name = "NoCreate",
            mime = DocumentsContract.Document.MIME_TYPE_DIR,
            flags = 0L,
            file = file,
        )
        rememberAndGrant(treeUri("root:NoCreate", OTHER_APP_AUTHORITY))
        /** Answer naming the provider's application. */
        val answer: ReadOnlyFolderWriteFailure = readOnlyFolderWriteFailure(
            application,
            errorCode = MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED,
        )
        assertTrue(answer is ReadOnlyFolderWriteFailure.Situation)
        assertEquals(
            ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
            (answer as ReadOnlyFolderWriteFailure.Situation).situation,
        )
        assertEquals("Probe Docs Provider", answer.appName)
        assertFalse("the label is not the authority", answer.appName == OTHER_APP_AUTHORITY)
    }

    /** A provider's own words with folder and track names never reach the notice's reason. */
    @Test(timeout = 30_000L)
    fun providerWordsWithFolderAndTrackNamesNeverReachTheReason() {
        rememberAndGrant(treeUri("primary:Music"))
        /** Provider refusal whose message carries a folder and a track name. */
        val providerWords: FileNotFoundException =
            FileNotFoundException("Probe provider became read-only: Secret Album/secret-track.mp3")
        /** Answer for that refusal. */
        val answer: ReadOnlyFolderWriteFailure = readOnlyFolderWriteFailure(
            application,
            errorCode = MUSIC_FOLDER_ERROR_REFUSED_WRITE,
            failure = providerWords,
        )
        assertTrue(answer is ReadOnlyFolderWriteFailure.Situation)
        /** Decided fallback answer. */
        val decided = answer as ReadOnlyFolderWriteFailure.Situation
        assertEquals(ReadOnlyFolderSituation.ANYTHING_ELSE, decided.situation)
        assertFalse(decided.systemReason.contains("Probe"))
        assertFalse(decided.systemReason.contains("Secret"))
        assertFalse(decided.systemReason.contains("secret-track.mp3"))
        assertEquals("The provider refused the file", decided.systemReason)
        assertFalse(decided.systemReason.isBlank())
    }

    /**
     * Only the drive's own error says that a drive became read-only.
     *
     * What:
     * after a write that worked, an error with the system's number for a read-only file system or for a failed drive
     * is told as such, and any other error as a folder that takes no more files.
     * Why:
     * the message asks people to check their drive and their backup,
     * which must not happen because another app stumbled.
     */
    @Test(timeout = 30_000L)
    fun onlyTheDrivesOwnErrorSaysThatTheDriveBecameReadOnly() {
        rememberAndGrant(treeUri("primary:Music"))
        /** Failures without a number of the operating system, and the situation they are told as. */
        val expected: Map<IOException?, ReadOnlyFolderSituation> = mapOf(
            null to ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE,
            IOException("the other app stumbled") to ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE,
            IOException("write", ErrnoException("write", OsConstants.EROFS)) to
                ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY,
            IOException("write", ErrnoException("write", OsConstants.EIO)) to
                ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY,
        )
        for ((failure, situation) in expected) {
            assertEquals(
                "for $failure",
                ReadOnlyFolderWriteFailure.Situation(situation),
                readOnlyFolderWriteFailure(
                    application,
                    errorCode = MUSIC_FOLDER_ERROR_IO,
                    failure = failure,
                    earlierWriteWorked = true,
                ),
            )
        }
    }
}
