/**
 Required DOM element lookups for the player page.
 
 Each element the page needs is looked up once, with a type-safe selector
 map so every element carries its real DOM type.
 
 @module
 */

/**
 Map from required CSS selector to its element type.
 */
type RequiredElementBySelector = {
  /**
   Host element of the asciinema player.
   */
  '#player': HTMLDivElement;
  /**
   Status line reporting loading and playback state.
   */
  '#status': HTMLParagraphElement;
  /**
   Error panel shown for every failure, carrying the repository link.
   */
  '#error-panel': HTMLDivElement;
  /**
   Error message paragraph whose text is set through `textContent`.
   */
  '#error-message': HTMLParagraphElement;
  /**
   Real keyboard-focusable button that starts or pauses playback.
   */
  '#start': HTMLButtonElement;
  /**
   Button that copies the currently visible terminal rows.
   */
  '#copy': HTMLButtonElement;
  /**
   Fieldset grouping the speed buttons.
   */
  '#speed-controls': HTMLFieldSetElement;
  /**
   Live status line for the copy button's answer.
   */
  '#copy-status': HTMLParagraphElement;
};

/**
 Looks up one DOM element the page requires.
 
 @param selector - CSS selector of a required page element
 
 @returns the matching element
 
 @throws Error when the page has no element matching the selector
 */
function requireElement<Selector extends keyof RequiredElementBySelector,>(
  selector: Selector,
): RequiredElementBySelector[Selector] {
  /**
   Element matching the selector, or null when the page holds none.
   */
  const element = document.querySelector<RequiredElementBySelector[Selector]>(selector,);
  if (element === null) {
    throw new Error(`The page has no element matching ${selector}.`,);
  }
  return element;
}

/**
 Host element the player's DOM is mounted into.
 */
export const playerHost: HTMLDivElement = requireElement('#player',);

/**
 Status line reporting loading and playback state.
 */
export const statusLine: HTMLParagraphElement = requireElement('#status',);

/**
 Error panel shown for every failure, carrying the repository link.
 */
export const errorPanel: HTMLDivElement = requireElement('#error-panel',);

/**
 Error message paragraph whose text is set through `textContent`.
 */
export const errorMessage: HTMLParagraphElement = requireElement('#error-message',);

/**
 Real keyboard-focusable button that starts or pauses playback.
 */
export const startButton: HTMLButtonElement = requireElement('#start',);

/**
 Button that copies the currently visible terminal rows.
 */
export const copyButton: HTMLButtonElement = requireElement('#copy',);

/**
 Fieldset grouping the speed buttons.
 */
export const speedControls: HTMLFieldSetElement = requireElement('#speed-controls',);

/**
 Live status line for the copy button's answer.
 */
export const copyStatus: HTMLParagraphElement = requireElement('#copy-status',);

/**
 Speed buttons carrying their multiplier in `data-speed`.
 */
export const speedButtons: readonly HTMLButtonElement[] = [
  ...document.querySelectorAll<HTMLButtonElement>('button[data-speed]',),
];
