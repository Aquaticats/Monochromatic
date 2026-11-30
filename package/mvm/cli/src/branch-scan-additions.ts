/**
 What one branch adds to another, cut into the places a scan reads: the lines a
 diff adds, the names of the files it makes, and the lines of the messages it
 commits.

 A scan reports a place, never the text it read there, so every piece of text this
 module hands on carries where it stands: a file and a line for an added line, the
 path alone for a file's name, and a commit with a line of its message. The three
 readers below take what `git` prints and make no call of their own, so a test
 hands them a recorded answer and no repository is touched.

 @module
 */

//region Places a scan reads

/**
 A line the branch adds to a file, numbered as the file numbers it.
 */
export type AddedLineLocation = {
  readonly kind: 'added-line';
  readonly path: string;
  readonly line: number;
};

/**
 The name of a file the branch makes, which has no line of its own.
 */
export type NewFileNameLocation = {
  readonly kind: 'new-file-name';
  readonly path: string;
};

/**
 A line of a file the branch carries, which the branch may add nothing to: one
 round's own evidence, or a file `main` holds that the branch carries along.
 */
export type TreeLineLocation = {
  readonly kind: 'tree-line';
  readonly path: string;
  readonly line: number;
};

/**
 A line of a commit's message, numbered as the message numbers it.
 */
export type CommitMessageLineLocation = {
  readonly kind: 'commit-message-line';
  readonly commit: string;
  readonly line: number;
};

/**
 Where one piece of a branch's text stands.
 
 A finding prints this place, which is the whole of what a person needs to mend it
 and nothing of what a scan matched.
 */
export type ScanLocation =
  | AddedLineLocation
    | NewFileNameLocation
    | TreeLineLocation
    | CommitMessageLineLocation;

/**
 One piece of a branch's text, and where it stands.
 */
export type ScannedText = {
  readonly location: ScanLocation;
  readonly text: string;
};

/**
 The place one piece of text stands at, as the first column of a finding prints
 it.
 
 @param location - the place to render
 
 @returns a path and a line, a path alone, or the commit and the message's line

 @example
 ```ts
 locationText({ location: { kind: 'new-file-name', path: 'README.md' } }); // 'README.md'
 ```
 */
export function locationText({
  location,
}: {
  readonly location: ScanLocation;
},): string {
  if (location.kind === 'added-line') {
    return `${location.path}:${String(location.line,)}`;
  }
  if (location.kind === 'tree-line') {
    return `${location.path}:${String(location.line,)}`;
  }
  if (location.kind === 'commit-message-line') {
    return `commit ${location.commit}:${String(location.line,)}`;
  }
  return location.path;
}

/**
 The file a place belongs to, which is empty where the place names no file and so
 can be no test file's constant.
 
 @param location - the place to read
 
 @returns the place's path, or the empty string for a commit's message

 @example
 ```ts
 pathOf({ location: { kind: 'new-file-name', path: 'README.md' } }); // 'README.md'
 ```
 */
export function pathOf({
  location,
}: {
  readonly location: ScanLocation;
},): string {
  return (location.kind === 'commit-message-line') ? '' : location.path;
}

//endregion Places a scan reads

//region A diff's added lines

/**
 What a diff's file header line starts with, whose path is the file's name on the
 side the branch makes.
 */
const NEW_SIDE_HEADER_PREFIX = '+++ b/';

/**
 What a diff's file header line starts with when the file is gone, which adds no
 line a scan reads.
 */
const GONE_SIDE_HEADER_PREFIX = '+++ /dev/null';

/**
 What a diff's hunk header line starts with, which names where the new side's
 lines start.
 */
const HUNK_HEADER_PREFIX = '@@';

/**
 What a diff puts in front of a line the branch adds.
 */
const ADDED_LINE_PREFIX = '+';

/**
 What a diff puts in front of a line the file it stands for loses.
 */
const REMOVED_LINE_PREFIX = '-';

/**
 The two characters a hunk header puts in front of the new side's first line.
 */
const NEW_SIDE_SIGN = ' +';

/**
 Cuts one hunk header into the number of the first line the new side holds.
 
 @param hunkHeader - the header line, as `git diff --unified=0` writes it
 
 @returns the number of the new side's first line, or 0 when the header names none

 @example
 ```ts
 firstLineOfNewSide({ hunkHeader: '@@ -7,2 +8,2 @@ export function example(): void {' }); // 8
 ```
 */
function firstLineOfNewSide({
  hunkHeader,
}: {
  readonly hunkHeader: string;
},): number {
  /**
   Where the new side's own words start in the header, or -1 when it names none.
   */
  const at = hunkHeader.indexOf(NEW_SIDE_SIGN,);
  if (at === (-1)) return 0;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readNumber(): number {
    /**
     Read cursor over the digits of the new side's first line.
     */
    let index = at + NEW_SIDE_SIGN.length;
    /**
     Inclusive start of those digits.
     */
    const start = index;
    while ((index < hunkHeader.length)
      && (hunkHeader.charAt(index,) >= '0')
      && (hunkHeader.charAt(index,) <= '9')) {
      index += 1;
    }
    return Number(hunkHeader.slice(
      start,
      index,
    ),);
  })();
}

/**
 Whether a diff's line is a header about the side the diff lost, which is the line
 a file's own header follows.
 
 @param line - one line of what `git diff --unified=0` printed
 
 @returns whether the line opens the lost side of a file

 @example
 ```ts
 isARemovedHeader({ line: '--- a/README.md' }); // true
 isARemovedHeader({ line: '--- ' });            // true
 ```
 */
function isARemovedHeader({
  line,
}: {
  readonly line: string;
},): boolean {
  if (!line.startsWith(REMOVED_LINE_PREFIX,)) return false;
  if (line.startsWith(NEW_SIDE_HEADER_PREFIX,)) return false;
  return !line.startsWith(HUNK_HEADER_PREFIX,);
}

/**
 Every line a diff adds, with the file and the line it lands on.
 
 Only the added lines are read: a line the branch removes already stands in the
 base, which the remote holds, and a scan of a branch reads what it publishes.
 
 @param diff - what `git diff --unified=0` printed
 
 @returns each added line, in the order the diff prints it

 @example
 ```ts
 addedLinesIn({ diff: recordedDiff });
 // [{ location: { kind: 'added-line', path: 'README.md', line: 1 }, text: '...' }]
 ```
 */
export function addedLinesIn({
  diff,
}: {
  readonly diff: string;
},): readonly ScannedText[] {
  /* The IIFE keeps the file and the line counters out of this function's own
     scope: a `let` at a function's root is what `no-function-root-let` refuses. */
  return (function collect(): readonly ScannedText[] {
    /**
     The added lines found so far, in the order the diff prints them.
     */
    const added: ScannedText[] = [];
    /**
     The file the hunk being read lands in, empty before the first header.
     */
    let path = '';
    /**
     The line the new side's next added line lands on.
     */
    let nextLine = 0;
    /**
     Whether the line just read came from the side the diff lost, which is the
     line a file's own header follows.
     */
    let afterARemovedHeader = false;
    for (const line of diff.split('\n',)) {
      /**
       Whether the line is one of a diff's own headers about the file that follows.
       */
      const isAHeaderOfAFile = afterARemovedHeader
        && (line.startsWith(NEW_SIDE_HEADER_PREFIX,) || line.startsWith(GONE_SIDE_HEADER_PREFIX,));
      if (isAHeaderOfAFile) {
        path = line.startsWith(GONE_SIDE_HEADER_PREFIX,)
          ? ''
          : line.slice(NEW_SIDE_HEADER_PREFIX.length,);
        afterARemovedHeader = false;
        continue;
      }
      if (line.startsWith(HUNK_HEADER_PREFIX,)) {
        nextLine = firstLineOfNewSide({ hunkHeader: line, },);
        continue;
      }
      afterARemovedHeader = isARemovedHeader({ line, },);
      if ((path === '') || (!line.startsWith(ADDED_LINE_PREFIX,))) continue;
      added.push({
        location: {
          kind: 'added-line',
          line: nextLine,
          path,
        },
        text: line.slice(ADDED_LINE_PREFIX.length,),
      },);
      nextLine += 1;
    }
    return added;
  })();
}

//endregion A diff's added lines

//region A diff's new file names

/**
 Every file a diff makes, as its path.
 
 A name is read as a line of its own, because a name is the whole of what the
 branch publishes for a file it makes, and a label the branch may not hold reaches
 the remote as soon as the name does.
 
 @param names - what `git diff --name-only --diff-filter=A` printed
 
 @returns each new file's name, in the order git prints it

 @example
 ```ts
 newFileNamesIn({ names: 'doc/evidence/README.md\n' });
 // [{ location: { kind: 'new-file-name', path: 'doc/evidence/README.md' }, text: 'doc/evidence/README.md' }]
 ```
 */
export function newFileNamesIn({
  names,
}: {
  readonly names: string;
},): readonly ScannedText[] {
  /**
   The new files found so far, in the order git prints them.
   */
  const files: ScannedText[] = [];
  for (const line of names.split('\n',)) {
    /**
     The path the line names, without the whitespace a listing ends it with.
     */
    const path = line.trim();
    if (path === '') continue;
    files.push({
      location: {
        kind: 'new-file-name',
        path,
      },
      text: path,
    },);
  }
  return files;
}

//endregion A diff's new file names

//region A log's message lines

/**
 What a commit's own line starts with in the format this scan asks git for, which
 is followed by the commit's short hash.
 */
const COMMIT_LINE_PREFIX = '@';

/**
 Every line of every commit message the branch adds.
 
 A message reaches the remote with the commit and stands in the branch's history
 for good, so a label or an address a message holds is published the moment the
 branch is pushed.
 
 @param log - what `git log --format=@%h%n%B` printed for the branch's own commits
 
 @returns each message line, numbered within its own commit

 @example
 ```ts
 commitMessageLinesIn({ log: '@1a2b3c4d5e\nthe message\n' });
 // [{ location: { kind: 'commit-message-line', commit: '1a2b3c4d5e', line: 1 }, text: 'the message' }]
 ```
 */
export function commitMessageLinesIn({
  log,
}: {
  readonly log: string;
},): readonly ScannedText[] {
  /* The IIFE keeps the commit and the line counters out of this function's own
     scope: a `let` at a function's root is what `no-function-root-let` refuses. */
  return (function collect(): readonly ScannedText[] {
    /**
     The message lines found so far, in the order git prints them.
     */
    const messages: ScannedText[] = [];
    /**
     The commit whose message is being read, empty before the first commit's line.
     */
    let commit = '';
    /**
     The line of that commit's message the next line stands at.
     */
    let line = 0;
    for (const text of log.split('\n',)) {
      if (text.startsWith(COMMIT_LINE_PREFIX,)) {
        commit = text.slice(COMMIT_LINE_PREFIX.length,);
        line = 1;
        continue;
      }
      if (commit === '') continue;
      messages.push({
        location: {
          commit,
          kind: 'commit-message-line',
          line,
        },
        text,
      },);
      line += 1;
    }
    return messages;
  })();
}

//endregion A log's message lines
