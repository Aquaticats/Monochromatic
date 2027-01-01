/**
 Removing color and text-style changes from terminal output as it arrives, so
 a scenario waits for the words a viewer reads, whatever color they have.

 Only color and style changes go, and erasing within the row, which leaves the
 cursor where it is: `grep` writes both around a match. Cursor moves and other
 control sequences stay, because text on both sides of a cursor move need not
 stand together on the screen.
 */

/**
 Escape character that starts a control sequence.
 */
const ESCAPE = '\u001B';

/**
 Character that follows the escape in every color or style change.
 */
const SEQUENCE_OPEN = '[';

/**
 Character that ends a color or style change.
 */
const COLOR_CHANGE_END = 'm';

/**
 Character that ends an erase within the row.
 */
const ROW_ERASE_END = 'K';

/**
 Whether a character may stand between the opening and the end of a color or
 style change. A sequence with any other character, such as the `>` of a
 keyboard setting, is no color change even when it ends in `m`.

 @param character - character after the sequence opening

 @returns whether it is a digit, semicolon or colon
 */
function isColorChangeParameter(character: string,): boolean {
  return ((character >= '0') && (character <= '9'))
    || (character === ';')
    || (character === ':');
}

/**
 Creates a remover for one terminal's output. It keeps the start of a sequence
 that a chunk cuts in two until the next chunk shows what the sequence is.

 @returns function that takes the next output chunk and returns its text
   without color and style changes

 @example
 ```ts
 const removeColorChanges = createColorChangeRemover();
 removeColorChanges('\u001B[1;32mrecorder\u001B[0m:~$ '); // 'recorder:~$ '
 ```

 @internal
 */
export function createColorChangeRemover(): (data: string) => string {
  /**
   Characters of a sequence that may still turn out to be a color change.
   */
  const held = { text: '', };
  return function removeColorChanges(data: string,): string {
    /**
     Pieces of output that are no color change, in order.
     */
    const kept: string[] = [];
    for (const character of data) {
      if (character === ESCAPE) {
        kept.push(held.text,);
        held.text = character;
        continue;
      }
      if (held.text === '') {
        kept.push(character,);
        continue;
      }
      if (held.text === ESCAPE) {
        if (character === SEQUENCE_OPEN) {
          held.text += character;
          continue;
        }
      }
      else if ((character === COLOR_CHANGE_END) || (character === ROW_ERASE_END)) {
        held.text = '';
        continue;
      }
      else if (isColorChangeParameter(character,)) {
        held.text += character;
        continue;
      }
      kept.push(
        held.text,
        character,
      );
      held.text = '';
    }
    return kept.join('',);
  };
}
