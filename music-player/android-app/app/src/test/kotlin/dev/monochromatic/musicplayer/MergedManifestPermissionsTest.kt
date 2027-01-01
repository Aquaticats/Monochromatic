// What:     `package dev.monochromatic.musicplayer` places this test with the app's other tests.
// Why:      It guards the app's own manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.File` names a file on disk.
// Why:      The merged manifest is a file the build writes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from "node:fs";
// ```
import java.io.File

// What:     `import javax.xml.parsers.DocumentBuilderFactory` is Java's built-in XML reader.
// Why:      The manifest is XML.
//
// In TS you'd write (pseudocode):
// ```ts
// const parser = new DOMParser();
// ```
import javax.xml.parsers.DocumentBuilderFactory

// What:     `import org.w3c.dom.Element` is one XML element.
// Why:      Each permission request is an element with a name attribute.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: the DOM's Element type.
// ```
import org.w3c.dom.Element

// What:     `import org.junit.Assert.assertEquals` compares two values and shows both when they differ.
// Why:      The failure names the permission that came or went.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Test` marks a test method.
// Why:      JUnit runs the marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `private val ALLOWED_PERMISSIONS: Map<String, String>` maps each permission's name to why the app holds it.
//           `mapOf(a to b)` builds a read-only map from pairs.
// Why:      This is the whole list of what the finished app may hold. A library that brings in another one fails the
//           test until somebody writes its reason here, or removes it in the manifest (D151).
//
// In TS you'd write (pseudocode):
// ```ts
// const ALLOWED_PERMISSIONS: ReadonlyMap<string, string> = new Map([[name, reason]]);
// ```
/** Every permission the release build may hold, each with the reason it is held. */
private val ALLOWED_PERMISSIONS: Map<String, String> = mapOf(
    "android.permission.READ_MEDIA_AUDIO" to
        "Reading the music of the device on Android 13 and later; asked only on a press of Allow access.",
    "android.permission.READ_EXTERNAL_STORAGE" to
        "The same on Android 8 to 12, where no audio-only permission exists (capped at API 32).",
    "android.permission.POST_NOTIFICATIONS" to
        "Telling the person what happened by itself; asked once.",
    "android.permission.FOREGROUND_SERVICE" to
        "Playing and measuring go on while another app is in front.",
    "android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK" to
        "The kind of foreground service that playback runs in; Android 14 requires it.",
    "android.permission.FOREGROUND_SERVICE_DATA_SYNC" to
        "The kind of foreground service that measuring runs in; Android 14 requires it.",
    "android.permission.WAKE_LOCK" to
        "Brought in by androidx.work, which keeps the processor awake while its own work needs it.",
    "dev.monochromatic.musicplayer.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION" to
        "Brought in by androidx.core and declared by this app alone, so no other app reaches its own receivers.",
)

// What:     `class MergedManifestPermissionsTest` holds the guard.
// Why:      The merged manifest is what the app is installed with: the app's own lines plus every library's.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("merged manifest", () => { ... });
// ```
/** Verifies that the release build's merged manifest holds exactly the listed permissions. */
class MergedManifestPermissionsTest {
    // What:     `@Test fun theReleaseBuildHoldsExactlyTheListedPermissions()` reads the manifest of the release build,
    //           whose path the build passes as a system property, and compares the names it asks for with the list.
    // Why:      Equality also catches a listed permission that is gone, so the list stays true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("permissions", () => expect(namesAskedFor(manifest)).toEqual([...ALLOWED_PERMISSIONS.keys()].sort()));
    // ```
    /** Compares the permissions the release manifest asks for with [ALLOWED_PERMISSIONS]. */
    @Test
    fun theReleaseBuildHoldsExactlyTheListedPermissions() {
        /** Path of the merged release manifest, set by app/build.gradle.kts. */
        val path: String = checkNotNull(System.getProperty("musicplayer.test.releaseManifest")) {
            "The build did not pass the merged release manifest to the tests."
        }
        /** The whole manifest as a tree of elements. */
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File(path))
        /** Names the manifest asks for, under either form of the element. */
        val asked = sortedSetOf<String>()
        for (tag in listOf("uses-permission", "uses-permission-sdk-23")) {
            /** Every element of this tag. */
            val elements = document.getElementsByTagName(tag)
            for (index in 0 until elements.length) {
                asked.add((elements.item(index) as Element).getAttribute("android:name"))
            }
        }
        assertEquals(ALLOWED_PERMISSIONS.keys.toSortedSet(), asked)
    }
}
