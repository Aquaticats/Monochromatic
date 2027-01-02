package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme, so their text and controls look as on a phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.SideEffect` writes the window property after composition as the app host does.
// Why: the real host hands its route to the generated window from a side effect after the screen composes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect, useState } from 'react';
// ```
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.ui.test.*` drives real presses and assertions on the drawn screen.
// Why: the test acts as a listener and checks what is drawn and what TalkBack receives after a hide and re-show.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
// What: the generated window and state written from `reshown_component.slint`.
// Why: the test renders the exact Kotlin the generator wrote for a component with a Rectangle root.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReshownComponent, ReshownComponentState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ReshownComponent
import dev.monochromatic.composeslints.screens.ReshownComponentState
// What: `org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: the generated window is drawn and driven on Robolectric's Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, Rule, Test, runWith } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedReshownComponentTest` checks what a listener meets when a component hides and shows again.
// Why: a component with a Rectangle root must draw its buttons and give them their screen-reader node and press
// again after its `visible` property goes false and then true.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated reshown component', () => { it('comes back when shown again', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedReshownComponentTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads the real semantics tree and presses the drawn button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `aHiddenComponentWithARectangleRootComesBackWhenShownAgain` hides and re-shows the action row.
    // Why: the player's header actions vanished for good after Search was opened and closed; the button must leave
    // the screen while hidden and come back to it, to TalkBack and to a listener's press when shown again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a hidden component with a Rectangle root comes back when shown again', () => { ... });
    // ```
    @Test
    fun aHiddenComponentWithARectangleRootComesBackWhenShownAgain() {
        // The generated state whose `show-actions` property drives the component's visibility.
        val state = ReshownComponentState()
        // The host's own visibility value, written into the window property from a side effect as the app writes its route.
        val shown = mutableStateOf(true)
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                val visibleNow = shown.value
                SideEffect {
                    if (state.showActions.value != visibleNow) {
                        state.showActions.set(visibleNow)
                    }
                }
                ReshownComponent(state)
            }
        }
        // Wait for the first composition and layout to settle.
        rule.waitForIdle()
        // The shown button is on the screen and in the screen-reader tree.
        rule.onNodeWithContentDescription("Search music").assertExists()
        // Hide the component.
        rule.runOnIdle {
            shown.value = false
        }
        rule.waitForIdle()
        // The hidden button is gone from the screen and from the screen-reader tree.
        rule.onNodeWithContentDescription("Search music").assertDoesNotExist()
        // Other parts of the window redraw while the component stays hidden, as the page fade animates in the player.
        rule.runOnIdle {
            state.tick.set(1)
        }
        rule.waitForIdle()
        rule.runOnIdle {
            state.tick.set(2)
        }
        rule.waitForIdle()
        // Show the component again.
        rule.runOnIdle {
            shown.value = true
        }
        rule.waitForIdle()
        // The button is drawn again and has its screen-reader node again.
        rule.onNodeWithContentDescription("Search music").assertExists()
        // A real press reaches the component's callback again.
        rule.onNodeWithContentDescription("Search music").performClick()
        rule.waitForIdle()
        assertEquals("presses after the row was shown again", 1, state.presses.value)
    }
}
