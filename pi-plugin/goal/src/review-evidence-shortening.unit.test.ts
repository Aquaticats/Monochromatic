/**
 Built-artifact tests for the two rules a refusal for size is answered by.

 Both rules shorten from the oldest end of the evidence and neither cuts by a
 fraction, so this suite holds what each rule may propose and what it must refuse to.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { estimateTextTokens, } from '@earendil-works/pi-ai/utils/estimate';

import {
  EVIDENCE_SEPARATOR,
  readEvidenceTokensFromRefusal,
  shorterEvidenceRooms,
  type GoalReviewerEvidenceRoom,
  type RefusalCeiling,
} from '../dist/final/node/index.mjs';

//region Fixtures

/** Verdict reserve a control's candidate publishes, in tokens. */
const CONTROL_MAX_OUTPUT_TOKENS = 1_000;

/** Framing cost a control request already spends, in tokens. */
const CONTROL_FRAMING_TOKENS = 700;

/** Input tokens a control request was counted at before it was refused. */
const CONTROL_SENT_TOKENS = 20_000;

/** Room a control request had for evidence, in characters. */
const CONTROL_EVIDENCE_CHARACTERS = 50_000;

/** Older evidence entry a control may leave out. */
const OLDER_ENTRY = 'older evidence entry';

/** Newer evidence entry a control keeps. */
const NEWER_ENTRY = 'newer evidence entry';

/**
 Build the evidence room a control request had.

 @param chunks - entries the room still carries

 @returns room carrying those entries

 @example
 ```ts
 controlRoom([OLDER_ENTRY, NEWER_ENTRY]);
 ```
 */
function controlRoom(chunks: readonly string[],): GoalReviewerEvidenceRoom {
  return {
    chunks,
    evidenceCharacters: CONTROL_EVIDENCE_CHARACTERS,
    olderEntriesDropped: false,
  };
}

/**
 Read one control refusal's figures as an evidence room.

 @param figures - counts the refusal named

 @returns evidence tokens those figures allow, and whether they name any

 @example
 ```ts
 controlCeiling([CONTROL_SENT_TOKENS + 250, CONTROL_SENT_TOKENS - 5_000]);
 ```
 */
function controlCeiling(figures: readonly number[],): RefusalCeiling {
  return readEvidenceTokensFromRefusal({
    figures,
    sentTokens: CONTROL_SENT_TOKENS,
    maxOutputTokens: CONTROL_MAX_OUTPUT_TOKENS,
    framingTokens: CONTROL_FRAMING_TOKENS,
  },);
}

//endregion Fixtures

await describe({
  name: readEvidenceTokensFromRefusal.name,
  children: [
    it({
      name: 'reads the ceiling a pair of figures names, at the ratio the refusal counted the request',
      fn: async () => {
        /** Size the refusal counted, a little above this plugin's own count. */
        const providerSize = CONTROL_SENT_TOKENS + 250;
        /** Ceiling the refusal states, far below the size it counted. */
        const providerCeiling = CONTROL_SENT_TOKENS - 5_000;
        expect(controlCeiling([providerSize, providerCeiling,],),).toEqual({
          named: true,
          evidenceTokens: Math.floor((providerCeiling * CONTROL_SENT_TOKENS) / providerSize,)
            - CONTROL_MAX_OUTPUT_TOKENS
            - CONTROL_FRAMING_TOKENS,
        },);
      },
    },),
    it({
      name: 'converts a ceiling the provider counted above this plugin’s own count',
      fn: async () => {
        /** Ceiling the refusal states, above this plugin's own count because of its tokenizer. */
        const providerCeiling = CONTROL_SENT_TOKENS + 250;
        /** Size the refusal counted, above the ceiling and above this plugin's own count. */
        const providerSize = CONTROL_SENT_TOKENS + 5_000;
        expect(controlCeiling([providerSize, providerCeiling,],),).toEqual({
          named: true,
          evidenceTokens: Math.floor((providerCeiling * CONTROL_SENT_TOKENS) / providerSize,)
            - CONTROL_MAX_OUTPUT_TOKENS
            - CONTROL_FRAMING_TOKENS,
        },);
      },
    },),
    it({
      name: 'names no ceiling when a refusal gives one figure or none',
      fn: async () => {
        expect(controlCeiling([],),).toEqual({ named: false, },);
        expect(controlCeiling([CONTROL_SENT_TOKENS - 5_000,],),).toEqual({ named: false, },);
      },
    },),
    it({
      name: 'names no ceiling when the two figures do not stand apart',
      fn: async () => {
        expect(controlCeiling([CONTROL_SENT_TOKENS, CONTROL_SENT_TOKENS,],),).toEqual({
          named: false,
        },);
      },
    },),
    it({
      name: 'names no ceiling when the ceiling leaves no room beside the verdict and framing',
      fn: async () => {
        expect(controlCeiling([
          CONTROL_SENT_TOKENS + 250,
          CONTROL_MAX_OUTPUT_TOKENS + CONTROL_FRAMING_TOKENS,
        ],),).toEqual({ named: false, },);
      },
    },),
  ],
},);

await describe({
  name: shorterEvidenceRooms.name,
  children: [
    it({
      name: 'offers the figures’ room before the oldest entry’s, both smaller than the room refused',
      fn: async () => {
        /** Ceiling the control refusal states. */
        const ceilingTokens = CONTROL_SENT_TOKENS - 5_000;
        /** Rooms one refusal allows. */
        const rooms = shorterEvidenceRooms({
          room: controlRoom([OLDER_ENTRY, NEWER_ENTRY,],),
          figures: [CONTROL_SENT_TOKENS + 250, ceilingTokens,],
          sentTokens: CONTROL_SENT_TOKENS,
          maxOutputTokens: CONTROL_MAX_OUTPUT_TOKENS,
          framingTokens: CONTROL_FRAMING_TOKENS,
          estimateTokens: estimateTextTokens,
        },);
        expect(rooms,).toHaveLength(2,);
        // The figures' room keeps every entry and fits fewer characters.
        expect(rooms[0]?.chunks,).toEqual([OLDER_ENTRY, NEWER_ENTRY,],);
        expect(rooms[0]?.evidenceCharacters,).toBeLessThan(CONTROL_EVIDENCE_CHARACTERS,);
        // The structural room loses the oldest entry and says so.
        expect(rooms[1]?.chunks,).toEqual([NEWER_ENTRY,],);
        expect(rooms[1]?.olderEntriesDropped,).toBe(true,);
        expect(rooms[1]?.evidenceCharacters,).toBe(
          CONTROL_EVIDENCE_CHARACTERS - OLDER_ENTRY.length - EVIDENCE_SEPARATOR.length,
        );
      },
    },),
    it({
      name: 'offers only the oldest entry when a refusal names no usable figure',
      fn: async () => {
        /** Rooms one numberless refusal allows. */
        const rooms = shorterEvidenceRooms({
          room: controlRoom([OLDER_ENTRY, NEWER_ENTRY,],),
          figures: [],
          sentTokens: CONTROL_SENT_TOKENS,
          maxOutputTokens: CONTROL_MAX_OUTPUT_TOKENS,
          framingTokens: CONTROL_FRAMING_TOKENS,
          estimateTokens: estimateTextTokens,
        },);
        expect(rooms,).toHaveLength(1,);
        expect(rooms[0]?.chunks,).toEqual([NEWER_ENTRY,],);
      },
    },),
    it({
      name: 'offers nothing once every evidence entry has been left out',
      fn: async () => {
        /** Rooms a refusal allows when the room carries no entry. */
        const rooms = shorterEvidenceRooms({
          room: controlRoom([],),
          figures: [],
          sentTokens: CONTROL_SENT_TOKENS,
          maxOutputTokens: CONTROL_MAX_OUTPUT_TOKENS,
          framingTokens: CONTROL_FRAMING_TOKENS,
          estimateTokens: estimateTextTokens,
        },);
        expect(rooms,).toEqual([],);
      },
    },),
  ],
},);
