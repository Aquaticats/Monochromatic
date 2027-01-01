// The words and the pure rules of the Licenses page of Settings (D132): the row title and supporting line, the Back
// target's spoken name, the loading and failure words, and the splitting of the notice text into the lines the shared
// page lists. No Android imports, so the JVM tests can cover it without Robolectric.

package dev.monochromatic.musicplayer.core

/** Title of the Licenses row in Settings and of the Licenses page. */
const val LICENSES_TITLE: String = "Licenses"

/** Supporting line of the Licenses row in Settings. */
const val LICENSES_ROW_SUPPORTING_TEXT: String = "Open-source libraries used by this app"

/** Spoken label of the Back button of the Licenses page. */
const val LICENSES_BACK_DESCRIPTION: String = "Back to Settings"

/** Text shown with the loading state while the notices are read. */
const val LICENSES_LOADING_TEXT: String = "Loading licenses"

/** Message of the Licenses page when the notice asset cannot be read. */
const val LICENSES_FAILED_TEXT: String =
    "The license notices could not be read from this app. Every release also lists them in a file next to the app."

// What:     `fun licenseNoticeLines(notices: String): List<String>` cuts the notice file at its newlines.
// Why:      The shared page lists one source line per entry, so its blank lines become paragraph gaps and its final
//           newline adds no empty row; this keeps the same lines the desktop page lists.
fun licenseNoticeLines(notices: String): List<String> {
    /** The notice text without the one final line break, as the desktop's line model drops it. */
    val text: String = notices.removeSuffix("\n")
    return text.split('\n').map { line -> line.trimEnd('\r') }
}
