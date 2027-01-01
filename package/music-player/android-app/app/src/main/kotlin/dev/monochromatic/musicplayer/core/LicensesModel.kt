// The words of the Licenses page of Settings (D132): the row title and supporting line, the Back target's spoken name,
// and the loading and failure words. The notice splitter lives in the shared license-notice-blocks crate.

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
