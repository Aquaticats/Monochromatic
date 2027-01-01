/**
 Copying the visible terminal text to the reader's clipboard.
 
 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  setCopyStatus,
} from './ui.ts';

/**
 Copies the currently visible terminal rows to the clipboard.
 
 @internal
 */
export async function copyVisibleText(): Promise<void> {
  /**
   Visible terminal row elements of the player's text layer.
   */
  const rows = [
    ...document.querySelectorAll<HTMLElement>('pre.ap-term-text .ap-row',),
  ];
  /**
   Joined text of the visible terminal rows.
   */
  const text = rows
    .map(function rowText(row: HTMLElement,): string {
      return row.textContent ?? '';
    },)
    .join('\n',)
    .trimEnd();
  if (text.length === 0) {
    setCopyStatus({ text: 'No terminal text is visible to copy yet.', },);
    return;
  }
  try {
    await globalThis.navigator
      .clipboard
      .writeText(text,);
    setCopyStatus({ text: 'Copied the visible terminal text.', },);
  }
  catch (error) {
    setCopyStatus({
      text: `The terminal text could not be copied: ${caughtValueText(error,)}`,
    },);
  }
}
