/**
 The theme toggle's memory.

 The head's inline script has already applied a stored choice before the first
 paint (see `src/lib/theme-storage.ts`); this module keeps the checkbox in step
 with that choice and writes it when the reader presses the toggle, so the next
 page opens in the scheme this one ended in.

 The checkbox is found by the id `theme-toggle`, which `src/component/theme-toggle.ts`
 documents as a cross-component dependency: `src/style/tokens.ts` inverts the
 tokens from `:root:has(#theme-toggle:checked)`, which is what keeps the toggle
 working for a page whose script has not run.
 */

import {
  THEME_ATTRIBUTE,
  THEME_INVERT_VALUE,
  THEME_STORAGE_KEY,
} from '../lib/theme-storage.ts';

//region Constants

/**
 Id of the theme toggle's checkbox, shared with its component.
 */
const TOGGLE_ID = 'theme-toggle';

/**
 The root element the theme tokens key off.
 */
const ROOT = document.documentElement;

//endregion Constants

//region Storage

/**
 Stores or forgets the reader's choice.

 A refused storage write leaves the current page inverted; only the memory of it
 is lost, so the refusal is reported rather than allowed to break the toggle.

 @param inverted - whether the reader chose the inverted scheme
 */
function remember(inverted: boolean,): void {
  try {
    if (inverted) {
      localStorage.setItem(
        THEME_STORAGE_KEY,
        THEME_INVERT_VALUE,
      );
      return;
    }
    localStorage.removeItem(THEME_STORAGE_KEY,);
  }
  catch (error) {
    console.warn(
      'Theme choice could not be stored:',
      error,
    );
  }
}

//endregion Storage

//region Toggle state

/**
 Applies and stores one toggle state.
 
 @param inverted - whether the reader chose the inverted scheme
 */
function apply(inverted: boolean,): void {
  if (inverted) {
    ROOT.setAttribute(
      THEME_ATTRIBUTE,
      THEME_INVERT_VALUE,
    );
  }
  else {
    ROOT.removeAttribute(THEME_ATTRIBUTE,);
  }
  remember(inverted,);
}

/**
 Wires the checkbox to the stored choice.
 */
function bindToggle(): void {
  /**
   The toggle's checkbox, or `null` on a page whose header carries none.
   */
  const toggle = ROOT.querySelector<HTMLInputElement>(`#${TOGGLE_ID}`);
  if (toggle === null)
    return;

  /**
   Whether the head's inline script found a stored inverted choice.
   */
  const startsInverted = ROOT.getAttribute(THEME_ATTRIBUTE,) === THEME_INVERT_VALUE;
  toggle.checked = startsInverted;
  toggle.addEventListener(
    'change',
    function onToggle() {
      apply(toggle.checked,);
    },
  );
}

//endregion Toggle state

bindToggle();
