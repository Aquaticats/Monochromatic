/**
 The values a brief carries, and the reading of each of them: the keys every brief holds, the kinds and branch types and `sized_as`
 texts it may name, and one reader per value that answers nothing when the brief holds something this package does not read.

 The shapes are the session's own, written by the rounds that write briefs, and no record of this repository decides them.

 @module
 */

//region The shape of a brief

/**
 The keys a brief carries, exactly: a key this package does not read is refused rather than dropped.
 */
export const BRIEF_KEYS = [
  'kind',
  'name',
  'branch_type',
  'title',
  'body',
  'report',
  'files',
  'waits_for',
  'sized_as',
] as const;

/**
 The two kinds of round a brief is written for.
 */
export const BRIEF_KINDS = [
  'wrapper-rented',
  'driver-host',
] as const;

/**
 One kind of round a brief is written for.
 */
export type BriefKind = (typeof BRIEF_KINDS)[number];

/**
 The branch types a brief's `branch_type` may name, which is the first word of the branch its round works on.
 */
export const BRIEF_BRANCH_TYPES = [
  'fix',
  'feat',
  'test',
  'refactor',
  'docs',
] as const;

/**
 One branch type a brief may name.
 */
export type BriefBranchType = (typeof BRIEF_BRANCH_TYPES)[number];

/**
 The two texts a brief's `sized_as` may carry, which say how a round sized its remedy.
 */
export const BRIEF_SIZED_AS_TEXTS = [
  'fix with a control',
  'cheapest safe change and one control',
] as const;

/**
 The kinds as words, which is how the kind a brief names is searched for.

 A tuple of literals is no list to search, and widening it is an assignment rather than an assertion.
 */
const BRIEF_KIND_WORDS: readonly string[] = BRIEF_KINDS;

/**
 The branch types as words, read the same way.
 */
const BRIEF_BRANCH_TYPE_WORDS: readonly string[] = BRIEF_BRANCH_TYPES;

/**
 The `sized_as` texts as words, read the same way.
 */
const BRIEF_SIZED_AS_WORDS: readonly string[] = BRIEF_SIZED_AS_TEXTS;

/**
 One brief, as a file of briefs holds it, with every check behind it passed.
 */
export type Brief = {
  /**
   The kind of round the brief is written for.
   */
  readonly kind: BriefKind;

  /**
   The round's name, which its prompt, its batch list, its worktree and its scratch folder carry.
   */
  readonly name: string;

  /**
   The type the round's branch begins with.
   */
  readonly branchType: BriefBranchType;

  /**
   The round's title, as its prompt's first line gives it.
   */
  readonly title: string;

  /**
   The round's own sections, from `## What this is` to the paragraph before the workstation section.
   */
  readonly body: string;

  /**
   The round's own report items.
   */
  readonly report: string;

  /**
   The files the round's work touches, which is what keeps two rounds off one file.
   */
  readonly files: readonly string[];

  /**
   The rounds this one waits for, by name, and none when it may start at once.
   */
  readonly waitsFor: readonly string[];

  /**
   How the round sized its remedy.
   */
  readonly sizedAs: string;
};

//endregion The shape of a brief

//region Reading one value

/**
 Reads text a brief must carry.

 @param value - what the brief holds under one key

 @returns the text, or nothing when the brief holds no text there

 @example
 ```ts
 const title = textIn({ value: 'A round', });
 ```
 */
export function textIn({ value, }: { readonly value: unknown },): { readonly text?: string } {
  return (((typeof value) === 'string') && (value.trim() !== '')) ? { text: value, } : {};
}

/**
 Says whether a text is one of the kinds a brief names.

 @param text - the text a brief holds under `kind`

 @returns whether it is one of them

 @example
 ```ts
 const known = isBriefKind('driver-host',);
 ```
 */
function isBriefKind(text: string,): text is BriefKind {
  return BRIEF_KIND_WORDS.includes(text,);
}

/**
 Says whether a text is one of the branch types a brief names.

 @param text - the text a brief holds under `branch_type`

 @returns whether it is one of them

 @example
 ```ts
 const known = isBriefBranchType('fix',);
 ```
 */
function isBriefBranchType(text: string,): text is BriefBranchType {
  return BRIEF_BRANCH_TYPE_WORDS.includes(text,);
}

/**
 Reads the kind a brief names.

 @param value - what the brief holds under `kind`

 @returns the kind, or nothing when it names none this package reads

 @example
 ```ts
 const { kind } = kindIn({ value: 'wrapper-rented', });
 ```
 */
export function kindIn({ value, }: { readonly value: unknown },): { readonly kind?: BriefKind } {
  /**
   The text the brief holds there.
   */
  const {text} = textIn({ value, },);
  return ((text === undefined) || (!isBriefKind(text,))) ? {} : { kind: text, };
}

/**
 Reads the branch type a brief names.

 @param value - what the brief holds under `branch_type`

 @returns the branch type, or nothing when it names none this package reads

 @example
 ```ts
 const { branchType } = branchTypeIn({ value: 'fix', });
 ```
 */
export function branchTypeIn({ value, }: { readonly value: unknown },): { readonly branchType?: BriefBranchType } {
  /**
   The text the brief holds there.
   */
  const {text} = textIn({ value, },);
  return ((text === undefined) || (!isBriefBranchType(text,))) ? {} : { branchType: text, };
}

/**
 Reads the `sized_as` text a brief carries.

 @param value - what the brief holds under `sized_as`

 @returns the text, or nothing when it carries neither of the two this package reads

 @example
 ```ts
 const { sizedAs } = sizedAsIn({ value: 'fix with a control', });
 ```
 */
export function sizedAsIn({ value, }: { readonly value: unknown },): { readonly sizedAs?: string } {
  /**
   The text the brief holds there.
   */
  const {text} = textIn({ value, },);
  return ((text === undefined) || (!BRIEF_SIZED_AS_WORDS.includes(text,))) ? {} : { sizedAs: text, };
}

/**
 Reads a list of names a brief must carry.

 @param value - what the brief holds under one key

 @returns the list, or nothing when the brief holds no list of non-empty texts there

 @example
 ```ts
 const files = listOfNamesIn({ value: ['a.ts',], });
 ```
 */
export function listOfNamesIn({ value, }: { readonly value: unknown },): { readonly names?: readonly string[] } {
  if (!Array.isArray(value,)) {
    return {};
  }
  /**
   The entries that are names rather than something else.
   */
  const names = value.flatMap(function nameOf(entry,) {
    /**
     The entry as text, when it is text.
     */
    const {text} = textIn({ value: entry, },);
    return (text === undefined) ? [] : [text,];
  },);
  // An entry that is no name leaves the list shorter than the array, which is what refuses the whole list.
  return (names.length === value.length) ? { names, } : {};
}

//endregion Reading one value
