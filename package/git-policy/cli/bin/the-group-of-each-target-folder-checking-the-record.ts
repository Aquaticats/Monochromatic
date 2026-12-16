/**
 Every way the group file, the placement data, the decided rows and the lifts file disagree, and the refusal that names
 each of them.

 The check reads no file: it is handed the record as a reading uses it and the target folders and library lists the four
 row sources give, so the same rules judge this checkout's record and a fixture's.

 Unapproved and non-final: the owner declares completion.
 */
import {
  TheGroupOfEachTargetFolderError,
  type PlacementLists,
  type TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder-what-the-record-holds.ts';
import {
  beginsAsAPlaceholder,
  isOneSentence,
  onlyRepeatsTheFolderName,
} from './the-group-of-each-target-folder-the-sentence-a-row-holds.ts';

//region The words a name is read by

/**
 The words Rust keeps for itself, which are no module name even when they read like one.
 */
const RUST_KEYWORDS: ReadonlySet<string> = new Set([
  'abstract',
  'as',
  'async',
  'await',
  'become',
  'box',
  'break',
  'const',
  'continue',
  'crate',
  'do',
  'dyn',
  'else',
  'enum',
  'extern',
  'false',
  'final',
  'fn',
  'for',
  'if',
  'impl',
  'in',
  'let',
  'loop',
  'macro',
  'match',
  'mod',
  'move',
  'mut',
  'override',
  'priv',
  'pub',
  'ref',
  'return',
  'self',
  'Self',
  'static',
  'struct',
  'super',
  'trait',
  'true',
  'try',
  'type',
  'typeof',
  'unsafe',
  'unsized',
  'use',
  'virtual',
  'where',
  'while',
  'yield',
],);

/**
 Whether a name is one a Rust module may have: a lowercase letter first, then lowercase letters, digits and underscores,
 as the folder of this crate's module tree spells it.

 @param name - the folder name the record spells

 @returns whether the name is a Rust module name

 @example
 ```ts
 isARustModuleName({ name: 'the_group_of_each_target_folder' });
 ```
 */
function isARustModuleName({
  name,
}: {
  readonly name: string;
},): boolean {
  /**
   The name's first character, which a module name spells as a lowercase letter.
   */
  const [first,] = name;
  if (first === undefined)
    return false;
  if ((first < 'a') || (first > 'z'))
    return false;
  for (const character of name.slice(1)) {
    /**
     Whether the character is a lowercase letter a module name holds.
     */
    const isLetter = (character >= 'a') && (character <= 'z');
    /**
     Whether the character is a digit a module name holds.
     */
    const isDigit = (character >= '0') && (character <= '9');
    if ((!isLetter) && (!isDigit)
      && (character !== '_'))
      return false;
  }
  return true;
}

//endregion The words a name is read by

//region Checking the record

/**
 Every way the record, the placement data and the lifts file disagree.

 @param theGroup - the record as it was read

 @param placement - the target folders and the library lists

 @returns each finding, naming the folder or the name it is about

 @example
 ```ts
 const findings = findingsOfTheGroup({ theGroup: read.theGroup, placement: read.placement });
 ```
 */
export function findingsOfTheGroup({
  theGroup,
  placement,
}: {
  readonly theGroup: TheGroupOfEachTargetFolder;
  readonly placement: PlacementLists;
},): readonly string[] {
  /**
   Each finding, in the order the checks meet it.
   */
  const findings: string[] = [];
  /**
   The shelf that names each folder, and the one that names it again when two do.
   */
  const shelfOfFolder = new Map<string, string>();
  for (const [name, shelf] of theGroup.shelves) {
    for (const child of shelf.children) {
      /**
       The shelf that already names this child, when one does.
       */
      const named = shelfOfFolder.get(child,);
      if (named !== undefined)
        findings.push(`the folder ${child} stands under two shelves: ${named} and ${name}`);
      shelfOfFolder.set(
        child,
        name,
      );
    }
  }
  /**
   The folder each lifted library's own folders stand under until its lift.
   */
  const liftedFolderOf = new Map<string, string>();
  for (const [crate, library] of theGroup.libraries) {
    if (library.stands === 'lifted')
      liftedFolderOf.set(
        crate,
        library.spelled_as,
      );
  }

  for (const [key, row] of theGroup.rows) {
    if (!placement.targets
      .has(key,))
      findings.push(`the row ${key} names a target folder no row source holds`);
    /**
     The sentence saying what the folder holds, which every row must carry before anything moves.
     */
    const sentence = row.what_it_holds;
    if ((sentence === undefined) || (sentence.trim() === ''))
      findings.push(`the row ${key} holds no sentence saying what it holds`);
    else if (!isOneSentence(sentence,))
      findings.push(`the row ${key} says what it holds in more than one sentence`);
    else if (beginsAsAPlaceholder({ sentence, },))
      findings.push(`the row ${key} says what it holds in a placeholder sentence beginning "to be named"`);
    else if (onlyRepeatsTheFolderName({
      sentence,
      folder: row.folder,
    },))
      findings.push(`the row ${key} says what it holds in words that only repeat the folder's name`);
    /**
     The folder the row's lifted library spells, when the crate is lifted.
     */
    const lifted = liftedFolderOf.get(row.crate,);
    if (lifted !== undefined) {
      if (row.stands_under !== lifted)
        findings.push(`the row ${key} stands under ${row.stands_under} and the lifted library ${row.crate} stands under ${lifted}`);
      continue;
    }
    if (!theGroup.shelves
      .has(row.stands_under,)) {
      findings.push(`the row ${key} stands under ${row.stands_under}, which is no shelf of this file`);
      continue;
    }
    /**
     The shelf that names the row's folder.
     */
    const named = shelfOfFolder.get(row.folder,);
    if (named !== row.stands_under)
      findings.push(`the row ${key} says ${row.stands_under} and the shelf that names it says ${String(named,)}`);
  }

  for (const one of placement.targets) {
    if (!theGroup.rows
      .has(one,))
      findings.push(`the target folder ${one} has no row`);
    /**
     The crate the target folder belongs to.
     */
    const crate = one.split('/',)[0] ?? '';
    /**
     The target folder's own name.
     */
    const folder = one.split('/',)[1] ?? '';
    if (liftedFolderOf.has(crate,))
      continue;
    if (!shelfOfFolder.has(folder,))
      findings.push(`the target folder ${one} stands under no shelf`);
  }

  for (const [name, shelf] of theGroup.shelves) {
    /**
     The folders this shelf holds, which a group and an entry read alike.
     */
    const { children, } = shelf;
    if (shelf.kind === 'group') {
      if (children.length < 2)
        findings.push(`the group ${name} holds one folder only, and a group holds two or more`);
      if (children.includes(name,)) {
        findings.push(`the group ${name} holds a folder named for the group itself, which the mover and the split's reader`
          + ` place at different paths: give the folder that keeps the old contents a name of its own`);
      }
    }
    if ((shelf.kind === 'entry') && ((children.length !== 1) || (children[0] !== name)))
      findings.push(`the entry ${name} is no entry of one folder named for itself`);
    for (const spelled of [
      name,
      ...children,
    ]) {
      if ((!isARustModuleName({ name: spelled, },)) || RUST_KEYWORDS.has(spelled,))
        findings.push(`${spelled} is no Rust module name`);
    }
  }

  for (const [crate, library] of theGroup.libraries) {
    if (library.spelled_as !== crate.replaceAll(
      '-',
      '_',
    ))
      findings.push(`the crate ${crate} is spelled ${library.spelled_as}`);
    /**
     The target folders the data places under this library's crate.
     */
    const under = [...placement.targets,].filter(function ofCrate(one) {
      return one.startsWith(`${crate}/`,);
    },);
    if (library.holds_target_folders !== (under.length > 0))
      findings.push(`the library ${crate} says it holds ${library.holds_target_folders ? '' : 'no '}target folders and the data holds ${String(under.length)}`);
    if ((!library.holds_target_folders) || (library.stands !== 'lifted'))
      continue;
    for (const one of under) {
      /**
       The row of the folder the data places under the library.
       */
      const row = theGroup.rows
        .get(one,);
      if ((row !== undefined) && (row.stands_under !== library.spelled_as))
        findings.push(`the library folder ${one} does not stand under ${library.spelled_as}`);
    }
  }
  for (const crate of [
    ...placement.folded,
    ...placement.lifted,
  ]) {
    if (!theGroup.libraries
      .has(crate,))
      findings.push(`the crate ${crate} has no library row in the record`);
  }
  return findings;
}

/**
 Check the record whole, and refuse it with every finding when it does not hold.

 @param theGroup - the record as it was read

 @param placement - the target folders and the library lists

 @throws TheGroupOfEachTargetFolderError naming each finding, when the record disagrees with the data

 @example
 ```ts
 checkTheGroupOfThePlacementData({ theGroup: read.theGroup, placement: read.placement });
 ```
 */
export function checkTheGroupOfThePlacementData({
  theGroup,
  placement,
}: {
  readonly theGroup: TheGroupOfEachTargetFolder;
  readonly placement: PlacementLists;
},): void {
  /**
   Every way the record and the data disagree.
   */
  const findings = findingsOfTheGroup({
    theGroup,
    placement,
  },);
  if (findings.length > 0)
    throw new TheGroupOfEachTargetFolderError(findings,);
}

//endregion Checking the record
