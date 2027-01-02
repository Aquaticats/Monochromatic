package dev.monochromatic.musicplayer

import android.content.res.Configuration
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/**
 * Turning or folding the screen keeps the window that is there.
 *
 * Android otherwise ends the activity and builds it again. On a Galaxy Tab S4 that took three times as long as the app
 * drawn by hand needed, in which the same happened.
 */
@RunWith(RobolectricTestRunner::class)
class TurningKeepsTheWindowTest {
    /** Starts the player, changes the device's settings by [change], and answers the activity before and after. */
    private fun activityBeforeAndAfter(change: Configuration.() -> Unit): Pair<MainActivity, MainActivity> {
        val controller = Robolectric.buildActivity(MainActivity::class.java).create().start()
        /** The activity that was started. */
        val before: MainActivity = controller.get()
        controller.configurationChange(Configuration(before.resources.configuration).apply(change))
        return before to controller.get()
    }

    /** A turned screen swaps its width and height. */
    @Test
    fun turningTheScreenKeepsTheActivity() {
        val (before, after) = activityBeforeAndAfter {
            /** Width before the turn, which becomes the height. */
            val width: Int = screenWidthDp
            screenWidthDp = screenHeightDp
            screenHeightDp = width
            orientation = if (orientation == Configuration.ORIENTATION_LANDSCAPE) {
                Configuration.ORIENTATION_PORTRAIT
            } else {
                Configuration.ORIENTATION_LANDSCAPE
            }
        }
        assertSame("the activity survives a turn", before, after)
    }

    /** An unfolded phone has another width, another smallest width and another class of screen. */
    @Test
    fun unfoldingThePhoneKeepsTheActivity() {
        val (before, after) = activityBeforeAndAfter {
            screenWidthDp *= 2
            smallestScreenWidthDp = minOf(screenWidthDp, screenHeightDp)
            screenLayout = (screenLayout and Configuration.SCREENLAYOUT_SIZE_MASK.inv()) or Configuration.SCREENLAYOUT_SIZE_LARGE
        }
        assertSame("the activity survives an unfolding", before, after)
    }

    /** The dark theme has resources of its own, so Android builds the activity again: this shows the test can tell. */
    @Test
    fun aChangeOfTheDarkThemeStillBuildsTheActivityAgain() {
        val (before, after) = activityBeforeAndAfter {
            /** The other theme than the one in use. */
            val other: Int = if (uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES) {
                Configuration.UI_MODE_NIGHT_NO
            } else {
                Configuration.UI_MODE_NIGHT_YES
            }
            uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or other
        }
        assertNotSame("the activity is built again for the other theme", before, after)
    }
}
