/**
 Tests that a post card's date reads a text token the light scheme can show.
 
 The card's date was set in the subtle text token, which measures 3.34:1 on the
 light lavender surface, below the 4.5:1 normal text needs
 (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D6). The
 design's step 6 moves it to the muted token, which measures 5.4:1 there
 (`package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md`, "Contrast and a
 second channel").
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { postCardCss, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Token the card's date reads: the muted text colour, dark enough for the light
 surface.
 */
const DATE_TOKEN = 'color-muted';

/**
 Token the card's date must not read: the subtle text colour, too light for the
 light surface.
 */
const REJECTED_TOKEN = 'color-subtle';

/**
 Selector of the rule that sets the card's date colour.
 */
const DATE_RULE = '.date';

//endregion Fixtures

//region Helpers

/**
 The declarations of the first rule with the given selector.
 
 @param styles - generated CSS to search
 
 @param rule - selector, spelled as the generator emits it
 
 @returns declaration text between the rule's braces, empty when absent
 
 @example
 ```ts
 declarationsOfRule('post-card .date{color:red}', '.date');
 // 'color:red'
 ```
 */
function declarationsOfRule(
  styles: string,
  rule: string,
): string {
  /**
   Offset where the rule's declaration block opens.
   */
  const open = styles.indexOf(`${rule}{`,);
  if (open === (-1))
    return '';
  /**
   Offset where that block closes.
   */
  const close = styles.indexOf('}', open,);

  return styles.slice(open + rule.length + 1, close,);
}

//endregion Helpers

await describe({
  name: 'post card date',
  children: [
    it({
      name: 'reads the muted text token',
      fn: async function readsMutedToken(): Promise<void> {
        expect(declarationsOfRule(
          postCardCss(),
          DATE_RULE,
        ),).toContain(`var(--${DATE_TOKEN})`,);
      },
    },),
    it({
      name: 'does not read the subtle text token',
      fn: async function rejectsSubtleToken(): Promise<void> {
        expect(declarationsOfRule(
          postCardCss(),
          DATE_RULE,
        ),).not.toContain(`var(--${REJECTED_TOKEN})`,);
      },
    },),
  ],
},);
