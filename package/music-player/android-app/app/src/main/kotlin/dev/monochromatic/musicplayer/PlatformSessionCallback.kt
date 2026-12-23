// The media session's policy for the system: which player commands a connecting controller is offered (the
// notification controller loses only the timeline read), and what a Play request resumes when the session holds no
// current track (the saved session's track and position, D86).

// What:     `package dev.monochromatic.musicplayer` puts this class beside `PlaybackService`, which installs it.
// Why:      Same package as the rule it applies, `platformCommandCodes`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.util.Log` pulls in Android's logger.
// Why:      The callback logs which controller got which timeline decision.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import androidx.annotation.OptIn` pulls in the annotation that acknowledges use of media3's
//           `@UnstableApi` members. Sibling: `kotlin.OptIn`, which is for Kotlin's own experimental markers.
// Why:      `onConnectAsync` and `isMediaNotificationController` are marked unstable, and lint rejects their use
//           without this acknowledgement.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OptIn } from "androidx/annotation"; // a decorator
// ```
import androidx.annotation.OptIn

// What:     `import androidx.media3.common.Player` pulls in `Player`, which owns `Player.Commands`.
// Why:      The callback builds the command set it hands back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Player } from "media3/common";
// ```
import androidx.media3.common.Player

// What:     `import androidx.media3.common.util.UnstableApi` pulls in the marker annotation for unstable media3 API.
// Why:      It is the argument of `@OptIn`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnstableApi } from "media3/common/util";
// ```
import androidx.media3.common.util.UnstableApi

// What:     `import androidx.media3.common.C` pulls in `C`, media3's bag of constants.
// Why:      An answer with nothing to resume reports `C.INDEX_UNSET` and `C.TIME_UNSET`, media3's own sentinels for "no
//           item" and "no position".
//
// In TS you'd write (pseudocode):
// ```ts
// import { C } from "media3/common";
// ```
import androidx.media3.common.C

// What:     `import androidx.media3.common.MediaItem` pulls in `MediaItem`, the one playable entry a controller hands a
//           player or reads back.
// Why:      A resumption answer is a list of `MediaItem`s, and the saved track becomes one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MediaItem } from "media3/common";
// ```
import androidx.media3.common.MediaItem

// What:     `import androidx.media3.session.MediaSession` pulls in `MediaSession`, which owns the `Callback`
//           interface, `ControllerInfo` and `ConnectionResult` used below.
// Why:      This class implements `MediaSession.Callback`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MediaSession } from "media3/session";
// ```
import androidx.media3.session.MediaSession

// What:     `import dev.monochromatic.musicplayer.core.Resumption` imports the closed set of resumption answers.
// Why:      The resumption callback turns one answer into the item list media3 plays.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Resumption } from "./core/PlaybackResumption";
// ```
import dev.monochromatic.musicplayer.core.Resumption

// What:     `import com.google.common.base.Function` pulls in Guava's single-argument function interface.
// Why:      `Futures.transform` takes this interface to turn one future's value into another.
//
// In TS you'd write (pseudocode):
// ```ts
// type Function<T, R> = (value: T) => R;
// ```
import com.google.common.base.Function

// What:     `import com.google.common.util.concurrent.Futures` pulls in Guava's `Futures` helpers.
//           `ListenableFuture` is Guava's promise type; `Futures.immediateFuture(x)` is an already-resolved one.
// Why:      `onConnectAsync` must return a `ListenableFuture`; the answer is known at once.
//
// In TS you'd write (pseudocode):
// ```ts
// // Promise.resolve(x)
// ```
import com.google.common.util.concurrent.Futures

// What:     `import com.google.common.util.concurrent.MoreExecutors` supplies Guava's direct executor.
// Why:      the transform of a completed answer runs on the thread that completes it, which is the main thread here.
//
// In TS you'd write (pseudocode):
// ```ts
// const directExecutor = (task: () => void) => task();
// ```
import com.google.common.util.concurrent.MoreExecutors

// What:     `import com.google.common.util.concurrent.ListenableFuture` pulls in Guava's promise type.
// Why:      It is the declared return type of `onConnectAsync`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Promise<ConnectionResult>
// ```
import com.google.common.util.concurrent.ListenableFuture

// What:     `private const val TAG` is a compile-time constant string, the log tag for this file.
// Why:      `Log.i(TAG, ...)` lines can be found with `adb logcat -s`.
//
// In TS you'd write (pseudocode):
// ```ts
// const TAG = "PlatformSessionCallback";
// ```
/** Log tag of this file. */
private const val TAG: String = "PlatformSessionCallback"

// What:     `internal const val NO_RESUMPTION_MEDIA_URI` names the invented offered item that stands for "nothing to
//           resume".
// Why:      media3 still calls `play()` after an empty resumption answer; this item makes media3 offer it first, so
//           BrainPlayer can ignore that follow-up play after a pause or tap won.
//
// In TS you'd write (pseudocode):
// ```ts
// const NO_RESUMPTION_MEDIA_URI = "monochromatic://no-resumption";
// ```
/** Invented offered-item URI that makes media3 announce an empty resumption before its follow-up play. */
internal const val NO_RESUMPTION_MEDIA_URI: String = "monochromatic://no-resumption"

// What:     `private const val MILLIS_PER_SEC: Double = 1000.0` is the number of milliseconds in one second, as a
//           64-bit float (the sibling `Long` would lose a fractional second before the conversion).
// Why:      The session is saved in seconds and media3's `MediaItemsWithStartPosition` takes milliseconds, so an answer
//           converts once with this constant.
//
// In TS you'd write (pseudocode):
// ```ts
// const MILLIS_PER_SEC = 1000.0;
// ```
/** Milliseconds in one second, as the float that keeps a fractional second. */
private const val MILLIS_PER_SEC: Double = 1000.0

// What:     `class PlatformSessionCallback(private val savedSession: SavedSessionResumption) : MediaSession.Callback {
//           ... }` declares a class that implements the `MediaSession.Callback` interface (the `:` after the
//           constructor list means "extends or implements"), holding the app's answer to a Play request as its one
//           dependency. `private val` on the constructor parameter makes it also a private read-only field. media3
//           calls the callback when a controller connects, and when a Play request reaches a session holding no current
//           track. `@OptIn(UnstableApi::class)` acknowledges the unstable media3 members it uses.
// Why:      The system notification controller, which media3 connects for the platform session, gets every command
//           except the timeline read. That makes media3 skip converting the whole playing queue to the platform
//           queue on each timeline change, the measured cost of a 10 000-track queue. Android Auto, Wear and other
//           controllers that read the platform queue see no queue. The same object answers playback resumption, which
//           media3 asks the session callback of a restarted service holding nothing.
// Gotcha:   `onConnectAsync` and `onPlaybackResumption` are the two overridden callbacks; every other one keeps
//           media3's default.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlatformSessionCallback implements MediaSessionCallback {
//   constructor(private readonly savedSession: SavedSessionResumption) {}
//   onConnectAsync(session, controller): Promise<ConnectionResult> { ... }
//   onPlaybackResumption(session, controller, isForPlayback): Promise<MediaItemsWithStartPosition> { ... }
// }
// ```
/**
 * Connection policy for the media session (the notification controller does not read the timeline) and the answer to a
 * Play request that finds no current track.
 *
 * @param savedSession app's answer to "what does this Play request resume?", which reads the saved session
 */
@OptIn(UnstableApi::class)
class PlatformSessionCallback(private val savedSession: SavedSessionResumption) : MediaSession.Callback {
    /** Answers a connecting controller with media3's default commands, minus the timeline read for the notification. */
    override fun onConnectAsync(
        session: MediaSession,
        controller: MediaSession.ControllerInfo,
    ): ListenableFuture<MediaSession.ConnectionResult> {
        // What:     `session.isMediaNotificationController(controller)` is true for the controller media3 connects
        //           for the system notification and the platform session.
        // Why:      Only that controller decides what the platform session publishes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isNotification = session.isMediaNotificationController(controller);
        // ```
        /** Whether the connecting controller is the one that feeds the platform session. */
        val isNotification: Boolean = session.isMediaNotificationController(controller)
        // What:     `AcceptedResultBuilder(session, controller).build()` makes media3's default answer for this
        //           controller (every command for a trusted one, read-only for an untrusted one).
        // Why:      Keeps today's behaviour for every command except the one the rule removes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const defaults = new AcceptedResultBuilder(session, controller).build();
        // ```
        /** The answer media3 gives when no rule applies. */
        val defaults: MediaSession.ConnectionResult =
            MediaSession.ConnectionResult.AcceptedResultBuilder(session, controller).build()
        if (!isNotification) {
            Log.i(TAG, "onConnectAsync notification=false: default commands")
            return Futures.immediateFuture(defaults)
        }
        // What:     `Player.Commands.Builder()` collects command codes; `add(code)` adds one. The loop copies every
        //           default command except the ones the rule drops. `commands.get(index)` reads the code at a
        //           position and `size()` is the count.
        // Why:      Hand media3 the reduced command set for the notification controller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const builder = new Commands.Builder();
        // for (let i = 0; i < offered.size(); i++) {
        //   if (keepsPlatformCommand(true, offered.get(i))) builder.add(offered.get(i));
        // }
        // ```
        /** The default commands of the notification controller. */
        val offered: Player.Commands = defaults.availablePlayerCommands
        /** Collects the commands that stay. */
        val kept: Player.Commands.Builder = Player.Commands.Builder()
        for (index in 0 until offered.size()) {
            if (keepsPlatformCommand(isMediaNotificationController = true, code = offered.get(index))) {
                kept.add(offered.get(index))
            }
        }
        Log.i(TAG, "onConnectAsync notification=true: offered=${offered.size()}")
        /** The answer for the notification controller: defaults with the reduced player commands. */
        val reduced: MediaSession.ConnectionResult =
            MediaSession.ConnectionResult.AcceptedResultBuilder(session, controller)
                .setAvailablePlayerCommands(kept.build())
                .build()
        return Futures.immediateFuture(reduced)
    }

    // What:     `override fun onPlaybackResumption(session: MediaSession, controller: MediaSession.ControllerInfo,
    //           isForPlayback: Boolean): ListenableFuture<MediaSession.MediaItemsWithStartPosition>` overrides media3's
    //           resumption hook. `MediaItemsWithStartPosition` is media3's record of "these items, start at this index
    //           and this position"; `isForPlayback` says whether playback follows or only the item's metadata is
    //           wanted.
    // Why:      media3 calls this instead of `player.play()` when a Play request reaches a session whose player holds
    //           no current item, which is exactly the state of a playback service the system has just restarted (D86
    //           wants the saved folder, track and position back). Its default answer is a failed future, so without
    //           this override the media Play key starts nothing.
    // Gotcha:   media3 only asks when the player offers `COMMAND_GET_CURRENT_MEDIA_ITEM` and `COMMAND_SET_MEDIA_ITEM`
    //           or `COMMAND_CHANGE_MEDIA_ITEMS`; `BrainPlayer` advertises the first two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onPlaybackResumption(session, controller, isForPlayback) {
    //   const answer = this.savedSession.answer(isForPlayback);
    //   return Promise.resolve(startPositionFor(answer));
    // }
    // ```
    /**
     *           Answers a Play request that found no current track with the saved track and position, or with an empty
     *           answer when there is nothing to resume. The track itself was loaded paused by the app's answer, so the
     *           play media3 sends next starts it from the saved second.
     */
    override fun onPlaybackResumption(
        session: MediaSession,
        controller: MediaSession.ControllerInfo,
        isForPlayback: Boolean,
    ): ListenableFuture<MediaSession.MediaItemsWithStartPosition> {
        // What:     `val answerFuture: ListenableFuture<Resumption> = savedSession.answerAsync(startPlayback =
        //           isForPlayback)` asks the app for the answer, which may wait off the main thread for a locked cache.
        // Why:      The app restores the track only when playback is wanted, and the wait never blocks the main thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answerFuture: Promise<Resumption> = this.savedSession.answerAsync(isForPlayback);
        // ```
        /** Future of what the request resumes, or why it resumes nothing. */
        val answerFuture: ListenableFuture<Resumption> = savedSession.answerAsync(startPlayback = isForPlayback)
        // What:     `Log.i(TAG, "onPlaybackResumption playback=...")` records that media3 asked, and whether audio was
        //           wanted; `${isForPlayback}` interpolates the boolean.
        // Why:      The device log then shows the resumption path ran, which is what the pixel-run report lacked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.info(`[${TAG}] onPlaybackResumption playback=${isForPlayback}`);
        // ```
        Log.i(TAG, "onPlaybackResumption playback=$isForPlayback")
        // What:     `Futures.transform(answerFuture, Function { answer -> startPositionFor(answer) },
        //           directExecutor())` turns the future answer into media3's item list when it completes.
        // Why:      media3 waits for the item list, so the wait for a locked cache passes through this future.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answerFuture.then(answer => startPositionFor(answer));
        // ```
        return Futures.transform(
            answerFuture,
            Function<Resumption, MediaSession.MediaItemsWithStartPosition> { answer ->
                mediaItemsForResumption(answer)
            },
            MoreExecutors.directExecutor(),
        )
    }
}

// What:     `internal fun mediaItemsForResumption(answer)` maps one resumption answer to what media3 is offered,
//           returning the invented marker item for the two "nothing to resume" answers.
// Why:      media3 calls `play()` after any resumption answer; offering the marker first lets BrainPlayer observe the
//           empty resumption and ignore that play when a newer pause or tap already won.
//
// In TS you'd write (pseudocode):
// ```ts
// function mediaItemsForResumption(answer: Resumption) {
//   return answer.kind === "resume" ? startPositionFor(answer)
//     : { mediaItems: [markerItem], startIndex: 0, startPositionMs: 0 };
// }
// ```
@OptIn(UnstableApi::class)
/** The offered item list for [answer]: the saved track, or the marker item of an empty resumption. */
internal fun mediaItemsForResumption(answer: Resumption): MediaSession.MediaItemsWithStartPosition = when (answer) {
    is Resumption.Resume -> startPositionFor(answer)
    Resumption.NothingSaved, is Resumption.SavedTrackGone -> MediaSession.MediaItemsWithStartPosition(
        listOf(MediaItem.fromUri(NO_RESUMPTION_MEDIA_URI)),
        0,
        0L,
    )
}

// What:     `internal fun startPositionFor(answer: Resumption): MediaSession.MediaItemsWithStartPosition` turns one
//           resumption answer into media3's item list plus start index and start position in milliseconds.
// Why:      media3 needs all three together, and the two "resume nothing" answers are spelled with its own sentinels so
//           it changes nothing on the player instead of failing. `internal` rather than `private` so the unit test
//           beside this file pins the mapping without building a media session.
// Gotcha:   A list with one item and `startIndex` 0 makes media3 set that one item; an empty list with `C.INDEX_UNSET`
//           leaves the player as it is, which is what "nothing to resume" must do.
//
// In TS you'd write (pseudocode):
// ```ts
// function startPositionFor(answer: Resumption): MediaItemsWithStartPosition {
//   switch (answer) {
//           case "resume": return { mediaItems: [item(answer.uri)], startIndex: 0, startPositionMs: answer.positionSecs
//           * 1000 }; default: return { mediaItems: [], startIndex: C.INDEX_UNSET, startPositionMs: C.TIME_UNSET };
//   }
// }
// ```
// What:     `@OptIn(UnstableApi::class)` is an ANNOTATION on the function below; it acknowledges that the media3
//           members used inside it are experimental, as the class above does for its own uses.
// Why:      `MediaItemsWithStartPosition` is marked `@UnstableApi`, and Android lint fails the build on its use
//           without this acknowledgement (lint error `UnsafeOptInUsageError`).
// Gotcha:   The class's own `@OptIn` does NOT cover a top-level function; the acknowledgement belongs on each
//           declaration that needs it.
//
// In TS you'd write (pseudocode):
// ```ts
// // @OptIn(UnstableApi) applied to the function declaration
// ```
@OptIn(UnstableApi::class)
/** The item list media3 should hold for [answer]: the saved track at its saved second, or nothing at all. */
internal fun startPositionFor(answer: Resumption): MediaSession.MediaItemsWithStartPosition = when (answer) {
    // What:     `is Resumption.Resume -> MediaSession.MediaItemsWithStartPosition(mediaItems = listOf(
    //           MediaItem.fromUri(answer.uri)), startIndex = 0, startPositionMs = (answer.positionSecs *
    //           MILLIS_PER_SEC).toLong())` is the arm for a real saved track: `listOf(...)` builds a one-element list,
    //           `MediaItem.fromUri(...)` makes media3's item for a content URI, `0` is that item's index, and
    //           `.toLong()` truncates the float milliseconds to the 64-bit integer media3 takes.
    // Why:      media3 sets this one item on the player and starts it at the saved second; the app already loaded the
    //           same track paused, so the two agree on what is playing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    //           { mediaItems: [MediaItem.fromUri(answer.uri)], startIndex: 0, startPositionMs:
    //           Math.trunc(answer.positionSecs * MILLIS_PER_SEC) }
    // ```
    is Resumption.Resume -> MediaSession.MediaItemsWithStartPosition(
        listOf(MediaItem.fromUri(answer.uri)),
        0,
        (answer.positionSecs * MILLIS_PER_SEC).toLong(),
    )
    // What:     `Resumption.NothingSaved, is Resumption.SavedTrackGone ->` is ONE arm holding both "nothing to resume"
    //           variants, separated by a comma, with the same body after the arrow.
    // Why:      media3 treats them the same way: no item, no start, so the player is untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "nothingSaved": case "savedTrackGone":
    // ```
    Resumption.NothingSaved, is Resumption.SavedTrackGone -> MediaSession.MediaItemsWithStartPosition(
        // What:     `emptyList()` is the shared empty read-only list, media3's "no items offered".
        // Why:      An empty answer leaves the player with nothing to set, so the request resumes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // []
        // ```
        emptyList(),
        // What:     `C.INDEX_UNSET` is media3's sentinel index meaning "no item named".
        // Why:      media3 reads it as "start at the player's default index", which with no items changes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // C.INDEX_UNSET
        // ```
        C.INDEX_UNSET,
        // What:     `C.TIME_UNSET` is media3's sentinel position meaning "no position named".
        // Why:      Paired with `C.INDEX_UNSET`, it means "no start position", so nothing is seeked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // C.TIME_UNSET
        // ```
        C.TIME_UNSET,
    )
}
