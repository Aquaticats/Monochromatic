// The last place of an opening answers from the first run that names it, and a choice made meanwhile keeps its song.
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.Session
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** Path below the folder of the song whose place the opening carries. */
private const val PLACE_PATH: String = "a.flac"

/** Address the walk gives that song for a provider whose addresses follow no path. */
private const val OPAQUE_URI: String = "opaque-7"

/** Longest patience of a case, in seconds. */
private const val PATIENCE_SECONDS: Long = 5L

/** Longest a case waits for a coroutine that must answer early, in milliseconds. */
private const val EARLY_WAIT_MILLIS: Long = 2_000L

/** Stand-in facade handing out answers only when the case says so. */
private class SteppedFacade(private val named: Boolean = true) : MusicFolderFacade {
    /** Answers waiting to be handed to the owner. */
    private val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()

    /** Marks that the owner asked for the next answer after applying the one before. */
    private val applied: LinkedBlockingQueue<Unit> = LinkedBlockingQueue()

    /** Tells the waiting answer thread that the facade closed. */
    private val end: Any = Any()

    /** Addresses named by a walk, for a provider whose ids are no paths. */
    private val walked: MutableMap<String, String> = java.util.concurrent.ConcurrentHashMap()

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? {
        applied.put(Unit)
        /** Next answer the case handed over, or the end marker. */
        val next: Any = answers.take()
        return if (next === end) null else next as MusicFolderAnswer
    }

    override fun look(walk: FolderWalkResult) {
        for (track in walk.tracks) {
            walked[track.displayPath] = track.uri
        }
    }

    /** Lets the song at [path] have the address [uri] from now on, as a kept list does that arrives later. */
    fun nameFromNow(path: String, uri: String) {
        walked[path] = uri
    }

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String? = if (named) "uri:$path" else walked[path]

    override fun close() {
        answers.offer(end)
    }

    /** Hands one answer to the owner and returns once the owner applied it. */
    fun hand(answer: MusicFolderAnswer) {
        applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        answers.put(answer)
        applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        applied.put(Unit)
    }
}

/** Cases of the place an opening of the folder's file answers with. */
class MusicFolderOpeningPlaceTest {
    /** Owner over [facade], whose control work runs at once. */
    private fun ownerOf(facade: SteppedFacade): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> facade },
        gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched(folder: String?) = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) = Unit
        },
        control = { task -> task.run() },
    )

    /** One run of an opening with [first], [last] and optionally [placePath]. */
    private fun run(
        first: Boolean,
        last: Boolean,
        placePath: String? = PLACE_PATH,
    ): MusicFolderAnswer.Opened =
        MusicFolderAnswer.Opened(
            paths = listOf(PLACE_PATH),
            levels = emptyList(),
            lastPlace = placePath?.let { path -> FolderPlace(null, path, positionSecs = 4.0, writtenAtNanos = 9L) },
            first = first,
            last = last,
        )

    @Test(timeout = 10_000L)
    fun aPlaceInTheFirstRunAnswersBeforeTheSecondRunIsHandedOver() = runBlocking {
        /** Facade whose runs the case hands over one at a time. */
        val facade = SteppedFacade()
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** The place asked for before any run arrived. */
        val asked = owner.lastPlaceOf(FOLDER)
        facade.hand(run(first = true, last = false))
        /** The place that answered from the first run alone. */
        val place: FolderPlace? = withTimeout(EARLY_WAIT_MILLIS) { asked.await() }
        assertEquals("uri:$PLACE_PATH", place?.trackUri)
        assertEquals(4.0, place?.positionSecs)
        assertTrue("the answer came from the first run", asked.isCompleted)
        owner.follow { null }
    }

    @Test(timeout = 10_000L)
    fun noPlaceInTheFirstRunKeepsWaitingForTheWholeAnswer() {
        /** Facade whose runs the case hands over one at a time. */
        val facade = SteppedFacade()
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** The place asked for. */
        val asked = owner.lastPlaceOf(FOLDER)
        facade.hand(run(first = true, last = false, placePath = null))
        assertFalse("a missing place is not answered before the last run", asked.isCompleted)
        facade.hand(run(first = false, last = true, placePath = null))
        assertEquals(null, runBlocking { withTimeout(EARLY_WAIT_MILLIS) { asked.await() } })
        owner.follow { null }
    }

    @Test(timeout = 10_000L)
    fun aPlaceNamedAfterTheFirstRunAnswersAtTheNextRunAndNotAtTheLast() = runBlocking {
        /** Facade whose provider names no address by path. */
        val facade = SteppedFacade(named = false)
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** The place asked for. */
        val asked = owner.lastPlaceOf(FOLDER)
        facade.hand(run(first = true, last = false))
        assertFalse("a place with no address yet waits", asked.isCompleted)
        facade.nameFromNow(PLACE_PATH, OPAQUE_URI)
        facade.hand(run(first = false, last = false))
        assertEquals(OPAQUE_URI, withTimeout(EARLY_WAIT_MILLIS) { asked.await() }?.trackUri)
        owner.follow { null }
    }

    @Test(timeout = 10_000L)
    fun anUnnamedPlaceWaitsForItsName() = runBlocking {
        /** Facade whose provider names no address by path. */
        val facade = SteppedFacade(named = false)
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** The place asked for. */
        val asked = owner.lastPlaceOf(FOLDER)
        facade.hand(run(first = true, last = false))
        assertFalse("a place with no address yet waits", asked.isCompleted)
        facade.hand(run(first = false, last = true))
        assertFalse("still unnamed after the last run", asked.isCompleted)
        owner.offerWalk(
            FOLDER,
            FolderWalkResult(
                tracks = listOf(Track(uri = OPAQUE_URI, displayPath = PLACE_PATH)),
                files = emptyList(),
                complete = true,
            ),
        ) { FOLDER }
        assertEquals(OPAQUE_URI, withTimeout(EARLY_WAIT_MILLIS) { asked.await() }?.trackUri)
        owner.follow { null }
    }

    @Test(timeout = 10_000L)
    fun aSongChosenMeanwhileStaysWhenThePlaceArrivesFromTheFirstRun() = runBlocking {
        /** Facade whose runs the case hands over one at a time. */
        val facade = SteppedFacade()
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** Engine that records every load. */
        val engine = ReportingAudioEngine()
        /** Controller holding the folder's two songs. */
        val controller = PlayerController(engine)
        /** Song the folder's place names. */
        val saved = Track(uri = "uri:$PLACE_PATH", displayPath = "Saved.flac")
        /** Song the person chooses meanwhile. */
        val chosen = Track(uri = "$FOLDER/document/chosen", displayPath = "Chosen.flac")
        controller.openLibrary(listOf(saved, chosen))
        /** The keeper, writing nowhere. */
        val keeper = LastPlaceKeeper({ _, _, _, _ -> }, { 0L }, { _, _ -> }, {})
        /** Request count before the person chose. */
        val requestAtStart: Int = controller.requestNumber
        /** The folder's place asked for before any run arrived. */
        val place = owner.lastPlaceOf(FOLDER)
        /** The restore waiting for the folder's answer. */
        val restore = async {
            FolderPlaceRestore(
                controller = controller,
                keeper = keeper,
                walkEnded = { false },
            ).apply(
                FolderPlaceQuestion(
                    folder = FOLDER,
                    read = StoredSessionRead(session = playSession(), sealedSelection = null),
                    answer = place,
                    openNow = { SelectionOpen.Unusable },
                    awaitOpen = { SelectionOpen.Unusable },
                    requestNumber = requestAtStart,
                ),
            )
        }
        controller.selectIndex(1)
        facade.hand(run(first = true, last = false))
        withTimeout(EARLY_WAIT_MILLIS) { restore.await() }
        assertEquals("only the chosen song loaded", listOf(chosen.uri to false), engine.loads)
        assertEquals(chosen.uri, controller.loadedUriSnapshot())
        owner.follow { null }
    }

    @Test(timeout = 10_000L)
    fun theLastSongStandsWithTheFirstSongsAfterOneRunOfRows() = runBlocking {
        /** Facade whose runs the case hands over one at a time. */
        val facade = SteppedFacade()
        /** Owner under test. */
        val owner: MusicFolderOwner = ownerOf(facade)
        /** Engine that records every load. */
        val engine = ReportingAudioEngine()
        /** Controller whose list is still growing. */
        val controller = PlayerController(engine)
        controller.beginLoad()
        /** The first song the growing list holds. */
        val first = Track(uri = "uri:first", displayPath = "first.flac")
        controller.reconcileLibrary(listOf(first), feedSearch = false)
        /** The folder's place asked for before any run arrived. */
        val place = owner.lastPlaceOf(FOLDER)
        /** Request count at the start of the load. */
        val requestAtStart: Int = controller.requestNumber
        /** Runs of rows handed over so far. */
        var runs = 0
        facade.hand(run(first = true, last = false))
        runs += 1
        FolderPlaceRestore(
            controller = controller,
            keeper = LastPlaceKeeper({ _, _, _, _ -> }, { 0L }, { _, _ -> }, {}),
            walkEnded = { false },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = StoredSessionRead(session = playSession(), sealedSelection = null),
                answer = place,
                openNow = { SelectionOpen.Unusable },
                awaitOpen = { SelectionOpen.Unusable },
                requestNumber = requestAtStart,
            ),
        )
        assertEquals("one run of rows was enough", 1, runs)
        assertEquals("only the first song stands in the list", 1, controller.uiState.queueSize)
        assertEquals("the last song loads with the first songs", listOf("uri:$PLACE_PATH" to false), engine.loads)
        assertEquals("uri:$PLACE_PATH", controller.loadedUriSnapshot())
        assertEquals(listOf(4.0), engine.seeks)
        owner.follow { null }
    }
}
