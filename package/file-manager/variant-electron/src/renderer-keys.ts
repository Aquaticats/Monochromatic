/**
 Strip-wide keyboard model: Up/Down move the in-pane selection, Enter opens
 it, Left/Right move column focus, Backspace closes the focused pane,
 matching the GTK original's column navigation.
 
 @example
 ```ts
 installKeyboard({ session });
 ```
 
 @packageDocumentation
 */

import {
  openEntryFromEvent,
  renderAndReport,
  type RendererSession,
} from './session.js';
import {
  closePane,
  columnCount,
  firstPaneInColumn,
  focusPane,
  paneById,
} from './strip.js';

//region Selection and column movement

/**
 Moves the in-pane selection of the focused pane and reveals it.
 
 @param delta - Selection movement: -1 up, +1 down.
 
 @param session - Renderer session to mutate.
 
 @example
 ```ts
 moveSelection({ session, delta: 1 });
 ```
 */
function moveSelection(
  {
    delta,
    session,
  }: {
    readonly delta: number;
    readonly session: RendererSession;
  },
): void {
  /**
   Focused pane id captured before lookups.
   */
  const {active} = session.strip;

  if (active === undefined)
    return;

  /**
   Listing of the focused pane, absent for previews.
   */
  const listing = session.stores
    .listings
    .get(active,);

  if ((listing === undefined) || (listing.length === 0))
    return;

  /**
   Current selection index of the focused pane.
   */
  const current = session.stores
    .selections
    .get(active,)
    ?? 0;

  /**
   New selection clamped to the listing bounds.
   */
  const next = Math.min(
    listing.length - 1,
    Math.max(
      0,
      current + delta,
    ),
  );

  session.stores
    .selections
    .set(
    active,
    next,
    );
  renderAndReport({ session, },);
  session.stores
    .paneElements
    .get(active,)
    ?.querySelectorAll<HTMLElement>('.entry',)[next]
    ?.scrollIntoView({ block: 'nearest', },);
}

/**
 Column of the focused pane, defaulting to the leftmost when nothing is
 focused or the focus is stale.
 
 @param session - Renderer session to observe.
 
 @returns Focused column index.
 
 @example
 ```ts
 currentFocusColumn({ session });
 ```
 */
function currentFocusColumn({ session, }: { readonly session: RendererSession; },): number {
  /**
   Focused pane id captured before lookups.
   */
  const {active} = session.strip;

  if (active === undefined)
    return 0;

  /**
   Focused pane, or the not-found sentinel for a stale focus.
   */
  const pane = paneById({
    id: active,
    strip: session.strip,
  },);

  if ((typeof pane) === 'symbol')
    return 0;

  return pane.column;
}

/**
 Moves focus to the top pane of an adjacent column, matching the GTK
 original's Left/Right column navigation. An out-of-range move is ignored and
 reported unhandled, so focus stays untouched and the key is not consumed.
 
 @param delta - Column movement: -1 left, +1 right.
 
 @param session - Renderer session to mutate.
 
 @returns Whether a pane was focused by this move.
 
 @example
 ```ts
 moveColumnFocus({ session, delta: 1 });
 ```
 */
function moveColumnFocus(
  {
    delta,
    session,
  }: {
    readonly delta: number;
    readonly session: RendererSession;
  },
): boolean {
  /**
   Column of the focused pane, defaulting to the leftmost.
   */
  const currentColumn = currentFocusColumn({ session, },);

  /**
   Requested adjacent column before checking the strip bounds.
   */
  const targetColumn = currentColumn + delta;

  if ((targetColumn < 0) || (targetColumn >= columnCount({ strip: session.strip, },)))
    return false;

  /**
   Top pane of the target column, or the not-found sentinel.
   */
  const target = firstPaneInColumn({
    column: targetColumn,
    strip: session.strip,
  },);

  if ((typeof target) === 'symbol')
    return false;

  session.strip = focusPane({
    id: target.id,
    strip: session.strip,
  },);
  renderAndReport({ session, },);
  return true;
}

//endregion Selection and column movement

//region Open and close actions

/**
 Opens the focused pane's selected entry.
 
 @param session - Renderer session to mutate.
 
 @example
 ```ts
 openSelectedEntry({ session });
 ```
 */
function openSelectedEntry({ session, }: { readonly session: RendererSession; },): void {
  /**
   Focused pane id captured before lookups.
   */
  const {active} = session.strip;

  if (active === undefined)
    return;

  /**
   Listing of the focused pane, absent for previews.
   */
  const listing = session.stores
    .listings
    .get(active,);

  /**
   Selected entry of the focused pane.
   */
  const entry = listing?.[session.stores
    .selections
    .get(active,)
    ?? 0];

  if (entry === undefined)
    return;

  openEntryFromEvent({
    entry,
    forceDuplicate: false,
    paneId: active,
    session,
  },);
}

/**
 Closes the focused pane.
 
 @param session - Renderer session to mutate.
 
 @example
 ```ts
 closeActivePane({ session });
 ```
 */
function closeActivePane({ session, }: { readonly session: RendererSession; },): void {
  /**
   Focused pane id captured before the close.
   */
  const {active} = session.strip;

  if (active === undefined)
    return;

  session.strip = closePane({
    id: active,
    strip: session.strip,
  },);
  renderAndReport({ session, },);
}

//endregion Open and close actions

//region Key event target scope

/**
 Attribute a native control sets to let strip shortcuts handle its key
 events even while the control has focus.
 */
export const STRIP_SHORTCUTS_OPT_IN_ATTRIBUTE = 'data-strip-shortcuts';

/**
 Selector matching native interactive or editable controls that own their
 keyboard behavior.
 */
const NATIVE_CONTROL_SELECTOR = [
  'a[href]',
  'button',
  'input',
  'option',
  'select',
  'summary',
  'textarea',
  '[contenteditable=""]',
  '[contenteditable="plaintext-only"]',
  '[contenteditable="true"]',
  '[role="button"]',
  '[role="checkbox"]',
  '[role="combobox"]',
  '[role="link"]',
  '[role="listbox"]',
  '[role="menuitem"]',
  '[role="option"]',
  '[role="radio"]',
  '[role="slider"]',
  '[role="spinbutton"]',
  '[role="switch"]',
  '[role="tab"]',
  '[role="textbox"]',
].join(', ',);

/**
 Whether an event target carries the element selector API the target scope
 checks read.
 
 @param target - Key event target to classify.
 
 @returns Whether the target is a DOM element-like object.
 
 @example
 ```ts
 isElementTarget(event.target);
 ```
 */
function isElementTarget(target: unknown,): target is Element {
  return ((typeof target) === 'object')
    && (target !== null)
    && ('closest' in target)
    && (((typeof target.closest)) === 'function')
    && ('tagName' in target)
    && (((typeof target.tagName)) === 'string')
    && ('hasAttribute' in target)
    && (((typeof target.hasAttribute)) === 'function');
}

/**
 Whether one key event belongs to the strip's keyboard interaction context:
 a neutral document target, an element inside the strip, or a control that
 explicitly opted in; native controls keep their own keys.
 
 @param target - Key event target to classify.
 
 @returns Whether strip shortcuts may handle the event.
 
 @example
 ```ts
 isStripShortcutTarget(event.target);
 ```
 */
function isStripShortcutTarget(target: unknown,): boolean {
  if (!isElementTarget(target,))
    return true;

  /**
   Lower-case tag name of the event target.
   */
  const tagName = target.tagName
    .toLowerCase();

  if ((tagName === 'body') || (tagName === 'html'))
    return true;

  /**
   Closest strip container around the target.
   */
  const strip = target.closest<HTMLElement>('.strip',);

  if (!isElementTarget(strip,))
    return false;

  /**
   Closest native interactive or editable control around the target.
   */
  const control = target.closest<HTMLElement>(NATIVE_CONTROL_SELECTOR,);

  return (!isElementTarget(control,))
    || control.hasAttribute(STRIP_SHORTCUTS_OPT_IN_ATTRIBUTE,);
}

//endregion Key event target scope

//region Key dispatch and installation

/**
 Dispatches one keydown event through the strip keyboard model: a key the
 lookup names runs its action and is prevented unless the action returns
 `false` for an unhandled move; any other key is ignored.
 
 The parameter is the keydown event itself, not a wider `Event`: the
 listener a `keydown` registration receives is always a `KeyboardEvent`, so
 a runtime narrowing guard would only hide an event-plumbing defect.
 
 @param actions - Key-name to action lookup for the strip.
 
 @param event - Keydown event delivered to the strip listener.
 
 @example
 ```ts
 handleStripKey({ actions: {}, event });
 ```
 */
export function handleStripKey(
  {
    actions,
    event,
  }: {
    readonly actions: Readonly<Record<string, () => boolean>>;
    readonly event: KeyboardEvent;
  },
): void {
  if (!isStripShortcutTarget(event.target,))
    return;

  /**
   Action bound to the pressed key, when one exists.
   */
  const action = actions[event.key];

  if (action === undefined)
    return;

  if (!action())
    return;

  event.preventDefault();
}

/**
 Installs the strip-wide keyboard model on the global scope.
 
 @param session - Renderer session the keys mutate.
 
 @example
 ```ts
 installKeyboard({ session });
 ```
 */
export function installKeyboard({ session, }: { readonly session: RendererSession; },): void {
  /**
   Key-name to action lookup for the strip.
   */
  const actions: Readonly<Record<string, () => boolean>> = {
    ArrowDown: function selectionDown(): boolean {
      moveSelection({
        delta: 1,
        session,
      },);
      return true;
    },
    ArrowLeft: function columnLeft(): boolean {
      return moveColumnFocus({
        delta: -1,
        session,
      },);
    },
    ArrowRight: function columnRight(): boolean {
      return moveColumnFocus({
        delta: 1,
        session,
      },);
    },
    ArrowUp: function selectionUp(): boolean {
      moveSelection({
        delta: -1,
        session,
      },);
      return true;
    },
    Backspace: function closeFocused(): boolean {
      closeActivePane({ session, },);
      return true;
    },
    Enter: function openSelected(): boolean {
      openSelectedEntry({ session, },);
      return true;
    },
  };

  globalThis.addEventListener(
    'keydown',
    function handleStripKeyEvent(event: KeyboardEvent,): void {
      handleStripKey({
        actions,
        event,
      },);
    },
  );
}

//endregion Key dispatch and installation
