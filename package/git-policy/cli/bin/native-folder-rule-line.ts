/**
 What one line of the folder rule's allow list says: the uses it records, the links it says a folder or a group owes, and
 the two shapes those lines take.

 The shapes are the linter's own, which is the reader a person meets today:
 `package/linter/monochromatic-lint/src/layout_link_entries.rs` prints the command that makes a link, and
 `layout_group_summary_links.rs` prints the key of a summary link a group owes. This module answers what a line means and
 nothing about the tree, so a reader of one rule reads one file.
 */
import { readFile, } from 'node:fs/promises';

/**
 The arrow one line of the list writes between the two folders of a use.
 */
const arrow = '->';

/**
 The one word a line of the list starts with that records a use inside a tolerated loop.
 */
const useWord = 'uses';

/**
 The one word a line of the list starts with that records a link a folder owes.
 */
const missingLinkWord = 'missing-link';

/**
 The one word a line of the list starts with that records a summary link a group owes.
 */
const summaryMissingWord = 'summary-missing';

/**
 The one space a line's words are separated by.
 */
const wordSpace = ' ';

/**
 The mark that starts a line of the list which explains the file rather than recording a use.
 */
const commentMark = '#';

/**
 The place of a line's first word, and of the folder that follows it.
 */
const firstWord = 0;

/**
 The place of the folder a `summary-missing` line names.
 */
const secondWord = 1;

/**
 The place of the arrow a `missing-link` line writes.
 */
const thirdWord = 2;

/**
 The place of the target a `missing-link` line names.
 */
const fourthWord = 3;

/**
 How many words a `uses` line holds: its word, the folder, the arrow and the folder it uses.
 */
const useWords = 4;

/**
 How many words a `missing-link` line holds: its word, the folder, the arrow and the target.
 */
const missingLinkWords = 4;

/**
 How many words a `summary-missing` line holds: its word, the group and the entry.
 */
const summaryMissingWords = 3;

/**
 One use the list records, with the line it stands on.

 The pair is the two folders the line names, each written as the list writes it, relative to the crate's root.
 */
export type UseLine = {
  /**
   The line of the list the use stands on.
   */
  readonly line: number;
  /**
   The folder whose code makes the use.
   */
  readonly from: string;
  /**
   The folder the use names.
   */
  readonly to: string;
};

/**
 One line that names a link a folder or a group owes.
 */
export type OwedLine = {
  /**
   The line of the list the finding stands on.
   */
  readonly line: number;
  /**
   The line's own text, trimmed as the list holds it.
   */
  readonly text: string;
  /**
   The folder that owes the link, or the group that owes the summary link.
   */
  readonly from: string;
  /**
   The folder the link points at, or the entry the summary links.
   */
  readonly to: string;
  /**
   Whether this line is a group's summary link, which the group's own `uses` folder holds.
   */
  readonly summary: boolean;
};

/**
 Every use and owed link one list holds, in the order the file holds them, and how many data lines it holds.
 */
export type ListReading = {
  /**
   The uses the list records.
   */
  readonly uses: readonly UseLine[];
  /**
   The links a folder or a group owes.
   */
  readonly owed: readonly OwedLine[];
  /**
   How many data lines the list holds, which is every line but the comments and the empty ones.
   */
  readonly entriesRead: number;
};

/**
 What the search for the use that decides one entry found.

 `found` is the line that decides it, and `absent` is the list holding no such line.
 */
export type UseSearch =
  | {
    /**
     Marks a line the search found.
     */
    readonly kind: 'found';
    /**
     The use that line records.
     */
    readonly use: UseLine;
  }
    | {
    /**
     Marks that the list holds no such line.
     */
      readonly kind: 'absent';
    };

/**
 The two folders one line names, which is what its words hold.
 */
type Folders = {
  /**
   The folder the line starts with.
   */
  readonly from: string;
  /**
   The folder the line names second.
   */
  readonly to: string;
};

/**
 The line a refusal names, which is the file and the line of the list it stands on.
 */
type LinePlace = {
  /**
   The list's path, as every refusal names it.
   */
  readonly path: string;
  /**
   The line of the list.
   */
  readonly line: number;
  /**
   The line's own text, trimmed as the list holds it.
   */
  readonly text: string;
};

/**
 What the list or an entry of it could not be read as, which is no state a retry of a later step mends.

 The tool refuses the whole list rather than guessing: a line it cannot read as one of the three shapes it acts on is a
 line whose owed link nobody can write from this reading.
 */
export class FolderRuleListError extends Error {
  /**
   Names the list and the line, or the entry, that this reading cannot make sense of.

   @param message - what the tool could not read

   @param options - the failure underneath, kept so a reader sees what the operating system answered
   */
  public constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'FolderRuleListError';
  }
}

/**
 The sentence that refuses one line the tool cannot read as the shape its word names.

 @param place - the list, the line and the text it stands on

 @param shape - the shape the line's word takes, which the sentence names

 @returns the sentence, which names the file, the line and the shape

 @example
 ```ts
 unreadableShape({ place: { path: 'folder-rule.txt', line: 1, text: 'missing-link src/a' }, shape: 'missing-link <folder> -> <target>' });
 ```
 */
function unreadableShape({
  place,
  shape
}: {
  readonly place: LinePlace;
  readonly shape: string;
},): string {
  return `${place.path} line ${String(place.line,)} holds \`${place.text}\`, `
    + `which is not the shape a line of this list takes: ${shape}, with the words separated by one space.`;
}

/**
 The two folders one `uses` line names.

 @param words - the line's words, in the order it writes them

 @param place - the list the line stands on, which a refusal names

 @returns the pair

 @throws FolderRuleListError when the line does not hold two folders around an arrow

 @example
 ```ts
 usePair({ words: ['uses', 'src/native/a', '->', 'src/native/b'], place: { path: 'f.txt', line: 1, text: 'uses a -> b' } });
 ```
 */
function usePair({
  words,
  place
}: {
  readonly words: readonly string[];
  readonly place: LinePlace;
},): Folders {
  /**
   The line's first word, which says what the line records.
   */
  const word = words[firstWord];
  /**
   The folder whose code makes the use.
   */
  const from = words[secondWord];
  /**
   The arrow the line writes between its folders.
   */
  const writtenArrow = words[thirdWord];
  /**
   The folder the use names.
   */
  const to = words[fourthWord];
  if ((words.length !== useWords) || (word !== useWord)
    || (writtenArrow !== arrow)
    || (from === undefined)
    || (to === undefined)
    || (from === '')
    || (to === '')) {
    throw new FolderRuleListError(unreadableShape({
      place,
      shape: `${useWord} <folder> ${arrow} <folder>`,
    },),);
  }
  return {
    from,
    to,
  };
}

/**
 The folder and its target one owed-link line names.

 @param words - the line's words, in the order it writes them

 @param place - the list the line stands on, which a refusal names

 @param word - the word the line starts with, which says which shape it takes

 @returns the pair

 @throws FolderRuleListError when the line does not hold the words its word takes

 @example
 ```ts
 owedPair({ words: ['missing-link', 'src/native/a', '->', 'src/native/b'], place, word: 'missing-link' });
 ```
 */
function owedPair({
  words,
  place,
  word
}: {
  readonly words: readonly string[];
  readonly place: LinePlace;
  readonly word: string;
},): Folders {
  /**
   Whether the line records a link a folder owes, which is the one shape that writes an arrow.
   */
  const folderLink = word === missingLinkWord;
  /**
   The shape this line's word takes, which every refusal of the line names.
   */
  const shape = folderLink
    ? `${missingLinkWord} <folder> ${arrow} <target>`
    : `${summaryMissingWord} <group> <entry>`;
  /**
   The folder that owes the link, or the group.
   */
  const from = words[secondWord];
  /**
   The word after the folder, which is the arrow of a `missing-link` line or the entry of a summary line.
   */
  const writtenArrow = words[thirdWord];
  /**
   The target of a `missing-link` line.
   */
  const target = words[fourthWord];
  /**
   The folder the link names, or the entry the summary links.
   */
  const to = folderLink ? target : writtenArrow;
  if ((words.length !== (folderLink ? missingLinkWords : summaryMissingWords))
    || (words[firstWord] !== word)
    || (folderLink && (writtenArrow !== arrow))
    || (from === undefined)
    || (to === undefined)
    || (from === '')
    || (to === '')) {
    throw new FolderRuleListError(unreadableShape({
      place,
      shape,
    },),);
  }
  return {
    from,
    to,
  };
}

/**
 The uses and owed links one allow list holds, read line by line.

 @param text - the list's own text, line by line

 @param path - the list's path, which every refusal names

 @returns every use and owed link, in the order the file holds them, and how many data lines it holds

 @throws FolderRuleListError when a line of one of the three shapes this tool acts on cannot be read as one

 @example
 ```ts
 const reading = readTheList({ text, path: 'layout-allow-list/folder-rule.txt' });
 ```
 */
export function readTheList({
  text,
  path
}: {
  readonly text: string;
  readonly path: string;
},): ListReading {
  /**
   The uses the list records, in the order it writes them.
   */
  const uses: UseLine[] = [];
  /**
   The links the list says a folder or a group owes, in the order it writes them.
   */
  const owed: OwedLine[] = [];
  /**
   Every line's number and text, without the comments and the empty lines.
   */
  const data: {
    readonly line: number;
    readonly text: string
  }[] = [];
  for (const [index, raw,] of text.split('\n',)
    .entries()) {
    /**
     The line's text, trimmed as the list holds it.
     */
    const trimmed = raw.trim();
    if ((trimmed === '') || trimmed.startsWith(commentMark,)) continue;
    data.push({
      line: index + 1,
      text: trimmed,
    },);
  }
  for (const found of data) {
    /**
     The line's words, in the order it writes them.
     */
    const words = found.text
      .split(wordSpace,);
    /**
     The word the line starts with, which says what the line records.
     */
    const word = words[firstWord] ?? '';
    /**
     Where the line stands, which a refusal of it names.
     */
    const place: LinePlace = {
      path,
      line: found.line,
      text: found.text,
    };
    if (word === useWord) {
      uses.push({
        line: found.line,
        ...usePair({
          words,
          place,
        },),
      },);
      continue;
    }
    if ((word !== missingLinkWord) && (word !== summaryMissingWord)) continue;
    owed.push({
      line: found.line,
      text: found.text,
      ...owedPair({
        words,
        place,
        word,
      },),
      summary: word === summaryMissingWord,
    },);
  }
  return {
    uses,
    owed,
    entriesRead: data.length,
  };
}

/**
 The list's own text, read from one path.

 @param path - the list's path

 @returns the file's text

 @throws FolderRuleListError when the file cannot be read

 @example
 ```ts
 const text = await readTheListFile('layout-allow-list/folder-rule.txt');
 ```
 */
export async function readTheListFile(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new FolderRuleListError(
      `the allow list ${path} cannot be read: ${String(error)}`,
      { cause: error, },
    );
  }
}

/**
 The use the list holds for one pair, which is the line that refuses the link joining them.

 @param uses - the uses the list records

 @param from - the folder whose code makes the use

 @param to - the folder the use names

 @returns the first line naming the pair, or that the list names it on no line

 @example
 ```ts
 const found = useOfThePair({ uses, from: 'src/native/a', to: 'src/native/b' });
 ```
 */
export function useOfThePair({
  uses,
  from,
  to
}: {
  readonly uses: readonly UseLine[];
  readonly from: string;
  readonly to: string;
},): UseSearch {
  for (const use of uses) {
    if ((use.from === from) && (use.to === to)) {
      return {
        kind: 'found',
        use,
      };
    }
  }
  return { kind: 'absent', };
}

/**
 The use the list holds naming one folder on either side, which is what refuses a group's summary link.

 @param uses - the uses the list records

 @param folder - the folder the summary is about

 @returns the first line naming that folder on either side, or that no line names it

 @example
 ```ts
 const found = useNamingTheFolder({ uses, folder: 'src/native/group' });
 ```
 */
export function useNamingTheFolder({
  uses,
  folder
}: {
  readonly uses: readonly UseLine[];
  readonly folder: string;
},): UseSearch {
  for (const use of uses) {
    if ((use.from === folder) || (use.to === folder)) {
      return {
        kind: 'found',
        use,
      };
    }
  }
  return { kind: 'absent', };
}
