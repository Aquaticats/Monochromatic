package dev.monochromatic.musicplayer

// What:     `Places` gathers numbers without an object for each.
// Why:      The wanted songs are named by place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Places } from './core/SongsAtPlaces';
// ```
import dev.monochromatic.musicplayer.core.Places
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
    measuredAt: ((Int) -> Boolean)? = null,
): SweepPlan {
    /** The list, when its positions are those of [uris]. */
    val rows: PackedTracks? = list?.takeIf { it.size == uris.size }
    return planByPlace(
        uris = uris,
        signatureAt = { at -> rows?.signatureAt(at) ?: TrackSignatures.of(uris[at]) },
        retryFailed = retryFailed,
        unreached = unreached,
        passedBy = measured,
        passedAt = measuredAt?.takeIf { rows != null },
    )
}

/** The address and signature of each song of [uris] that is [wanted], read as [planOver] reads them. */
internal fun signedSongs(
    uris: List<String>,
    list: PackedTracks?,
    wantedAt: ((Int) -> Boolean)? = null,
    wanted: (String) -> Boolean,
): List<Pair<String, Long>> {
    /** The list, when its positions are those of [uris]. */
    val rows: PackedTracks? = list?.takeIf { it.size == uris.size }
    // What:     `Places()` gathers numbers; `SignedAt` makes the pair at a place when it is read.
    // Why:      A folder whose file holds every level has every song here: a pair each would be an object a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = uris.flatMap((uri, at) => wanted(uri) ? [at] : []);
    // ```
    /** The places of the songs wanted. */
    val places = Places()
    for (at in uris.indices) {
        if (wantedAt?.takeIf { rows != null }?.invoke(at) ?: wanted(uris[at])) {
            places.add(at)
        }
    }
    return SignedAt(uris, places.toArray()) { at -> rows?.signatureAt(at) ?: TrackSignatures.of(uris[at]) }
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
 * Whether no listing has said anything about the song at [position]: it joined the library while a scan ran, and was
 * put into the scan's list by its address and path alone. Such a row is not a file of no size; the next walk fills it.
 */
internal fun PackedTracks.isNotKnownYet(position: Int): Boolean =
    unitAt(position).isEmpty() && sizeBytesAt(position) == 0L && modifiedMsAt(position) == 0L

/**
 * Writes the sizes and times [newer] read into this list's rows. Both hold the same songs in the same order: a scan
 * that found nothing to change in the library still says what the files are now. A row [newer] knows nothing about
 * stays as it is. False, with nothing written, when some row lacks the unit [newer] has: a row's unit is written when
 * it is added, so only the other list can stand for this one.
 */
internal fun PackedTracks.takeFactsOf(newer: PackedTracks): Boolean {
    for (position in indices) {
        if (unitAt(position).isEmpty() && newer.unitAt(position).isNotEmpty()) {
            return false
        }
    }
    for (position in indices) {
        if (!newer.isNotKnownYet(position)) {
            rows.setFacts(order[position], newer.sizeBytesAt(position), newer.modifiedMsAt(position))
        }
    }
    return true
}

/** Whether an address is one of [tracks], answered by the packed rows' own index when there is one. */
internal fun addressesOf(tracks: List<Track>): (String) -> Boolean {
    /** The packed rows, or null for a list of track objects. */
    val rows: PackedTracks? = tracks.packedRows()
    if (rows != null) {
        return { uri -> rows.positionOfUri(uri) >= 0 }
    }
    /** Every address of a list that has no index. */
    val addresses: Set<String> = tracks.mapTo(HashSet()) { track -> track.uri }
    return { uri -> uri in addresses }
}

/**
 * What an incomplete walk shows: the songs it found and those of [previous] it did not, in path order, in rows that
 * carry what each listing read about them. Records would leave the list with no size or time for any song.
 */
internal fun walkedAndKept(walked: List<Track>, previous: List<Track>): List<Track> {
    /** The rows of both. */
    val builder = PackedTracksBuilder()
    /** Addresses the walk listed. */
    val walkedUri: (String) -> Boolean = addressesOf(walked)
    builder.addSongs(walked) { true }
    builder.addSongs(previous) { uri -> !walkedUri(uri) }
    return LibraryRows(builder.snapshot())
}

/** Adds each song of [songs] that [wanted] takes, with what its row holds when it has one. */
private inline fun PackedTracksBuilder.addSongs(songs: List<Track>, wanted: (String) -> Boolean) {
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
    }
}
