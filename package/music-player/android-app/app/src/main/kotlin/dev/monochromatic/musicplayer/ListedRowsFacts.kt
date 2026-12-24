package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.SweepPlan
import dev.monochromatic.musicplayer.core.TrackSignatures

/** The packed list behind these tracks, or null when they are records. */
internal fun List<Track>.packedRows(): PackedTracks? = (this as? PackedBacked)?.packed

/**
 * The plan of a sweep over [uris], whose signatures are read from the rows of [list], position by position, so that
 * no address is searched for. [list] is null, or of another length, when the addresses are not one list's: each is
 * then asked for by itself. A song [measured] already is not looked at.
 */
internal fun SweepLedger.planOver(
    uris: List<String>,
    list: PackedTracks?,
    retryFailed: Boolean,
    unreached: (String) -> Boolean = { false },
    measured: (String) -> Boolean = { false },
): SweepPlan {
    /** The list, when its positions are those of [uris]. */
    val rows: PackedTracks? = list?.takeIf { it.size == uris.size }
    return planByPlace(
        uris = uris,
        signatureAt = { at -> rows?.signatureAt(at) ?: TrackSignatures.of(uris[at]) },
        retryFailed = retryFailed,
        exactSignatureAt = { at -> rows?.exactSignatureAt(at) ?: TrackSignatures.exactOf(uris[at]) },
        unreached = unreached,
        passedBy = measured,
    )
}

/** The address and signature of each song of [uris] that is [wanted], read as [planOver] reads them. */
internal fun signedSongs(uris: List<String>, list: PackedTracks?, wanted: (String) -> Boolean): List<Pair<String, Long>> {
    /** The list, when its positions are those of [uris]. */
    val rows: PackedTracks? = list?.takeIf { it.size == uris.size }
    /** The songs found. */
    val signed = ArrayList<Pair<String, Long>>()
    for (at in uris.indices) {
        /** The song's address. */
        val uri: String = uris[at]
        if (wanted(uri)) {
            signed.add(uri to (rows?.signatureAt(at) ?: TrackSignatures.of(uri)))
        }
    }
    return signed
}

/**
 * The songs of [list] that are cached under [unit], as a list over the same rows. Read from the unit column, so no
 * address is made or searched for.
 */
internal fun rowsOfUnit(list: PackedTracks, unit: String): List<Track> {
    /** Their places, in the list's order. */
    val places = IntArray(list.size)
    /** How many there are. */
    var found = 0
    for (position in list.indices) {
        if (list.unitAt(position) == unit) {
            places[found++] = list.order[position]
        }
    }
    return LibraryRows(PackedTracks(list.rows, places.copyOf(found)))
}

/**
 * Writes the sizes and times [newer] read into this list's rows. Both hold the same songs in the same order: a scan
 * that found nothing to change in the library still says what the files are now.
 */
internal fun PackedTracks.takeFactsOf(newer: PackedTracks) {
    for (position in indices) {
        rows.setFacts(order[position], newer.sizeBytesAt(position), newer.modifiedMsAt(position))
    }
}

/**
 * What an incomplete walk shows: the songs it found and those of [previous] it did not, in path order, in rows that
 * carry what each listing read about them. Records would leave the list with no size or time for any song.
 */
internal fun walkedAndKept(walked: List<Track>, previous: List<Track>): List<Track> {
    /** The rows of both. */
    val builder = PackedTracksBuilder()
    /** The levels of each row, by place. */
    val levels = ArrayList<KnownTrack?>()
    /** Addresses the walk listed. */
    val walkedUris: MutableSet<String> = HashSet()
    builder.addSongs(walked, levels) { uri -> walkedUris.add(uri); true }
    builder.addSongs(previous, levels) { uri -> uri !in walkedUris }
    /** The merged list, in path order. */
    val merged: PackedTracks = builder.snapshot()
    for (position in merged.indices) {
        levels[merged.order[position]]?.let { known -> merged.setKnown(position, known) }
    }
    return LibraryRows(merged)
}

/** Adds each song of [songs] that [wanted] takes, with what its row holds when it has one. */
private inline fun PackedTracksBuilder.addSongs(
    songs: List<Track>,
    levels: MutableList<KnownTrack?>,
    wanted: (String) -> Boolean,
) {
    /** The list behind the songs, when there is one. */
    val list: PackedTracks? = songs.packedRows()
    for (position in songs.indices) {
        /** The song's address. */
        val uri: String = list?.uriAt(position) ?: songs[position].uri
        if (!wanted(uri)) {
            continue
        }
        if (list == null) {
            add(uri = uri, displayPath = songs[position].displayPath, sizeBytes = 0L, modifiedMs = 0L)
        } else {
            add(
                uri = uri,
                displayPath = list.pathAt(position),
                sizeBytes = list.sizeBytesAt(position),
                modifiedMs = list.modifiedMsAt(position),
                name = list.nameAt(position),
                unit = list.unitAt(position),
            )
        }
        levels.add(list?.knownAt(position))
    }
}
