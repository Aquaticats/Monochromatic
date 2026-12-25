package dev.monochromatic.musicplayer

import android.app.Application
import android.net.Uri
import kotlinx.coroutines.runBlocking

internal fun keptAnswers(songs: Int, pathOf: (Int) -> String): List<MusicFolderEventResult> =
    listOf(
        MusicFolderEventResult().also { event ->
            event.kind = 1
            event.paths = Array(songs, pathOf)
            event.sizes = LongArray(songs) { 1_000L + it }
            event.timesNanos = LongArray(songs) { (1_700_000_000_000L + it) * 1_000_000L }
            event.gains = FloatArray(songs) { if (it % 2 == 0) 0.5f else Float.NaN }
            event.durations = DoubleArray(songs) { if (it % 2 == 0) 60.0 else Double.NaN }
            event.kinds = ByteArray(songs) { 2 }
            event.peaks = FloatArray(songs) { Float.NaN }
        },
    )

internal fun sweepListing(application: Application, tree: Uri, held: PackedTracks) {
    val listed = runBlocking { FolderIndexSource.query(application, tree) }!!.packedRows()!!
    held.holdsTheSameSignedFiles(listed)
}
