//! The unfolded Search page keeps the deck under its folder list, so a short window shows the button there too.
package dev.monochromatic.musicplayer

// What:     `Composable` marks a function that draws; `CompositionLocalProvider` hands a value down the tree.
// Why:      The page's header and list report to the same button holder the player page uses.
//
// In TS you'd write (pseudocode):
// ```ts
// <DeckButtonContext.Provider value={state}>{children}</DeckButtonContext.Provider>
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.unit.dp

/**
 * Puts [page] on the deck's stage when it has a docked deck at all, and draws it alone when it has none (the folded
 * cover's Search page), so no button appears where no deck stood.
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
    page: @Composable (slot: @Composable () -> Unit) -> Unit,
) {
    if (!hasDeck) {
        // `page { }` passes a slot that draws nothing: this page never draws it.
        page { }
        return
    }
    CompositionLocalProvider(LocalDeckButton provides state) {
        deckStage(
            state = state,
            dockShare = 0.5f,
            between = 0.dp,
            face = deckFaceOf(deck = model, failed = failed),
            modeText = modeLabelFor(model.mode, model.shuffleFolderLabel),
            onOccupied = { },
            deck = { transportDeck(model = model, actions = actions) },
            page = page,
        )
    }
}
