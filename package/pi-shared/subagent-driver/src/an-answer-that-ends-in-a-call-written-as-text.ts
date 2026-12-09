/**
 Telling a last assistant message that ends in a tool call written out as text from one that merely quotes call markup in what it says.

 Some models, now and then, write the call they mean to make as the characters of their own call markup, with no call beside them:
 nothing runs, Pi settles, and a driver that read the end of that turn as the end of the run ended the run as finished in the middle
 of its work. The markup is the one four runs of 2026-12-08 ended on, kept whole in `a-call-written-as-text-fixture.ts` and named in
 `doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`: an `invoke` element that names the call and holds one
 `parameter` element for each argument, every element's name behind a marker made of two full-width vertical bars around a word
 (`DSML` in all of them), and a closing `calls` element that no opening one stands in front of. In the first run the marker of one
 `parameter` opening was printed as a special token with brackets of its own, so that opening stands as two `<` and a `>` before the
 word.

 A message ends in such a call when it holds no tool call of its own and its text, from some position to its last character, is call
 markup: the elements, their attributes, the gaps between them, and what a `parameter` element holds, which is the argument and may be
 anything at all, markup included, and a closing tag of its own parameter too, as an edit of a file that holds such markup writes it:
 the argument ends at the closing tag after which the text is whole calls to its last character. What stands before that position does not matter, because a model that wrote a sentence and then
 its call as text has made no call either, and the second run of this round ended that way. Words after a call, or between a call and
 the end, are the message's own: a report that quotes a call and goes on is no call that was not made. A report whose last words are a
 quoted call is read as one, which the README states as the price.

 @module
 */

import type { PiRecord, } from './driver-types.ts';
import {
  type NOT_CALL_MARKUP,
  endOfGap,
  type Tag,
  tagAt
} from './the-tags-of-call-markup-in-a-text.ts';

/**
 What the reading holds of a call that began at some earlier tag and has not gone wrong: nothing, or the place its next tag must begin
 and where it stands.
 */
type Chain =
  | { readonly mode: 'none' }
    | {
      /**
       Between the tags of one call, or of two calls: a call has opened and not yet closed (`in-call`), or a call has closed and the
       text may end here (`between-calls`).
       */
      readonly mode: 'in-call' | 'between-calls';

      /**
       Where the next tag must begin, which is the first character after the gap that follows the last tag read.
       */
      readonly next: number;
    };

/**
 Where the reading of a text stands after the tags it has gone over: where it looks for the next `<`, the call that is standing
 between tags, and whether a call is inside an argument that a closing tag of its parameter may end.

 The reading never looks for where the tail begins. A tail may begin at any tag that opens a call, and the readings that began at
 two such tags and stand at the same place in the same state go on as one, because what they read from there is the same. So no more
 than two stand at once: one between tags, which dies at the first character that is no tag of a call, and one inside an argument,
 which any closing tag of its parameter may end and none does end for good, because the argument may go on past it, and every call that
 opens inside that argument starts a reading of its own.
 */
type Reading = {
  readonly cursor: number;
  readonly inArgument: boolean;
  readonly chain: Chain;
};

/**
 The reading with no call standing anywhere, which is where a text begins.
 */
const NO_CHAIN: Chain = { mode: 'none', };

/**
 Where the reading of every text starts.
 */
const START_OF_READING: Reading = {
  cursor: 0,
  inArgument: false,
  chain: NO_CHAIN,
};

/**
 Where the call that was standing between tags stands after the tag at a place, or that it died.

 @param chain - the call that was standing between tags before this tag

 @param at - where the tag begins

 @param tag - the tag that begins there

 @param next - where the next tag of the call must begin if this tag belongs to it

 @returns the call after the tag, or none when the tag does not go on from where the call stood
 */
function chainContinuedBy({
  chain,
  at,
  tag,
  next,
}: {
  readonly chain: Chain;
  readonly at: number;
  readonly tag: Tag;
  readonly next: number
},): Chain {
  if ((chain.mode === 'none') || (chain.next !== at)) {
    return NO_CHAIN;
  }
  if ((chain.mode === 'between-calls') && (tag.element === 'invoke')
    && (!tag.closing)) {
    return {
      mode: 'in-call',
      next,
    };
  }
  // The element that holds the calls is closed with no opening one, so it stands anywhere between two calls.
  if ((chain.mode === 'between-calls') && (tag.element === 'calls')) {
    return {
      mode: 'between-calls',
      next,
    };
  }
  if ((chain.mode === 'in-call') && (tag.element === 'invoke')
    && tag.closing) {
    return {
      mode: 'between-calls',
      next,
    };
  }
  return NO_CHAIN;
}

/**
 Moves a reading past the one candidate for a tag it found, and past the tag when it is one.

 A tag that is no more than a `<` with words after it breaks the call that was standing, and an argument goes on over it. A tag that is
 one goes on from a call that was due at it, lets the call that waited inside an argument go on from there when it closes a parameter
 (and leaves the argument open, which may go on past it), opens an argument when it opens a parameter of a call that was due at it, and
 starts a call of its own when it opens one.

 @param text - the text read

 @param reading - where the reading stands

 @param at - where the `<` it found stands

 @param tag - the tag that begins there, or that none does

 @returns where the reading stands after it
 */
function readingAfter({
  text,
  reading,
  at,
  tag,
}: {
  readonly text: string;
  readonly reading: Reading;
  readonly at: number;
  readonly tag: Tag | typeof NOT_CALL_MARKUP
},): Reading {
  if ((typeof tag) === 'symbol') {
    return {
      cursor: at + 1,
      inArgument: reading.inArgument,
      chain: NO_CHAIN,
    };
  }
  /**
   Where the next tag of a call this tag belongs to must begin.
   */
  const next = endOfGap({
    text,
    from: tag.end,
  },);
  /**
   Whether this tag is a closing tag of the parameter whose argument a call is waiting inside, where the argument may end.
   */
  const mayEndTheArgument = reading.inArgument && tag.closing
    && (tag.element === 'parameter');
  /**
   Whether this tag opens the parameter of a call that was standing between tags and due at it.
   */
  const opensAnArgument = (!tag.closing) && (tag.element === 'parameter')
    && (reading.chain
      .mode
      === 'in-call')
    && (reading.chain
      .next
      === at);
  /**
   The call standing between tags after this tag: one that waited inside an argument goes on from the closing tag it has now, one that
   was due at this tag goes on, and a tag that opens a call starts one, whatever stands before it.
   */
  const continued = chainContinuedBy({
    chain: reading.chain,
    at,
    tag,
    next,
  },);
  /**
   The call standing between tags when none goes on and none was waiting.
   */
  const started: Chain = ((tag.element === 'invoke') && (!tag.closing)) ? {
    mode: 'in-call',
    next,
  } : NO_CHAIN;
  return {
    cursor: tag.end,
    inArgument: reading.inArgument || opensAnArgument,
    chain: mayEndTheArgument ? {
      mode: 'in-call',
      next,
    } : ((continued.mode === 'none') ? started : continued),
  };
}

/**
 Tells whether a text ends in tool call markup: some position, which may be anywhere, to its last character is one or more whole
 calls, with gaps allowed at the end.

 One pass moves a cursor from the start of the text to its end and never back. It finds each `<` with one search that resumes where
 the last tag ended, reads the tag that stands there once, and keeps in `Reading` at most one call standing between tags and one inside
 an argument, which is all that has to be remembered of the tails that may begin anywhere before the cursor. So the pass does not look
 for where the tail begins and does not read a text from each place a tail might: a long report with one call at its very end is read
 once from the start, and the call is taken for the tail when the cursor reaches it. A character is read a bounded number of times: by
 the search for `<`, by the read of the tag it stands in, and by the scan of a quoted value that opens at the nearest tag before it (at
 most one for each kind of quote), so the time is linear in the text whatever the text holds. The space is the reading's three
 fields: nothing recurses and nothing is copied. An argument may go on past any closing tag of its own parameter, and that adds no
 read: the reading that waits is one boolean that no closing tag clears, and each closing tag starts the one call standing between tags
 in place of the one before it, so the cursor still goes over each tag once.

 @param text - the text of a message

 @returns whether the last character of the text is the end of a whole call that nothing but gaps follows

 @example
 ```ts
 const written = endsInCallMarkup('plain words',);
 ```
 */
export function endsInCallMarkup(text: string,): boolean {
  for (let reading = START_OF_READING; ;) {
    /**
     Where the next candidate for a tag stands.
     */
    const at = text.indexOf(
      '<',
      reading.cursor,
    );
    if (at === (-1)) {
      return (reading.chain
        .mode
        === 'between-calls') && (reading.chain
          .next
          === text.length);
    }
    reading = readingAfter({
      text,
      reading,
      at,
      tag: tagAt({
        text,
        at,
      },),
    },);
  }
}

/**
 Tells whether a finished assistant message ends in a tool call written out as text: it holds no tool call of its own, and its text
 ends in call markup, whatever words stand before the markup.

 A message that made a call, whatever else its text says, is a call that was made. A message whose text is empty says nothing, which
 is a state of its own. A message whose text has words of its own after its last call is a report that quotes a call and goes on.

 @param text - what the message says, joined from its text parts

 @param parts - the message's parts, which name the tool calls it made

 @returns whether the message is a call that was not made

 @example
 ```ts
 const notMade = endsInACallWrittenAsText({ text: 'done', parts: [], },);
 ```
 */
export function endsInACallWrittenAsText({
  text,
  parts,
}: {
  readonly text: string;
  readonly parts: readonly PiRecord[]
},): boolean {
  return (!parts.some(function isToolCall(part,) {
    return part.type === 'toolCall';
  },)) && endsInCallMarkup(text,);
}
