/**
 The entries of one brace list of a `use` statement, read from its opening brace to the brace that closes it.

 An entry is a path of its own, so a list is read as the names each entry spells rather than as the module the list stands
 after: `use super::{Alpha, bravo::Zulu}` spells `super::Alpha` and `super::bravo::Zulu`. A list inside an entry is read as the entries it
 holds, and a glob entry names every item of the module its own names spell, so the entry's own names are the module it
 reaches.

 This file is the reading of one list; the file that finds where a list begins is
 `the-crate-split-rounds-left-paths-in-a-text.ts`.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';
import {
  ATTRIBUTE_BEGIN,
  ATTRIBUTE_END,
  ATTRIBUTE_OPEN,
  BLOCK_COMMENT,
  BLOCK_COMMENT_END,
  BRACE_CLOSE,
  BRACE_OPEN,
  ENTRY_SEPARATOR,
  GLOB,
  LINE_COMMENT,
  LINE_END,
  ONE_BRACKET,
} from './the-crate-split-rounds-left-path-characters.ts';

/**
 Where the reading goes on after one name of a path, and after the separators that follow it.

 @param text - the text to read

 @param from - the place the name begins at

 @returns the place the name and its separators end at

 @example
 ```ts
 const end = nameRunEnd({ text: 'foundation::private_storage;', from: 0 });
 ```
 */
function nameRunEnd({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The place the run has reached, from the one it begins at.
   */
  const run = { end: from, };
  while (run.end < text.length) {
    /**
     The character at this place in the run.
     */
    const at = text.charAt(run.end,);
    /**
     Whether the character may stand in a path's names: a name's own characters and the separators between names.
     */
    const inPath = (at === ':') || isNameCharacter({
      line: text,
      index: run.end,
    },);
    if (!inPath)
      break;
    run.end += 1;
  }
  return run.end;
}

/**
 The names one run of a text spells, read the way a path's names are written.

 @param text - the text to read

 @param from - the place the run begins at

 @returns the run's names, and the place the run ends at

 @example
 ```ts
 const read = namesFrom({ text: 'names::TAG;', from: 0 });
 ```
 */
export function namesFrom({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): {
  readonly segments: readonly string[];
  readonly end: number
} {
  /**
   Where the run of a path's characters ends.
   */
  const end = nameRunEnd({
    text,
    from,
  },);
  /**
   The names the run spells, which a pair of separators leaves empty segments between.
   */
  const segments = text.slice(
    from,
    end,
  )
    .split(':',)
    .filter(function isName(segment) {
      return segment !== '';
    },);
  return {
    segments,
    end,
  };
}

/**
 One frame of a brace list being read: the names written before the list it belongs to, and the names read since its last
 entry.
 */
type BraceFrame = {
  readonly before: readonly string[];
  readonly names: readonly string[];
};

/**
 One token of a brace list: an entry's names, the brace that opens or closes a list, the comma between two entries, or
 the glob that names every item of a module.
 */
type BraceToken =
  | {
    readonly kind: 'names';
    readonly segments: readonly string[]
  }
    | { readonly kind: 'open' }
    | { readonly kind: 'close' }
    | { readonly kind: 'separator' }
    | { readonly kind: 'glob' };

/**
 Skip the comment that begins at one place, when a comment begins there.

 @param text - the text to read

 @param at - the place to read from

 @returns where the comment ends, and the place itself when no comment begins there

 @example
 ```ts
 const after = afterAComment({ text: '// a note\nA,', at: 0 });
 ```
 */
function afterAComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (text.startsWith(
    LINE_COMMENT,
    at,
  )) {
    /**
     Where the line the comment is written on ends.
     */
    const end = text.indexOf(
      LINE_END,
      at,
    );
    return end === (-1) ? text.length : end;
  }
  if (text.startsWith(
    BLOCK_COMMENT,
    at,
  )) {
    /**
     Where the block the comment is written in ends.
     */
    const end = text.indexOf(
      BLOCK_COMMENT_END,
      at,
    );
    return end === (-1) ? text.length : end + BLOCK_COMMENT_END.length;
  }
  return at;
}

/**
 Skip the attribute that begins at one place, when an attribute begins there.

 An attribute's words are no path names, so a list that carries one before an entry reads the entry alone.

 @param text - the text to read

 @param at - the place to read from

 @returns where the attribute ends, and the place itself when no attribute begins there

 @example
 ```ts
 const after = afterAnAttribute({ text: '#[cfg(test)] A,', at: 0 });
 ```
 */
function afterAnAttribute({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (!text.startsWith(
    `${ATTRIBUTE_OPEN}${ATTRIBUTE_BEGIN}`,
    at,
  ))
    return at;
  /**
   Where the attribute's bracket closes, and how many brackets stand open on the way.
   */
  const open = {
    at: at + `${ATTRIBUTE_OPEN}${ATTRIBUTE_BEGIN}`.length,
    depth: ONE_BRACKET,
  };
  while ((open.at < text.length) && (open.depth > 0)) {
    /**
     The character at this place.
     */
    const character = text.charAt(open.at,);
    if (character === ATTRIBUTE_END)
      open.depth -= ONE_BRACKET;
    if (character === ATTRIBUTE_BEGIN)
      open.depth += ONE_BRACKET;
    open.at += 1;
  }
  return open.at;
}

/**
 The tokens of one brace list, from its first entry to the brace that closes the list the reading began in.

 @param text - the text to read

 @param at - the place the list's opening brace stands at

 @returns every token of the list, and the place the list ends at

 @example
 ```ts
 const read = braceTokensFrom({ text: '{Alpha, bravo::Zulu}', at: 0 });
 ```
 */
function braceTokensFrom({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly tokens: readonly BraceToken[];
  readonly end: number
} {
  /**
   The tokens found so far.
   */
  const tokens: BraceToken[] = [];
  /**
   Where the reading stands, and how many lists stand open around it.
   */
  const place = {
    at: at + 1,
    open: ONE_BRACKET,
  };
  while ((place.at < text.length) && (place.open > 0)) {
    /**
     Where the text goes on after a comment or an attribute beginning here.
     */
    const skipped = afterAnAttribute({
      text,
      at: afterAComment({
        text,
        at: place.at,
      },),
    },);
    if (skipped !== place.at) {
      place.at = skipped;
      continue;
    }
    /**
     The character at this place.
     */
    const character = text.charAt(place.at,);
    if (character === BRACE_OPEN) {
      tokens.push({ kind: 'open', },);
      place.open += ONE_BRACKET;
      place.at += 1;
      continue;
    }
    if (character === BRACE_CLOSE) {
      place.open -= ONE_BRACKET;
      tokens.push({ kind: 'close', },);
      if (place.open === 0)
        break;
      place.at += 1;
      continue;
    }
    if (character === ENTRY_SEPARATOR) {
      tokens.push({ kind: 'separator', },);
      place.at += 1;
      continue;
    }
    if (character === GLOB) {
      tokens.push({ kind: 'glob', },);
      place.at += 1;
      continue;
    }
    if (!isNameCharacter({
      line: text,
      index: place.at,
    },)) {
      place.at += 1;
      continue;
    }
    /**
     The names this run of the text spells.
     */
    const {
      segments,
      end,
    } = namesFrom({
      text,
      from: place.at,
    },);
    tokens.push({
      kind: 'names',
      segments,
    },);
    place.at = end;
  }
  return {
    tokens,
    end: place.at,
  };
}

/**
 The names each entry of one brace list spells, with the names written before the list put in front of each.

 The list's tokens are read once, and a list inside an entry is read as the entries it holds rather than as one more name.
 A glob entry names every item of a module and no module of its own, so its own names are the module it reaches.

 @param text - the text to read

 @param at - the place the brace list's opening brace stands at

 @returns the names of each entry, and the place the list ends at

 @example
 ```ts
 const read = braceListFrom({ text: '{Alpha, bravo::Zulu}', at: 0 });
 ```
 */
export function braceListFrom({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly entries: readonly (readonly string[])[];
  readonly end: number
} {
  /**
   The entries found so far.
   */
  const entries: (readonly string[])[] = [];
  /**
   The tokens of the list.
   */
  const read = braceTokensFrom({
    text,
    at,
  },);
  /**
   The frames the reading stands in, the outermost list first.
   */
  const frames: BraceFrame[] = [{
    before: [],
    names: [],
  },];
  /**
   Take the entry the frame's own names spell, when they spell one.

   @param frame - the frame whose names the next entry is read from
   */
  function takeEntry({ frame, }: {
    readonly frame: BraceFrame;
  },): void {
    /**
     The names this entry spells, with the ones written before the list in front of them.
     */
    const segments = [
      ...frame.before,
      ...frame.names,
    ];
    if (segments.length === 0)
      return;
    entries.push(segments,);
  }
  /**
   Give the innermost frame a new reading.

   @param top - the frame the reading's next token is read in
   */
  function replaceTop({ top, }: {
    readonly top: BraceFrame;
  },): void {
    frames[frames.length - 1] = top;
  }
  for (const token of read.tokens) {
    /**
     The frame this token belongs to.
     */
    const frame = frames.at(-1,);
    if (frame === undefined)
      break;
    if (token.kind === 'open') {
      frames.push({
        before: [
          ...frame.before,
          ...frame.names,
        ],
        names: [],
      },);
      continue;
    }
    if (token.kind === 'close') {
      takeEntry({ frame, },);
      frames.pop();
      /**
       The entry the outer list was reading ended with the list that just closed: its names went into that list's
       entries, so the outer frame takes no name of them and reads the next entry afresh.
       */
      const outer = frames.at(-1,);
      if (outer !== undefined) {
        replaceTop({
          top: {
            before: outer.before,
            names: [],
          },
        },);
      }
      continue;
    }
    if (token.kind === 'separator') {
      takeEntry({ frame, },);
      replaceTop({
        top: {
          before: frame.before,
          names: [],
        },
      },);
      continue;
    }
    if (token.kind === 'glob') {
      /**
       A glob entry names every item of the module its own names spell, so that module is a path of its own, and the
       names before the list are the ones the entry names when it writes none.
       */
      entries.push([
        ...frame.before,
        ...frame.names,
      ],);
      replaceTop({
        top: {
          before: frame.before,
          names: [],
        },
      },);
      continue;
    }
    replaceTop({
      top: {
        before: frame.before,
        names: [
          ...frame.names,
          ...token.segments,
        ],
      },
    },);
  }
  return {
    entries,
    end: read.end,
  };
}
