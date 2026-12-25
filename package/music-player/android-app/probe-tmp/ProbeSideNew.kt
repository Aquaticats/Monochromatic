package dev.monochromatic.musicplayer

import android.app.Application
import android.net.Uri
import kotlinx.coroutines.runBlocking

internal fun keptAnswers(songs: Int, pathOf: (Int) -> String): List<MusicFolderEventResult> =
    List(keptListRunCount(songs)) { run -> keptListRun(run, songs, pathOf) }

internal fun sweepListing(application: Application, tree: Uri, held: PackedTracks) {
    val listed = runBlocking { FolderIndexSource.query(application, tree, held) }!!.packedRows()!!
    if (listed !== held) held.holdsTheSameSignedFiles(listed)
}
