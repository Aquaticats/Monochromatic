package dev.monochromatic.musicplayer

import androidx.media3.common.Player
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The notification controller loses only the timeline read, so media3 publishes no platform queue. */
class PlatformCommandPolicyTest {
    /** Commands the app advertises that the platform session needs for transport, position and metadata. */
    private val others: List<Int> = listOf(
        Player.COMMAND_PLAY_PAUSE,
        Player.COMMAND_PREPARE,
        Player.COMMAND_STOP,
        Player.COMMAND_SEEK_TO_NEXT,
        Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM,
        Player.COMMAND_SEEK_TO_PREVIOUS,
        Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
        Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM,
        Player.COMMAND_SEEK_TO_MEDIA_ITEM,
        Player.COMMAND_GET_CURRENT_MEDIA_ITEM,
        Player.COMMAND_GET_METADATA,
        Player.COMMAND_SET_REPEAT_MODE,
        Player.COMMAND_SET_SHUFFLE_MODE,
    )

    @Test
    fun theNotificationControllerLosesTheTimelineRead() {
        assertFalse(keepsPlatformCommand(isMediaNotificationController = true, code = Player.COMMAND_GET_TIMELINE))
    }

    @Test
    fun theNotificationControllerKeepsEveryOtherCommand() {
        for (code in others) {
            assertTrue("command $code", keepsPlatformCommand(isMediaNotificationController = true, code = code))
        }
    }

    /** Every command code media3-common 1.11.1 defines as a `Player.COMMAND_*` constant. */
    private val definedCommands: List<Int> = listOf(
        Player.COMMAND_PLAY_PAUSE,
        Player.COMMAND_PREPARE,
        Player.COMMAND_STOP,
        Player.COMMAND_SEEK_TO_DEFAULT_POSITION,
        Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM,
        Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
        Player.COMMAND_SEEK_TO_PREVIOUS,
        Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM,
        Player.COMMAND_SEEK_TO_NEXT,
        Player.COMMAND_SEEK_TO_MEDIA_ITEM,
        Player.COMMAND_SEEK_BACK,
        Player.COMMAND_SEEK_FORWARD,
        Player.COMMAND_SET_SPEED_AND_PITCH,
        Player.COMMAND_SET_SHUFFLE_MODE,
        Player.COMMAND_SET_REPEAT_MODE,
        Player.COMMAND_GET_CURRENT_MEDIA_ITEM,
        Player.COMMAND_GET_TIMELINE,
        Player.COMMAND_GET_METADATA,
        Player.COMMAND_SET_PLAYLIST_METADATA,
        Player.COMMAND_CHANGE_MEDIA_ITEMS,
        Player.COMMAND_GET_AUDIO_ATTRIBUTES,
        Player.COMMAND_GET_VOLUME,
        Player.COMMAND_GET_DEVICE_VOLUME,
        Player.COMMAND_SET_VOLUME,
        Player.COMMAND_SET_DEVICE_VOLUME,
        Player.COMMAND_ADJUST_DEVICE_VOLUME,
        Player.COMMAND_SET_VIDEO_SURFACE,
        Player.COMMAND_GET_TEXT,
        Player.COMMAND_SET_TRACK_SELECTION_PARAMETERS,
        Player.COMMAND_GET_TRACKS,
        Player.COMMAND_SET_MEDIA_ITEM,
        Player.COMMAND_RELEASE,
        Player.COMMAND_SET_DEVICE_VOLUME_WITH_FLAGS,
        Player.COMMAND_ADJUST_DEVICE_VOLUME_WITH_FLAGS,
        Player.COMMAND_SET_AUDIO_ATTRIBUTES,
    )

    @Test
    fun theNotificationControllerKeepsTheCurrentItemReadAndTheSeekCommands() {
        assertTrue(keepsPlatformCommand(isMediaNotificationController = true, code = Player.COMMAND_GET_CURRENT_MEDIA_ITEM))
        assertTrue(keepsPlatformCommand(isMediaNotificationController = true, code = Player.COMMAND_SEEK_TO_NEXT))
        assertTrue(keepsPlatformCommand(isMediaNotificationController = true, code = Player.COMMAND_SEEK_TO_PREVIOUS))
        assertTrue(keepsPlatformCommand(isMediaNotificationController = true, code = Player.COMMAND_SEEK_TO_MEDIA_ITEM))
    }

    @Test
    fun anotherControllerKeepsTheTimelineRead() {
        assertTrue(keepsPlatformCommand(isMediaNotificationController = false, code = Player.COMMAND_GET_TIMELINE))
    }

    @Test
    fun anotherControllerKeepsEveryOtherCommand() {
        for (code in others) {
            assertTrue("command $code", keepsPlatformCommand(isMediaNotificationController = false, code = code))
        }
    }

    @Test
    fun everyDefinedCommandCodeButTheTimelineReadIsKeptForTheNotificationController() {
        val dropped = definedCommands.filter { code ->
            !keepsPlatformCommand(isMediaNotificationController = true, code = code)
        }
        assertTrue("dropped $dropped", dropped == listOf(Player.COMMAND_GET_TIMELINE))
    }

    @Test
    fun noCommandCodeIsDroppedForAnotherController() {
        val dropped = definedCommands.filter { code ->
            !keepsPlatformCommand(isMediaNotificationController = false, code = code)
        }
        assertTrue("dropped $dropped", dropped.isEmpty())
    }
}
