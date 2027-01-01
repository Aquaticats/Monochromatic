//! The unfolded Search page keeps the deck under its folder list, so a short window shows the button there too.
package dev.monochromatic.musicplayer

// What:     `Composable` marks a function that draws; `CompositionLocalProvider` hands a value down the tree.
// Why:      The page's header and list report to the same button holder the player page uses.
//
// In TS you'd write (pseudocode):
// ```ts
// <DeckButtonContext.Provider value={state}>{children}</DeckButtonContext.Provider>
// ```
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.imePadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.PaneClearance
import dev.monochromatic.musicplayer.core.leftPaneClearance

/**
 * Puts [page] on the deck's stage when it has a docked deck at all, and draws it alone when it has none (the folded
 * cover's Search page), so no button appears where no deck stood. The deck stands where it stood in the page's left
 * column: clear of the crease, and above the keyboard.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckBesideSearch(props: { hasDeck: boolean; page: (slot: () => View) => View }): View
 * ```
 */
@Composable
internal fun deckBesideSearch(
    hasDeck: Boolean,
    state: DeckButtonState,
    model: TransportDeckModel,
    actions: TransportDeckActions,
    failed: Boolean,
    creaseWidthPx: Float?,
    page: @Composable (slot: @Composable () -> Unit) -> Unit,
) {
    if (!hasDeck) {
        // `page { }` passes a slot that draws nothing: this page never draws it.
        page { }
        return
    }
    /** Room the left column keeps free of the crease. */
    val clearance: PaneClearance = leftPaneClearance(
        creaseWidthPx = creaseWidthPx,
        density = LocalDensity.current.density,
    )
    CompositionLocalProvider(LocalDeckButton provides state) {
        deckStage(
            state = state,
            dockShare = 0.5f,
            // The same 16 dp canvas gap as the player's unfolded left pane above its docked deck.
            between = SECTION_GAP,
            face = deckFaceOf(deck = model, failed = failed),
            modeText = modeLabelFor(model.mode, model.shuffleFolderLabel),
            onOccupied = { },
            // On the unfolded Search page the deck and its round button come after the retained folder region (D76).
            deck = {
                paneClearanceProvider(clearance = clearance) {
                    transportDeck(
                        model = model,
                        actions = actions,
                        modifier = Modifier.unfoldedTraversalRegion(
                            index = UNFOLDED_SEARCH_DECK_TRAVERSAL_INDEX,
                        ),
                    )
                }
            },
            faceTraversalIndex = UNFOLDED_SEARCH_DECK_TRAVERSAL_INDEX,
            modifier = Modifier.imePadding(),
            paneEnd = clearance.endDp.dp,
            keyboard = WindowInsets.ime,
            page = page,
        )
    }
}
