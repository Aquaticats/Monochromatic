/**
 What the reviewer evidence becomes after a provider refuses a request for its size.
 
 A refusal can only cost evidence. The rubric, the objective and the claim line are
 fixed, so a shorter request is one evidence list with entries left out or one
 evidence text fitted to fewer characters. Neither rule cuts by a fraction, and each
 one leaves a strictly smaller room than the one it was asked about.
 
 @module
 */

import { maximumTextCharactersForTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';

import { EVIDENCE_SEPARATOR, } from './review-evidence-omission.ts';

//region The room a prompt leaves for evidence

/**
 Evidence entries a request may still carry and the characters it leaves for them.
 
 The entries are the newest ones: both shortening rules cut from the oldest end, so a
 room always carries a suffix of the evidence it was built from.
 */
type GoalReviewerEvidenceRoom = {
  /**
   Evidence entries the transcript may carry, oldest of them first.
   */
  readonly chunks: readonly string[];
  /**
   Characters of evidence text the request may carry.
   */
  readonly evidenceCharacters: number;
  /**
   Whether older entries were left out, so the transcript says a cut was made.
   */
  readonly olderEntriesDropped: boolean;
};

//endregion The room a prompt leaves for evidence

//region Reading a refusal's figures

/**
 The figures named no ceiling this plugin can use.
 */
type UnnamedCeiling = {
  readonly named: false;
};

/**
 The figures named a ceiling, which leaves this many tokens for evidence.
 */
type NamedCeiling = {
  readonly named: true;
  readonly evidenceTokens: number;
};

/**
 What a refusal's own figures say about the ceiling it will take.
 */
type RefusalCeiling =
  | NamedCeiling
    | UnnamedCeiling;

/**
 Figures a refusal must name to settle the ceiling it will take.

 A refusal for size exists because the size it counted stood above the ceiling, so a
 refusal that names the whole story writes both and the smaller of the two is the
 ceiling. One figure alone can be an excess, the lower bound of a range, or a figure
 that counts nothing about the request, and none of them says what will fit.
 */
const FIGURES_NAMING_A_CEILING = 2;

/**
 Figure standing for "the refusal named no ceiling this plugin can use".
 */
const NO_TOKEN_CEILING = 0;

/**
 Smallest evidence room worth proposing, in tokens.
 */
const ROOM_FOR_ONE_EVIDENCE_TOKEN = 1;

/**
 Read the ceiling a refusal's own figures name, as the evidence room it allows.

 The provider counts tokens with its own tokenizer, so its ceiling is converted into
 the units this plugin sizes requests in: the size the provider counted is the request
 this plugin counted as `sentTokens`, and the ceiling keeps that ratio. A refusal
 exists because the size stood above the ceiling, so the converted budget always lies
 below the size sent and the room below the one the refused request had.

 @param figures - counts the refusal named, in the order it stands

 @param sentTokens - this plugin's own count of the input it sent

 @param maxOutputTokens - tokens reserved for the verdict, equal to the candidate's cap

 @param framingTokens - tokens the fixed framing already spends of the ceiling

 @returns evidence tokens the figures allow, and whether they name any

 @example
 ```ts
 readEvidenceTokensFromRefusal({
   figures: [148_179, 140_000],
   sentTokens: 10_000,
   maxOutputTokens: 1024,
   framingTokens: 700,
 }); // 7723
 ```
 */
function readEvidenceTokensFromRefusal(
  {
    figures,
    sentTokens,
    maxOutputTokens,
    framingTokens,
  }: {
    readonly figures: readonly number[];
    readonly sentTokens: number;
    readonly maxOutputTokens: number;
    readonly framingTokens: number;
  },
): RefusalCeiling {
  if (figures.length < FIGURES_NAMING_A_CEILING)
    return { named: false, };
  /**
   Size the provider counted for the request it refused, which it puts above the ceiling.
   */
  const providerSize = figures.reduce(
    function largestCounted(
      best,
      figure,
    ) {
      return figure > best ? figure : best;
    },
    NO_TOKEN_CEILING,
  );
  /**
   Ceiling the refusal states, which the size it counted exceeds.
   */
  const providerCeiling = figures.reduce(
    function smallestCounted(
      best,
      figure,
    ) {
      return figure < best ? figure : best;
    },
    providerSize,
  );
  if ((providerCeiling === NO_TOKEN_CEILING)
    || (providerSize <= providerCeiling)
    || (!Number.isFinite(sentTokens,))
    || (sentTokens < 1)) {
    return { named: false, };
  }
  /**
   The ceiling in this plugin's own units, at the ratio the refusal counted the request.
   */
  const requestTokens = Math.floor((providerCeiling * sentTokens) / providerSize,);
  /**
   Tokens that budget leaves for evidence once the verdict and the framing are set aside.
   */
  const evidenceTokens = requestTokens
    - maxOutputTokens
    - framingTokens;
  return evidenceTokens >= ROOM_FOR_ONE_EVIDENCE_TOKEN
    ? {
      named: true,
      evidenceTokens,
    }
    : { named: false, };
}

//endregion Reading a refusal's figures

//region Shorter rooms

/**
 Propose the rooms a refusal's figures or the evidence's own entries allow.

 The figures come first, because they are the provider saying what it will take. The
 oldest entry comes second, for a refusal that names no usable figure and for figures
 whose room this plugin's own estimator cannot use: the oldest entry is the unit this
 plugin already omits when a transcript does not fit, so leaving it out is the same
 cut the model is already told about.

 @param room - evidence room the refused request had

 @param figures - counts the refusal named, empty when it named none

 @param sentTokens - this plugin's own count of the input it sent

 @param maxOutputTokens - tokens reserved for the verdict, equal to the candidate's cap

 @param framingTokens - tokens the fixed framing already spends of the ceiling

 @param estimateTokens - token estimator the request was sized with

 @returns candidate rooms, each smaller than the room refused

 @example
 ```ts
 shorterEvidenceRooms({
   room: { chunks: ['older', 'newer'], evidenceCharacters: 40, olderEntriesDropped: false },
   figures: [148_179, 140_000],
   sentTokens: 10_000,
   maxOutputTokens: 1024,
   framingTokens: 700,
   estimateTokens,
 });
 ```
 */
function shorterEvidenceRooms(
  {
    room,
    figures,
    sentTokens,
    maxOutputTokens,
    framingTokens,
    estimateTokens,
  }: {
    readonly room: GoalReviewerEvidenceRoom;
    readonly figures: readonly number[];
    readonly sentTokens: number;
    readonly maxOutputTokens: number;
    readonly framingTokens: number;
    readonly estimateTokens: (text: string) => number;
  },
): readonly GoalReviewerEvidenceRoom[] {
  /**
   Evidence tokens the refusal's own figures allow, and whether they name any.
   */
  const ceiling = readEvidenceTokensFromRefusal({
    figures,
    sentTokens,
    maxOutputTokens,
    framingTokens,
  },);
  /**
   Oldest entry the room still carries, absent once every entry is left out.
   */
  const oldestEntry = room.chunks
    .at(0,);
  /**
   Room the refusal's own figures allow, absent when they name no ceiling.
   */
  const figuresRoom = ceiling.named
    ? [{
      ...room,
      evidenceCharacters: maximumTextCharactersForTokens({
        estimateTokens,
        tokens: ceiling.evidenceTokens,
      },),
    },]
    : [];
  /**
   Room that leaves the oldest entry out, absent when no entry is left to leave out.
   */
  const oldestEntryRoom = oldestEntry === undefined
    ? []
    : [{
      ...room,
      chunks: room.chunks
        .slice(1,),
      evidenceCharacters: Math.max(
        room.evidenceCharacters
          - oldestEntry.length
          - EVIDENCE_SEPARATOR.length,
        0,
      ),
      olderEntriesDropped: true,
    },];
  return [
    ...figuresRoom,
    ...oldestEntryRoom,
  ];
}

//endregion Shorter rooms

export {
  readEvidenceTokensFromRefusal,
  shorterEvidenceRooms,
};
export type {
  GoalReviewerEvidenceRoom,
  NamedCeiling,
  RefusalCeiling,
  UnnamedCeiling,
};
