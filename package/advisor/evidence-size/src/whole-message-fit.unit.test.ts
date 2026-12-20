/**
 Unit tests for fitting ordered whole messages to a character room.

 Every expected count is derived from the fixture item lengths, and every
 character room is built from the marker and item lengths the case names, so
 the test holds no copies of the implementation's character figures.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  EVIDENCE_CANNOT_BE_SHORTER,
  WHOLE_MESSAGES_CANNOT_BE_SHORTER,
  fitWholeMessages,
  shrinkWholeMessages,
  shrinkAdvisorEvidence,
  sizeRefusalNumbers,
  type WholeMessageEntry,
  type WholeMessageFit,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 One test item carrying an identity beside the text the module reads.
 */
type FixtureItem = {
  /**
   Identity used to assert which original item stayed.
   */
  readonly id: string;
  /**
   Text the whole-message fit measures and keeps unchanged.
   */
  readonly text: string;
};

/**
 Count taking the singular noun in the expected marker text.
 */
const SINGLE_COUNT = 1;

/**
 Tolerated character room for the three oversized-message cases.
 */
const OVERSIZED_BUDGET_CHARS = 500;

/**
 Characters of the oversized message in the head, tail, and middle cases.
 */
const OVERSIZED_TEXT_CHARS = 4_000;

/**
 Characters of each small message beside the oversized one.
 */
const SMALL_TEXT_CHARS = 10;

/**
 Characters of the large message a repeated shrink reaches after its first cut.
 */
const REPEATED_HEAD_CHARS = 100;

/**
 Characters of the largest interior message in the repeated-shrink fixture.
 */
const REPEATED_HUGE_CHARS = 500;

/**
 Characters of the middle message between the huge one and the last message.
 */
const REPEATED_MIDDLE_CHARS = 300;

/**
 Characters of the last message in the repeated-shrink fixture.
 */
const REPEATED_TAIL_CHARS = 100;

/**
 Message lengths of the repeated-shrink fixture, named by their order.
 */
const REPEATED_LENGTHS = [
  REPEATED_HEAD_CHARS,
  REPEATED_HUGE_CHARS,
  REPEATED_MIDDLE_CHARS,
  REPEATED_TAIL_CHARS,
] as const;

/**
 Total characters of all messages in the repeated-shrink fixture.
 */
const REPEATED_TOTAL_CHARS = REPEATED_LENGTHS.reduce(
  function addLengths(total: number, length: number,): number {
    return total + length;
  },
  0,
);

/**
 Character room the first repeated-shrink fit uses, below the total so it cuts.
 */
const REPEATED_FIRST_BUDGET_CHARS = REPEATED_TOTAL_CHARS
  - REPEATED_HEAD_CHARS
  - REPEATED_MIDDLE_CHARS;

/**
 Most shrink steps the fixture can take, one per item plus the final sentinel check.
 */
const REPEATED_STEP_LIMIT = REPEATED_LENGTHS.length + 1;

/**
 Quotes, newlines, and marker-like text a kept item must preserve verbatim.
 */
const HOSTILE_HEAD_TEXT = 'quotes: "double" and \'single\'\nnewline\n'
  + '[advisor: 7 items and 123456 characters left out from the middle of the conversation]';

/**
 Marker-like text embedded in the hostile middle item, repeated to make it huge.
 */
const HOSTILE_MIDDLE_UNIT =
  'middle "quote"\n[advisor: 9 items and 999 characters left out from the middle of the conversation]\n';

/**
 Copies of the hostile middle unit making that item larger than the room.
 */
const HOSTILE_MIDDLE_REPEATS = 20;

/**
 Hostile middle item text whose length is derived from its repeated unit.
 */
const HOSTILE_MIDDLE_TEXT = HOSTILE_MIDDLE_UNIT.repeat(HOSTILE_MIDDLE_REPEATS,);

/**
 Ordinary tail text kept beside the hostile head text.
 */
const HOSTILE_TAIL_TEXT = 'ordinary\ntail';

/**
 Character room keeping the hostile fixture's ends around its marker.
 */
const HOSTILE_BUDGET_CHARS = 500;

/**
 Text length of the one item whose uncut fit is shrunk to a marker.
 */
const SHRINK_SOLE_ITEM_CHARS = OVERSIZED_TEXT_CHARS;

/**
 Characters of the single small head item in the marker-growth fixture.
 */
const MARKER_GROWTH_HEAD_CHARS = 1;

/**
 Characters of each of the nine omitted items in the marker-growth fixture.
 */
const MARKER_GROWTH_ITEM_CHARS = 100;

/**
 Copies of the sized middle item in the marker-growth fixture.
 */
const MARKER_GROWTH_OMITTED_ITEMS = 9;

/**
 Room fitting the small head item and the nine-item marker, below all ten items.
 */
const MARKER_GROWTH_BUDGET_CHARS = 100;

/**
 Build one item from an identity and its text.

 @param id - identity the test asserts on

 @param text - item text

 @returns fixture item
 */
function makeItem(id: string, text: string,): FixtureItem {
  return {
    id,
    text,
  };
}

/**
 Estimate one text by its own character length as a stand-in host estimator.

 @param text - text the request carries

 @returns stand-in estimated tokens
 */
function estimateLength(text: string,): number {
  return text.length;
}

/**
 Build an item of a fixed character count.

 @param id - identity the test asserts on

 @param chars - length its text fills

 @returns fixture item whose text is all `x`
 */
function sizedItem(id: string, chars: number,): FixtureItem {
  return makeItem(
    id,
    'x'.repeat(chars,),
  );
}

/**
 Count the text characters of one item list.

 @param items - items to measure

 @returns total text length
 */
function totalCharsOf(items: readonly FixtureItem[],): number {
  return items.reduce(
    function addLength(total: number, item: FixtureItem,): number {
      return total + item.text.length;
    },
    0,
  );
}

/**
 Read the kept items from one fit in entry order.

 @param fit - fit to read

 @returns kept items in conversation order
 */
function keptItemsOf(fit: WholeMessageFit<FixtureItem>,): FixtureItem[] {
  const kept: FixtureItem[] = [];
  for (const entry of fit.entries) {
    if (entry.kind === 'item')
      kept.push(entry.item,);
  }
  return kept;
}

/**
 One omission marker entry from a fixture fit.
 */
type OmissionEntry = Extract<WholeMessageEntry<FixtureItem>, { kind: 'omission' }>;

/**
 Read the omission markers from one fit, which is zero or one entry.

 @param fit - fit to read

 @returns omission marker entries in entry order
 */
function markersOf(fit: WholeMessageFit<FixtureItem>,): OmissionEntry[] {
  const markers: OmissionEntry[] = [];
  for (const entry of fit.entries) {
    if (entry.kind === 'omission')
      markers.push(entry,);
  }
  return markers;
}

/**
 Narrow one fit or fail the test when the sentinel was returned.

 @param result - result from the fit function

 @returns the fit when the call produced one
 */
function requireFit(
  result: WholeMessageFit<FixtureItem> | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER,
): WholeMessageFit<FixtureItem> {
  expect(result,).not.toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
  if (result === WHOLE_MESSAGES_CANNOT_BE_SHORTER)
    throw new Error('expected a whole-message fit',);
  return result;
}

/**
 Assert that one fit's counts and marker agree with the items it left out.

 @param fit - fit whose counts are checked

 @param items - original items the fit read
 */
function expectCountsMatch(
  fit: WholeMessageFit<FixtureItem>,
  items: readonly FixtureItem[],
): void {
  const kept = keptItemsOf(fit,);
  const keptChars = totalCharsOf(kept,);
  const omittedItems = items.length - kept.length;
  const omittedChars = totalCharsOf(items,) - keptChars;
  const entryChars = fit.entries.reduce(
    function addEntryChars(
      total: number,
      entry: WholeMessageEntry<FixtureItem>,
    ): number {
      return total + (entry.kind === 'item'
        ? entry.item.text.length
        : entry.text.length);
    },
    0,
  );
  expect(fit.omittedItems,).toBe(omittedItems,);
  expect(fit.omittedChars,).toBe(omittedChars,);
  expect(fit.chars,).toBe(entryChars,);
  expect(fit.chars,).toBeLessThanOrEqual(fit.maxChars,);
  const markers = markersOf(fit,);
  if (!fit.cut) {
    expect(markers,).toHaveLength(0,);
    return;
  }
  expect(markers,).toHaveLength(1,);
  const [marker,] = markers;
  if (marker === undefined)
    throw new Error('expected one omission marker',);
  expect(marker.omittedItems,).toBe(omittedItems,);
  expect(marker.omittedChars,).toBe(omittedChars,);
  const itemNoun = omittedItems === SINGLE_COUNT ? 'item' : 'items';
  expect(marker.text,).toBe(
    `[advisor: ${String(omittedItems,)} ${itemNoun} and ${String(omittedChars,)} characters left out from the middle of the conversation]`,
  );
}

/**
 Assert one fit's entry kinds and kept item identities in order.

 @param fit - fit whose entries are checked

 @param expectedIds - `'omission'` or item identity for each entry in order
 */
function expectEntryIds(
  fit: WholeMessageFit<FixtureItem>,
  expectedIds: readonly string[],
): void {
  expect(
    fit.entries.map(function entryId(entry): string {
      return entry.kind === 'item' ? entry.item.id : 'omission';
    },),
  ).toStrictEqual(expectedIds,);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Fitting whole messages

    describe({
      name: fitWholeMessages.name,
      children: [
        it({
          name: 'returns every item unchanged when everything fits',
          fn: async () => {
            const items = [
              makeItem('first', 'alpha',),
              makeItem('second', 'bravo\nline',),
              makeItem('third', 'charlie',),
            ];
            const totalChars = totalCharsOf(items,);
            const fit = requireFit(
              fitWholeMessages({
                items,
                maxChars: totalChars,
              },),
            );
            expect(fit.cut,).toBe(false,);
            expect(fit.chars,).toBe(totalChars,);
            expect(fit.maxChars,).toBe(totalChars,);
            expect(keptItemsOf(fit,),).toStrictEqual(items,);
            expectCountsMatch(
              fit,
              items,
            );
          },
        },),
        it({
          name: 'keeps one fitting item unchanged',
          fn: async () => {
            const item = makeItem('only', 'sole item',);
            const fit = requireFit(
              fitWholeMessages({
                items: [item,],
                maxChars: item.text.length,
              },),
            );
            expect(fit.cut,).toBe(false,);
            expectEntryIds(
              fit,
              ['only',],
            );
            expectCountsMatch(
              fit,
              [item,],
            );
          },
        },),
        it({
          name: 'replaces one oversized item with a marker only',
          fn: async () => {
            const item = sizedItem(
              'oversized',
              OVERSIZED_TEXT_CHARS,
            );
            const fit = requireFit(
              fitWholeMessages({
                items: [item,],
                maxChars: OVERSIZED_BUDGET_CHARS,
              },),
            );
            expect(fit.cut,).toBe(true,);
            expectEntryIds(
              fit,
              ['omission',],
            );
            expectCountsMatch(
              fit,
              [item,],
            );
          },
        },),
        it({
          name: 'returns a sentinel when one oversized item cannot hold its marker',
          fn: async () => {
            const item = sizedItem(
              'oversized',
              OVERSIZED_TEXT_CHARS,
            );
            expect(
              fitWholeMessages({
                items: [item,],
                maxChars: 0,
              },),
            ).toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
          },
        },),
        it({
          name: 'returns an empty uncut fit for no items',
          fn: async () => {
            const fit = requireFit(
              fitWholeMessages({
                items: [],
                maxChars: 0,
              },),
            );
            expect(fit.cut,).toBe(false,);
            expect(fit.entries,).toStrictEqual([],);
            expect(fit.chars,).toBe(0,);
            expectCountsMatch(
              fit,
              [],
            );
          },
        },),
        ...[
          {
            name: 'head',
            items: [
              sizedItem(
                'huge',
                OVERSIZED_TEXT_CHARS,
              ),
              sizedItem(
                'small-a',
                SMALL_TEXT_CHARS,
              ),
              sizedItem(
                'small-b',
                SMALL_TEXT_CHARS,
              ),
            ],
            expectedIds: [
              'omission',
              'small-a',
              'small-b',
            ],
          },
          {
            name: 'tail',
            items: [
              sizedItem(
                'small-a',
                SMALL_TEXT_CHARS,
              ),
              sizedItem(
                'small-b',
                SMALL_TEXT_CHARS,
              ),
              sizedItem(
                'huge',
                OVERSIZED_TEXT_CHARS,
              ),
            ],
            expectedIds: [
              'small-a',
              'small-b',
              'omission',
            ],
          },
          {
            name: 'middle',
            items: [
              sizedItem(
                'small-a',
                SMALL_TEXT_CHARS,
              ),
              sizedItem(
                'huge',
                OVERSIZED_TEXT_CHARS,
              ),
              sizedItem(
                'small-b',
                SMALL_TEXT_CHARS,
              ),
            ],
            expectedIds: [
              'small-a',
              'omission',
              'small-b',
            ],
          },
        ].map(function oversizedCase(testCase,) {
          return it({
            name: `leaves out an oversized item at the ${testCase.name}`,
            fn: async () => {
              const fit = requireFit(
                fitWholeMessages({
                  items: testCase.items,
                  maxChars: OVERSIZED_BUDGET_CHARS,
                },),
              );
              expect(fit.cut,).toBe(true,);
              expectEntryIds(
                fit,
                testCase.expectedIds,
              );
              expectCountsMatch(
                fit,
                testCase.items,
              );
            },
          },);
        },),
        it({
          name: 'keeps quotes, newlines, and marker-like text verbatim',
          fn: async () => {
            const items = [
              makeItem('head', HOSTILE_HEAD_TEXT,),
              makeItem('middle', HOSTILE_MIDDLE_TEXT,),
              makeItem('tail', HOSTILE_TAIL_TEXT,),
            ];
            const fit = requireFit(
              fitWholeMessages({
                items,
                maxChars: HOSTILE_BUDGET_CHARS,
              },),
            );
            expect(fit.cut,).toBe(true,);
            expectEntryIds(
              fit,
              [
                'head',
                'omission',
                'tail',
              ],
            );
            const kept = keptItemsOf(fit,);
            expect(kept[0]?.text,).toBe(HOSTILE_HEAD_TEXT,);
            expect(kept[1]?.text,).toBe(HOSTILE_TAIL_TEXT,);
            const markers = markersOf(fit,);
            expect(markers,).toHaveLength(1,);
            expect(markers[0]?.text,).not.toBe(HOSTILE_MIDDLE_UNIT,);
            expectCountsMatch(
              fit,
              items,
            );
          },
        },),
        it({
          name: 'takes the room a stated refusal leaves from shrinkAdvisorEvidence',
          fn: async () => {
            const items = [
              sizedItem(
                'head',
                REPEATED_HEAD_CHARS,
              ),
              sizedItem(
                'middle',
                OVERSIZED_TEXT_CHARS,
              ),
              sizedItem(
                'tail',
                REPEATED_TAIL_CHARS,
              ),
            ];
            const serializedText = items
              .map(function itemText(item): string {
                return item.text;
              },)
              .join('\n\n',);
            const refusalText = `prompt is too long: ${String(serializedText.length,)} tokens > ${String(serializedText.length - REPEATED_MIDDLE_CHARS,)} maximum`;
            const shrunk = shrinkAdvisorEvidence({
              serializedText,
              maxChars: serializedText.length,
              estimateRequestTokens: estimateLength,
              estimateEvidenceTokens: estimateLength,
              numbers: sizeRefusalNumbers(refusalText,),
            },);
            expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
            if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
              throw new Error('expected shrinkAdvisorEvidence to produce a budget',);
            const fit = requireFit(
              fitWholeMessages({
                items,
                maxChars: shrunk.maxChars,
              },),
            );
            expect(fit.cut,).toBe(true,);
            expect(fit.maxChars,).toBe(shrunk.maxChars,);
            expectCountsMatch(
              fit,
              items,
            );
          },
        },),
      ],
    },),

    //endregion Fitting whole messages

    //region Shrinking whole messages

    describe({
      name: shrinkWholeMessages.name,
      children: [
        it({
          name: 'leaves out one more whole item and shortens each step to the sentinel',
          fn: async () => {
            const items = REPEATED_LENGTHS.map(function buildRepeatedItem(length, index,) {
              return sizedItem(
                `item-${String(index,)}`,
                length,
              );
            },);
            const first = requireFit(
              fitWholeMessages({
                items,
                maxChars: REPEATED_FIRST_BUDGET_CHARS,
              },),
            );
            expect(first.cut,).toBe(true,);
            expectCountsMatch(
              first,
              items,
            );
            let current = first;
            let steps = 0;
            for (; steps < REPEATED_STEP_LIMIT; steps += 1) {
              const next = shrinkWholeMessages({
                items,
                previous: current,
              },);
              if (next === WHOLE_MESSAGES_CANNOT_BE_SHORTER)
                break;
              expect(next.cut,).toBe(true,);
              expect(next.omittedItems,).toBeGreaterThan(current.omittedItems,);
              expect(next.chars,).toBeLessThan(current.chars,);
              expect(next.maxChars,).toBe(current.chars - 1,);
              expectCountsMatch(
                next,
                items,
              );
              current = next;
            }
            expect(steps,).toBeGreaterThan(0,);
            expect(current.omittedItems,).toBe(items.length,);
            expectEntryIds(
              current,
              ['omission',],
            );
            expect(
              shrinkWholeMessages({
                items,
                previous: current,
              },),
            ).toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
          },
        },),
        it({
          name: 'starts from an uncut fit by leaving out its largest interior item',
          fn: async () => {
            const items = REPEATED_LENGTHS.map(function buildRepeatedItem(length, index,) {
              return sizedItem(
                `item-${String(index,)}`,
                length,
              );
            },);
            const uncut = requireFit(
              fitWholeMessages({
                items,
                maxChars: REPEATED_TOTAL_CHARS,
              },),
            );
            expect(uncut.cut,).toBe(false,);
            const next = requireFit(
              shrinkWholeMessages({
                items,
                previous: uncut,
              },),
            );
            expect(next.cut,).toBe(true,);
            expect(next.omittedItems,).toBe(1,);
            expect(next.omittedChars,).toBe(REPEATED_HUGE_CHARS,);
            expectEntryIds(
              next,
              [
                'item-0',
                'omission',
                'item-2',
                'item-3',
              ],
            );
            expectCountsMatch(
              next,
              items,
            );
            const after = requireFit(
              shrinkWholeMessages({
                items,
                previous: next,
              },),
            );
            expect(after.omittedItems,).toBeGreaterThan(next.omittedItems,);
            expect(after.chars,).toBeLessThan(next.chars,);
            expectCountsMatch(
              after,
              items,
            );
          },
        },),
        it({
          name: 'leaves out the larger bordering item and the head one on a tie',
          fn: async () => {
            const items = [
              sizedItem(
                'head',
                REPEATED_HEAD_CHARS,
              ),
              sizedItem(
                'huge',
                REPEATED_HUGE_CHARS,
              ),
              sizedItem(
                'tail-a',
                REPEATED_MIDDLE_CHARS,
              ),
              sizedItem(
                'tail-b',
                REPEATED_TAIL_CHARS,
              ),
            ];
            const uncut = requireFit(
              fitWholeMessages({
                items,
                maxChars: REPEATED_TOTAL_CHARS,
              },),
            );
            const first = requireFit(
              shrinkWholeMessages({
                items,
                previous: uncut,
              },),
            );
            expectEntryIds(
              first,
              [
                'head',
                'omission',
                'tail-a',
                'tail-b',
              ],
            );
            const largerTail = requireFit(
              shrinkWholeMessages({
                items,
                previous: first,
              },),
            );
            expectEntryIds(
              largerTail,
              [
                'head',
                'omission',
                'tail-b',
              ],
            );
            const tie = requireFit(
              shrinkWholeMessages({
                items,
                previous: largerTail,
              },),
            );
            expectEntryIds(
              tie,
              [
                'omission',
                'tail-b',
              ],
            );
            expectCountsMatch(
              tie,
              items,
            );
          },
        },),
        it({
          name: 'leaves out a sole one-item fit whole then cannot shorten more',
          fn: async () => {
            const item = sizedItem(
              'only',
              SHRINK_SOLE_ITEM_CHARS,
            );
            const fit = requireFit(
              fitWholeMessages({
                items: [item,],
                maxChars: item.text.length,
              },),
            );
            const shrunk = requireFit(
              shrinkWholeMessages({
                items: [item,],
                previous: fit,
              },),
            );
            expect(shrunk.omittedItems,).toBe(1,);
            expect(shrunk.omittedChars,).toBe(item.text.length,);
            expectEntryIds(
              shrunk,
              ['omission',],
            );
            expect(
              shrinkWholeMessages({
                items: [item,],
                previous: shrunk,
              },),
            ).toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
          },
        },),
        it({
          name: 'returns the sentinel when no items remain to leave out',
          fn: async () => {
            const previous = requireFit(
              fitWholeMessages({
                items: [],
                maxChars: 0,
              },),
            );
            expect(
              shrinkWholeMessages({
                items: [],
                previous,
              },),
            ).toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
          },
        },),
        it({
          name: 'returns the sentinel when removing the last kept item makes the marker no shorter',
          fn: async () => {
            const items = [
              sizedItem(
                'head',
                MARKER_GROWTH_HEAD_CHARS,
              ),
              ...Array.from(
                { length: MARKER_GROWTH_OMITTED_ITEMS, },
                function buildOmittedItem(_value, index,) {
                  return sizedItem(
                    `omitted-${String(index,)}`,
                    MARKER_GROWTH_ITEM_CHARS,
                  );
                },
              ),
            ];
            const fit = requireFit(
              fitWholeMessages({
                items,
                maxChars: MARKER_GROWTH_BUDGET_CHARS,
              },),
            );
            expect(fit.cut,).toBe(true,);
            expect(fit.omittedItems,).toBe(MARKER_GROWTH_OMITTED_ITEMS,);
            expectCountsMatch(
              fit,
              items,
            );
            expect(
              shrinkWholeMessages({
                items,
                previous: fit,
              },),
            ).toBe(WHOLE_MESSAGES_CANNOT_BE_SHORTER,);
          },
        },),
      ],
    },),

    //endregion Shrinking whole messages
  ],
},);
