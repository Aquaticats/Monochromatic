/**
 The uses of one crate by another, as the crate split's round 5 counts them: the `crate::`, `super::` and `self::` paths
 one file writes, the module each path names, and the direction the plan's dependency order forbids.

 A path is counted however its beginning is written, because the plan's criterion is about the file a use reaches and not
 about the spelling that reaches it (`doc/planning/cli-git-source-layout-target-tree.md`, "with no use of a program file
 by a library file and no loop"). A `crate::` path names its module from the crate root, and a `super::` or `self::` path
 names its module from the module of the file that holds it, so the module of a path is read from the file's own place in
 the crate as well as from the path's own names.

 An entry of a brace list is a path of its own: `use super::{A, b::c::B}` writes two paths, each of which names a module
 the file may reach, and a reading that counted the list once would count the module before the brace and not the two the
 entries name.

 The plan's own criterion is that a library file uses no program file and that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"), so a use of a library the order puts *above* the file's own
 is a dependency the plan lets a library have, and one the order puts *below* is the direction a loop is made of.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';
import { PROGRAM_CRATE, } from './the-crate-split-rounds-left-reading.ts';

//region The order the crates stand in

/**
 The order the crates stand in for a use of one by another, read from the plan's own decision.

 A library the plan lifts stands at its place in the lift order, which is what
 `layout-placement/the-libraries-the-split-lifts.json` lists; every crate name that folds into the program stands with the
 program, because a file placed under a folded name becomes a folder of the program rather than a package of its own.

 @param lifted - the libraries the plan lifts, in the order it lifts them

 @param folded - the crate names whose files fold into the program

 @returns every crate, the program's own included, in the order a use may run

 @example
 ```ts
 const order = orderOf({ lifted: ['parallel-work-within-a-budget'], folded: ['safe-file-saving'] });
 ```
 */
export function orderOf({
  lifted,
  folded,
}: {
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
},): readonly string[] {
  return [
    ...lifted,
    PROGRAM_CRATE,
    ...folded,
  ];
}

/**
 Whether a crate name is the program's own, which a use of it counts as a use of the program.

 A crate the plan folds into the program is the program's by the plan's decision, so a file placed under that name is a
 program file and a library's use of it is the use round 5 exists to remove.

 @param crate - the crate name to ask about

 @param folded - the crate names whose files fold into the program

 @returns true when a use of that crate's files is a use of the program

 @example
 ```ts
 const isTheProgram = isTheProgram({ crate: 'safe-file-saving', folded: ['safe-file-saving'] });
 ```
 */
export function isTheProgram({
  crate,
  folded,
}: {
  readonly crate: string;
  readonly folded: readonly string[];
},): boolean {
  return (crate === PROGRAM_CRATE) || folded.includes(crate,);
}

/**
 Whether the order puts the named library above the file's own, which the plan lets a library use.

 @param order - the plan's dependency order over the crates

 @param user - the crate the using file stands in

 @param named - the crate the named file stands in

 @returns true when the named library stands before the user's in the order

 @example
 ```ts
 const above = isAbove({ order: DEPENDENCY_ORDER, user: 'starting-and-watching-programs', named: 'safe-file-saving' });
 ```
 */
export function isAbove({
  order,
  user,
  named,
}: {
  readonly order: readonly string[];
  readonly user: string;
  readonly named: string;
},): boolean {
  /**
   The user's place in the order, and the named crate's.
   */
  const places = {
    user: order.indexOf(user,),
    named: order.indexOf(named,),
  };
  if ((places.user === (-1)) || (places.named === (-1)))
    return false;
  return places.named < places.user;
}

//endregion The order the crates stand in

//region The paths one text writes

/**
 The word a path begins with, which says where its names are read from: the crate root, the module of the file that
 holds it, or a module above that one.
 */
export type PathBeginning = 'crate' | 'self' | 'super';

/**
 Every beginning a path may carry, in the order a line about them names them.
 */
export const PATH_BEGINNINGS: readonly PathBeginning[] = [
  'crate',
  'super',
  'self',
];

/**
 The characters that separate one name of a path from the next.
 */
const NAME_SEPARATOR = '::';

/**
 The characters that separate one module of a chain from the next, which are the ones a path separates names with.

 A chain is keyed as one text, so a reading of modules asks for `foundation::private_storage` rather than for a run of
 names it has to search a list for.
 */
export const CHAIN_SEPARATOR: string = NAME_SEPARATOR;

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
 The spelling of a path from the crate root, which this crate's own modules are named through.
 */
const AT_THE_CRATE_ROOT = `crate${NAME_SEPARATOR}`;

/**
 The spelling of a path from the module of the file that holds it.
 */
const AT_THIS_MODULE = `self${NAME_SEPARATOR}`;

/**
 The spelling of a path from the module one step above the file's own.
 */
const AT_THE_MODULE_ABOVE = `super${NAME_SEPARATOR}`;

/**
 How many modules above its own a `super::` path is read from when it carries no second `super::`.
 */
const ONE_MODULE_ABOVE = 1;

/**
 How much one bracket or one brace adds to a count of the ones standing open around a reading.
 */
const ONE_BRACKET = 1;

/**
 The characters that open and close a brace list of a `use` statement, and the one that separates its entries.
 */
const BRACE_OPEN = '{';
const BRACE_CLOSE = '}';
const ENTRY_SEPARATOR = ',';

/**
 The character a glob stands behind, which names every item of a module rather than a module of its own.
 */
const GLOB = '*';

/**
 The character that opens and closes an attribute, which a brace list may carry before an entry.
 */
const ATTRIBUTE_OPEN = '#';
const ATTRIBUTE_BEGIN = '[';
const ATTRIBUTE_END = ']';

/**
 The characters that open one kind of comment, and the ones that end it.
 */
const LINE_COMMENT = '//';
const BLOCK_COMMENT = '/*';
const BLOCK_COMMENT_END = '*/';
const LINE_END = '\n';

/**
 One path a text writes, as a reading of its module needs it.

 `upSteps` counts the `super::` words a path begins with, which is how many modules above the file's own its names are
 read from; it is zero for a path that begins `crate::` or `self::`. `inBraceList` says the path was written as an entry
 of a brace list rather than on its own, which a line about the count says so a reader knows what the count covers.
 */
export type PathInText = {
  readonly beginning: PathBeginning;
  readonly upSteps: number;
  readonly segments: readonly string[];
  readonly inBraceList: boolean;
};

/**
 The spelling a path's first names are written with: the word it begins with, repeated once for each module above its
 own when it begins `super::`.

 @param beginning - the word the path begins with

 @param upSteps - how many `super::` words the path begins with

 @returns the text the path's first name follows

 @example
 ```ts
 const written = writtenBeginningOf({ beginning: 'super', upSteps: 2 });
 ```
 */
export function writtenBeginningOf({
  beginning,
  upSteps,
}: {
  readonly beginning: PathBeginning;
  readonly upSteps: number;
},): string {
  if (beginning === 'crate')
    return AT_THE_CRATE_ROOT;
  if (beginning === 'self')
    return AT_THIS_MODULE;
  return AT_THE_MODULE_ABOVE.repeat(upSteps,);
}

/**
 The path as the file wrote it, which a reader can search the file for.

 @param path - the path a reading found

 @returns the path's beginning and names, as one text

 @example
 ```ts
 const written = pathText({ path: { beginning: 'super', upSteps: 1, segments: ['names'], inBraceList: false } });
 ```
 */
export function pathText({ path, }: {
  readonly path: PathInText;
},): string {
  return `${writtenBeginningOf({
    beginning: path.beginning,
    upSteps: path.upSteps,
  },)}${path.segments.join(NAME_SEPARATOR,)}`;
}

/**
 The word a line names a path's beginning by, which is the text every path of that beginning follows.

 @param beginning - the word the paths begin with

 @returns the beginning as a line about a count of those paths writes it

 @example
 ```ts
 const named = beginningText({ beginning: 'crate' });
 ```
 */
export function beginningText({ beginning, }: {
  readonly beginning: PathBeginning;
},): string {
  return writtenBeginningOf({
    beginning,
    upSteps: ONE_MODULE_ABOVE,
  },);
}

/**
 Where a path begins, and which word it begins with.
 */
type PathBeginningFound = {
  readonly at: number;
  readonly beginning: PathBeginning;
};

/**
 Whether the character before one place in a text is part of a name, which a path's own word must not be.

 A word inside a longer name is no beginning: the `crate::` of `mycrate::thing` is not a path from the crate root, and
 the `self::` of `myself::thing` is not a path from this module.

 @param text - the text to read

 @param at - the place a path's word would begin at

 @returns true when the character before that place may stand in a name

 @example
 ```ts
 const inside = nameTouches({ text: 'mycrate::thing', at: 2 });
 ```
 */
function nameTouches({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  if (at <= 0)
    return false;
  return isNameCharacter({
    line: text,
    index: at - 1,
  },);
}

/**
 The first place at or after one position where a path begins.

 @param text - the text to read

 @param from - the place to read from

 @returns where the path begins and which word it begins with, and nothing when no path begins further on

 @example
 ```ts
 const found = nextBeginning({ text: 'use super::names;', from: 0 });
 ```
 */
function nextBeginning({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): PathBeginningFound | undefined {
  for (let at = from; at < text.length; at += 1) {
    if (nameTouches({
      text,
      at,
    },))
      continue;
    for (const beginning of PATH_BEGINNINGS) {
      if (!text.startsWith(
        writtenBeginningOf({
          beginning,
          upSteps: ONE_MODULE_ABOVE,
        },),
        at,
      ))
        continue;
      return {
        at,
        beginning,
      };
    }
  }
  return undefined;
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
function namesFrom({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): { readonly segments: readonly string[]; readonly end: number } {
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
 separator.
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
  | { readonly kind: 'names'; readonly segments: readonly string[] }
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
  if (text.startsWith(LINE_COMMENT, at,)) {
    /**
     Where the line the comment is written on ends.
     */
    const end = text.indexOf(
      LINE_END,
      at,
    );
    return end === (-1) ? text.length : end;
  }
  if (text.startsWith(BLOCK_COMMENT, at,)) {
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
  if (!text.startsWith(`${ATTRIBUTE_OPEN}${ATTRIBUTE_BEGIN}`, at,))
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
 const read = braceTokensFrom({ text: '{A, b::B}', at: 0 });
 ```
 */
function braceTokensFrom({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly tokens: readonly BraceToken[]; readonly end: number } {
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
    const { segments, end, } = namesFrom({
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
 The frames a brace list stands in with its innermost frame given a new reading.

 @param frames - the frames the reading stands in, the outermost list first

 @param top - the frame the reading's next token is read in

 @returns the frames, with the innermost one the frame given

 @example
 ```ts
 const after = withTop({ frames, top: { before: [], names: [] } });
 ```
 */
function withTop({
  frames,
  top,
}: {
  readonly frames: readonly BraceFrame[];
  readonly top: BraceFrame;
},): readonly BraceFrame[] {
  return [
    ...frames.slice(
      0,
      -1,
    ),
    top,
  ];
}

/**
 The names each entry of one brace list spells, with the names written before the list put in front of each.

 The list's tokens are read once, and a list inside an entry is read as the entries it holds rather than as one more name.
 A glob entry names every item of a module and no module of its own, so it is left out: a reading of every item of a module
 says nothing about which module a use reaches.

 @param text - the text to read

 @param at - the place the brace list's opening brace stands at

 @returns the names of each entry, and the place the list ends at

 @example
 ```ts
 const read = braceListFrom({ text: '{A, b::B}', at: 0 });
 ```
 */
function braceListFrom({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly entries: readonly (readonly string[])[]; readonly end: number } {
  /**
   The entries found so far.
   */
  const entries: (readonly string[])[] = [];
  /**
   The tokens of the list, and the frames the reading stands in, the outermost list first.
   */
  const read = braceTokensFrom({
    text,
    at,
  },);
  let frames: readonly BraceFrame[] = [{
    before: [],
    names: [],
  },];
  /**
   Take the entry the frame's own names spell, when they spell one.
   */
  function takeEntry(frame: BraceFrame,): void {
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
  for (const token of read.tokens) {
    /**
     The frame this token belongs to.
     */
    const frame = frames.at(-1,);
    if (frame === undefined)
      break;
    if (token.kind === 'open') {
      frames = [
        ...frames,
        {
          before: [
            ...frame.before,
            ...frame.names,
          ],
          names: [],
        },
      ];
      continue;
    }
    if (token.kind === 'close') {
      takeEntry(frame,);
      frames = frames.slice(
        0,
        -1,
      );
      continue;
    }
    if (token.kind === 'separator') {
      takeEntry(frame,);
      frames = withTop({
        frames,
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
      frames = withTop({
        frames,
        top: {
          before: frame.before,
          names: [],
        },
      },);
      continue;
    }
    frames = withTop({
      frames,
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

/**
 One path's reading: the paths it writes, which are the path itself and no entry of a brace list, or one path for each
 entry of the list it names; and the place the reading ended at.

 @param text - the text to read

 @param at - the place the path's word begins at

 @param beginning - the word the path begins with

 @returns the paths this one place writes, and where to go on reading

 @example
 ```ts
 const read = onePathFrom({ text: 'super::{a, b}', at: 0, beginning: 'super' });
 ```
 */
function onePathFrom({
  text,
  at,
  beginning,
}: {
  readonly text: string;
  readonly at: number;
  readonly beginning: PathBeginning;
},): { readonly paths: readonly PathInText[]; readonly end: number } {
  /**
   Where the path's first name would begin, which a `super::` path may move up from once for each `super::` it writes.
   */
  const from = { at: at + writtenBeginningOf({
    beginning,
    upSteps: ONE_MODULE_ABOVE,
  },).length, };
  /**
   How many modules above the file's own the path's names are read from.
   */
  let upSteps = 0;
  if (beginning === 'super') {
    upSteps = ONE_MODULE_ABOVE;
    while (text.startsWith(AT_THE_MODULE_ABOVE, from.at,)) {
      upSteps += ONE_MODULE_ABOVE;
      from.at += AT_THE_MODULE_ABOVE.length;
    }
  }
  /**
   The names written on the path's own line, up to the brace list it may open.
   */
  const { segments, end, } = namesFrom({
    text,
    from: from.at,
  },);
  if (text.charAt(end,) !== BRACE_OPEN) {
    return {
      paths: [{
        beginning,
        upSteps,
        segments,
        inBraceList: false,
      },],
      end,
    };
  }
  /**
   The entries of the list this path opens, each with the names written before the list in front of it.
   */
  const list = braceListFrom({
    text,
    at: end,
  },);
  return {
    paths: list.entries.map(function entryOf(names) {
      return {
        beginning,
        upSteps,
        segments: [
          ...segments,
          ...names,
        ],
        inBraceList: true,
      };
    },),
    end: list.end,
  };
}

/**
 The paths one text writes, in the order the text writes them, each entry of a brace list a path of its own.

 A path is read wherever the text writes one, in a body and in a comment alike, because a reader of this reading that
 skipped one kind of text would count a use in one file and nothing of the same use in another. What a text says in its
 words rather than in its code is a path this reading counts, which is a limit of reading a text rather than a tree.

 @param text - one source file's text

 @returns every path the text writes

 @example
 ```ts
 const paths = pathsIn({ text: 'use crate::foundation::private_storage::rename_noreplace;' });
 ```
 */
export function pathsIn({ text, }: {
  readonly text: string;
},): readonly PathInText[] {
  /**
   The paths found so far.
   */
  const paths: PathInText[] = [];
  /**
   Where the next path begins, and nothing once none stands further on.
   */
  const found = { beginning: nextBeginning({
    text,
    from: 0,
  },), };
  while (found.beginning !== undefined) {
    /**
     The paths this one beginning writes.
     */
    const read = onePathFrom({
      text,
      at: found.beginning.at,
      beginning: found.beginning.beginning,
    },);
    paths.push(...read.paths,);
    found.beginning = nextBeginning({
      text,
      from: read.end,
    },);
  }
  return paths;
}

//endregion The paths one text writes

//region The module one path names

/**
 The module one `crate::` path names: the first name of it the plan places.

 `crate::foundation::private_storage` names the module `private_storage` in the folder `foundation`, and `crate::lock`
 names the folder's own module, so a path is read name by name and the first one the data knows is the module.

 @param segments - the path's names, in the order the text writes them

 @param chainsByName - each module the plan places, by its own name

 @returns the run of modules the named module stands inside, and nothing when no name is a module the plan places

 @example
 ```ts
 const module = namedFromTheCrateRoot({ segments: ['foundation', 'private_storage'], chainsByName });
 ```
 */
function namedFromTheCrateRoot({
  segments,
  chainsByName,
}: {
  readonly segments: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
},): { readonly chain?: readonly string[] } {
  /**
   The first name the plan places, which is the module the path names.
   */
  const named = segments.find(function placed(segment) {
    return chainsByName.has(segment,);
  },);
  if (named === undefined)
    return {};
  return { chain: chainsByName.get(named,) ?? [], };
}

/**
 The module one `super::` or `self::` path names: the longest run of its names, after the module it is read from, that a
 file the plan places stands in.

 The path is resolved from the module of the file that holds it, one module up for each `super::` it writes, and its names
 are then read from there. The longest run the plan places is the module it names, and when no run is a module the plan
 places the path names an item of the module it started from: `super::A_NAME` reaches the file above the one that holds it.
 A path whose first name is a module the tree holds and the plan places nowhere is no item of that module but a module the
 reading cannot place, and a path never names the module above the one it is read from.

 @param path - the path a text writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, placed or not, by the same run of names

 @returns the run of names that is the module, and nothing when the path names a module nothing places

 @example
 ```ts
 const module = namedFromThisModule({ path, ownChain, moduleChains, treeChains });
 ```
 */
function namedFromThisModule({
  path,
  ownChain,
  moduleChains,
  treeChains,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
},): { readonly chain?: readonly string[] } {
  /**
   The modules the path's names are read from, which the file's own chain gives.
   */
  const base = ownChain.slice(
    0,
    ownChain.length - path.upSteps,
  );
  /**
   The names the path resolves to, from the module it is read from to the last name it writes.
   */
  const resolved = [
    ...base,
    ...path.segments,
  ];
  /**
   The longest run of those names, below the module the path is read from, that the plan places.
   */
  for (let length = resolved.length; length > base.length; length -= 1) {
    /**
     The run of that length.
     */
    const chain = resolved.slice(
      0,
      length,
    );
    if (moduleChains.has(chain.join(CHAIN_SEPARATOR,),))
      return { chain, };
  }
  /**
   The first name the path writes, as the name of a module of the module it is read from.
   */
  const first = path.segments.at(0,);
  if (first === undefined)
    return moduleChains.has(base.join(CHAIN_SEPARATOR,),) ? { chain: base, } : {};
  if (treeChains.has([
    ...base,
    first,
  ].join(CHAIN_SEPARATOR,),))
    return {};
  if (moduleChains.has(base.join(CHAIN_SEPARATOR,),))
    return { chain: base, };
  return {};
}

/**
 The module one path names, read from the module of the file that holds it.

 A `crate::` path is read from the crate root, and a `super::` or `self::` path is read from the module of the file that
 holds it. Both answer the run of names the module stands under, which the reading of the file's placement turns into the
 crate the module is placed in.

 @param path - the path a text writes

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param chainsByName - each module the plan places, by its own name

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, placed or not, by the same run of names

 @returns the run of names that is the module, and nothing when the path names a module nothing places

 @example
 ```ts
 const module = moduleNamedByAPath({ path, ownChain, chainsByName, moduleChains, treeChains });
 ```
 */
export function moduleNamedByAPath({
  path,
  ownChain,
  chainsByName,
  moduleChains,
  treeChains,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
},): { readonly chain?: readonly string[] } {
  if (path.beginning === 'crate') {
    return namedFromTheCrateRoot({
      segments: path.segments,
      chainsByName,
    },);
  }
  return namedFromThisModule({
    path,
    ownChain,
    moduleChains,
    treeChains,
  },);
}

//endregion The module one path names
