//! The generated round button's classes wait until a short window shows the button.
package dev.monochromatic.musicplayer.wiring

// What:     `androidx.compose.ui.test.junit4.v2.createComposeRule` gives the case an empty activity to draw in.
// Why:      The case renders the real player screen in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render } from '@testing-library/react';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp

// What:     `dev.monochromatic.musicplayer.*` brings in the real player screen and its actions.
// Why:      The case drives the production screen, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerContent, PlayerContentActions } from 'dev.monochromatic.musicplayer';
// ```
import dev.monochromatic.musicplayer.DeckButtonState
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `org.junit.*` brings in the assertions, the rule and the test annotations.
// Why:      One case renders the screen once, checks the class loader and ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from "test";
// ```
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `GENERATED_BUTTON_CLASSES` names the generated classes that belong to the round button.
// Why:      The card is composed only while a short window shows it, so none of these is needed in a tall window.
//
// In TS you'd write (pseudocode):
// ```ts
// const GENERATED_BUTTON_CLASSES = [
//   'dev.monochromatic.musicplayer.generated.DeckAsAButtonKt',
//   'dev.monochromatic.musicplayer.generated.DeckAsAButtonState',
// ];
// ```
private val GENERATED_BUTTON_CLASSES: List<String> = listOf(
    "dev.monochromatic.musicplayer.generated.DeckAsAButtonKt",
    "dev.monochromatic.musicplayer.generated.DeckAsAButtonState",
    "dev.monochromatic.musicplayer.generated.RoundButtonFaceKt",
    "dev.monochromatic.musicplayer.generated.RoundButtonFaceState",
    "dev.monochromatic.musicplayer.generated.RoundButtonMeasureKt",
    "dev.monochromatic.musicplayer.generated.RoundButtonMeasureState",
    "dev.monochromatic.musicplayer.generated.QuarterLetterKt",
    "dev.monochromatic.musicplayer.generated.QuarterLetterState",
    "dev.monochromatic.musicplayer.generated.QuarterMarkKt",
    "dev.monochromatic.musicplayer.generated.QuarterMarkState",
    "dev.monochromatic.musicplayer.generated.QuarterMarks",
)
// `DeckLabels` is not in this list: the player panel itself reads it in a tall window, so only the round
// button's own classes wait for the first short window.

// What:     `class DeckButtonFirstShowWiringTest` groups the case of what the first short window loads.
// Why:      The generated button's startup cost belongs to the first short window, never to a tall one.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the first short window", () => { /* one case rendered with a test renderer */ });
// ```
/**
 * Renders [playerContent] on a sandbox class loader of its own through [Config.instrumentedPackages] and checks that no
 * generated button class is loaded until a short window shows the button.
 */
@RunWith(RobolectricTestRunner::class)
@Config(
    qualifiers = "w411dp-h891dp-mdpi",
    instrumentedPackages = ["dev.monochromatic.musicplayer.generated.buttonfirstshowprobe"],
)
class DeckButtonFirstShowWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Height of the window's content in dp, starting tall so the deck itself is shown. */
    private var heightDp by mutableStateOf(891)

    // What:     `private fun isLoaded(className)` asks the sandbox class loader whether it loaded one class.
    // Why:      `findLoadedClass` reports only classes already loaded, without loading the requested one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isLoaded = (className: string): boolean =>
    //   ClassLoader.class.getDeclaredMethod("findLoadedClass", String.class).invoke(loader, className) != null;
    // ```
    /** True when the test sandbox class loader has already loaded [className]. */
    private fun isLoaded(className: String): Boolean {
        /** The sandbox class loader that loaded this test and the app classes. */
        val loader: ClassLoader = requireNotNull(DeckButtonFirstShowWiringTest::class.java.classLoader)
        /** The protected class loader lookup, opened to unnamed modules by the test task's JVM flags. */
        val findLoaded = ClassLoader::class.java.getDeclaredMethod("findLoadedClass", String::class.java)
        findLoaded.isAccessible = true
        return findLoaded.invoke(loader, className) != null
    }

    // What:     `@Test fun noGeneratedButtonClassIsLoadedBeforeTheButtonIsShown()` draws a tall window, checks the
    //           classes are absent, then shortens it and checks they arrive.
    // Why:      The generated state is created only inside the card's subcomposition, so a tall window must not load
    //           or initialize any generated button class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no generated button class is loaded before the button is shown", () => {
    //   render(tallScreen); expect(isLoaded(buttonClass)).toBe(false);
    //   shrink(); expect(isLoaded(buttonStateClass)).toBe(true);
    // });
    // ```
    /** Confirms the generated button classes load only when a short window shows the button. */
    @Test
    fun noGeneratedButtonClassIsLoadedBeforeTheButtonIsShown() {
        /** State holder the player screen uses for its button. */
        val state = DeckButtonState(restoredShort = null, restoredOpen = false)
        /** Invented player content with one playing song. */
        val model = PlayerContentModel(
            sections = emptyList(),
            currentFolder = "Harbour",
            folderTitle = "Harbour",
            entries = flatPage(8),
            deck = TransportDeckModel(
                title = "Night Tide",
                subtitle = "1 of 8",
                positionSec = 0.0,
                durationSec = 100.0,
                playing = true,
                mode = PlaybackMode.IN_ORDER,
                shuffleFolderLabel = "Harbour",
                folderLabel = "Harbour",
            ),
            libraryName = "Music",
            folderOpen = true,
        )
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.fillMaxWidth().height(heightDp.dp)) {
                    playerContent(
                        model = model,
                        pickerOpen = false,
                        actions = PlayerContentActions(
                            onToggleFolderPicker = { },
                            onSelectFolder = { },
                            onOpen = { },
                            onSettings = { },
                            onPlay = { },
                            deck = TransportDeckActions({ }, { }, { }, { }, { }),
                        ),
                        deckButton = state,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        for (className in GENERATED_BUTTON_CLASSES) {
            assertFalse("$className is not loaded in a tall window", isLoaded(className))
        }
        composeTestRule.runOnIdle { heightDp = 430 }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(1_000L)
        composeTestRule.waitForIdle()
        assertTrue(
            "the generated button state loads when the button is shown",
            isLoaded("dev.monochromatic.musicplayer.generated.DeckAsAButtonState"),
        )
    }
}
