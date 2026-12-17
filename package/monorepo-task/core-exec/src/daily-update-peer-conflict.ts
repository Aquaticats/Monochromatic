/**
 Reads pnpm's `ERR_PNPM_PEER_DEP_ISSUES` block: which packages stand at a version that cannot satisfy the peers around
 them, and what each of those peers asks for.

 pnpm draws the block in `render_peer_issues` and `render_error`
 (`pnpm/crates/deps-inspection-peers/src/render.rs:41` and `pnpm/crates/deps-inspection-peers/src/lib.rs:147` in
 12.23.0): a heading per workspace project, then one `✕ <label> <peer>` section per issue, carrying the version found
 installed and the ranges wanted with the packages that want them, then two closing hints. The block is read here rather
 than asked of another pnpm command, because the reading has to be of the resolution that just failed, and because the
 block's own text is what the owner is told.

 @module
 */

//region Constants

/**
 pnpm's diagnostic code for a resolution its peer check refused.
 */
export const PEER_ISSUES_CODE = 'ERR_PNPM_PEER_DEP_ISSUES';

/**
 What opens the block, and the only line that names the failure for a person skimming a journal.
 */
const BLOCK_HEADER = `[${PEER_ISSUES_CODE}] Unmet peer dependencies`;

/**
 The marker every issue section starts with.
 */
const SECTION_MARKER = '✕';

/**
 What pnpm writes before the version it found installed.
 */
const INSTALLED_PREFIX = 'Installed:';

/**
 What pnpm writes before the ranges the peers ask for.
 */
const WANTED_PREFIX = 'Wanted:';

/**
 What starts one of the two closing hints, which end the block.
 */
const HINT_PREFIX = 'hint:';

/**
 Label pnpm prints for a peer that is present at a version its dependents refuse.
 */
const UNMET_LABEL = 'unmet peer';

/**
 Label pnpm prints for a peer whose dependents ask for ranges no single version satisfies.
 */
const CONFLICTING_LABEL = 'conflicting peer';

/**
 Label pnpm prints for a peer nothing in the tree provides.
 */
const MISSING_LABEL = 'missing peer';

/**
 What ends a range line in the `Wanted:` block.
 */
const RANGE_END = ':';

//endregion Constants

//region Constants

/**
 Answer of {@link sectionOf} for a line that starts no issue section.
 A `unique symbol`; callers narrow with `=== NO_SECTION`.
 */
export const NO_SECTION: unique symbol = Symbol('the line starts no issue section',);

/**
 Answer of {@link peerConflictOf} for output that carries no peer-dependency block.
 A `unique symbol`; callers narrow with `=== NO_PEER_CONFLICT`.
 */
export const NO_PEER_CONFLICT: unique symbol = Symbol('the output prints no peer-dependency block',);

/**
 Value of {@link IssueInProgress.rangeIndent} before a section's first range line is read.
 */
const NO_RANGE_READ = -1;

//endregion Constants

//region Types

/**
 The label one section header carries, and the peer it names.
 */
export type PeerSection = {
  /**
   Which of pnpm's three verdicts it carries.
   */
  readonly kind: PeerIssue['kind'];
  /**
   Name of the peer it is about.
   */
  readonly peer: string;
};

/**
 One range a peer is wanted at, and the packages that want it there.
 */
export type PeerWish = {
  /**
   Name of the peer, such as `@luma.gl/engine`.
   */
  readonly peer: string;
  /**
   Range as pnpm printed it, such as `~9.4.0`.
   */
  readonly range: string;
  /**
   Packages that declare it, as `name@version`, in the order pnpm printed them.
   */
  readonly wanters: readonly string[];
};

/**
 One section of the block: a peer that cannot be satisfied, and what the tree wants of it.
 */
export type PeerIssue = {
  /**
   Which of pnpm's three verdicts this section carries.
   */
  readonly kind: 'conflicting' | 'missing' | 'unmet';
  /**
   Name of the peer this section is about.
   */
  readonly peer: string;
  /**
   Version found installed, or the empty string for a section that names none.
   */
  readonly installed: string;
  /**
   Ranges the peers ask for, with the packages that ask for them.
   */
  readonly wants: readonly PeerWish[];
};

/**
 A read of pnpm's block: every issue it lists, and the block's own text.
 */
export type PeerConflict = {
  /**
   One entry per section, in the order pnpm printed them.
   */
  readonly issues: readonly PeerIssue[];
  /**
   The block verbatim, from its first line through the closing hints, so the owner can be shown pnpm's own words.
   */
  readonly text: string;
};

/**
 An issue while it is being read: its version found installed is only known once its `Installed:` line is met.
 */
type IssueInProgress = {
  /**
   The issue's kind.
   */
  readonly kind: PeerIssue['kind'];
  /**
   The peer it is about.
   */
  readonly peer: string;
  /**
   Version found installed, empty while no line has named one.
   */
  installed: string;
  /**
   Ranges read so far, whose packages are still being added.
   */
  readonly wants: {
    peer: string;
    range: string;
    wanters: string[]
  }[];
  /**
   Indent of the range lines in this section, or {@link NO_RANGE_READ} before the first one.
   */
  rangeIndent: number;
};

//endregion Types

//region Reading

/**
 How far a line is indented, counted in spaces.
 A tab counts as one space: pnpm writes spaces, so the count only orders lines against each other.

 @param line - one line as printed

 @returns the number of leading whitespace characters

 @example
 ```ts
 indentOf('  key'); // 2
 ```
 */
export function indentOf(line: string,): number {
  for (let at = 0; at < line.length; at += 1) {
    if ((line.charAt(at,) !== ' ') && (line.charAt(at,) !== '\t'))
      return at;
  }
  return line.length;
}

/**
 The label a section header carries, and the peer it names.

 @param line - one line, without its trailing newline

 @returns the kind and the peer, or {@link NO_SECTION} for a line that starts no section

 @example
 ```ts
 sectionOf('  ✕ unmet peer @luma.gl/engine'); // { kind: 'unmet', peer: '@luma.gl/engine' }
 ```
 */
export function sectionOf(line: string,): PeerSection | typeof NO_SECTION {
  /**
   The line without its indentation.
   */
  const trimmed = line.trim();
  if (!trimmed.startsWith(`${SECTION_MARKER} `,))
    return NO_SECTION;
  /**
   The label and the peer name after the marker.
   */
  const rest = trimmed.slice(SECTION_MARKER.length,)
    .trim();
  for (const [label, kind,] of [
    [
      UNMET_LABEL,
      'unmet',
    ],
    [
      CONFLICTING_LABEL,
      'conflicting',
    ],
    [
      MISSING_LABEL,
      'missing',
    ],
  ] as const) {
    if (rest.startsWith(`${label} `,)) {
      return {
        kind,
        peer: rest.slice(label.length,)
          .trim(),
      };
    }
  }
  return NO_SECTION;
}

/**
 Reads a section's body: the version found installed, then one range line per range and one line per package that wants
 it.

 @param issue - the section being read, whose ranges and range indent this fills in

 @param line - one line of the section's body
 */
function readBody({
  issue,
  line,
}: {
  readonly issue: IssueInProgress;
  readonly line: string;
},): void {
  /**
   The line without its indentation, and with trailing space removed.
   */
  const trimmed = line.trimEnd()
    .trimStart();
  if (trimmed === '')
    return;
  if (trimmed.startsWith(INSTALLED_PREFIX,)) {
    issue.installed = trimmed.slice(INSTALLED_PREFIX.length,)
      .trim();
    return;
  }
  if (trimmed.startsWith(WANTED_PREFIX,))
    return;
  /**
   Where this line sits, which tells a range from the packages that want it.
   */
  const indent = indentOf(line,);
  if ((issue.rangeIndent === NO_RANGE_READ) || (indent <= issue.rangeIndent)) {
    issue.rangeIndent = indent;
    issue.wants
      .push({
        peer: issue.peer,
        range: trimmed.endsWith(RANGE_END,) ? trimmed.slice(
          0,
          -RANGE_END.length,
        ) : trimmed,
        wanters: [],
      },);
    return;
  }
  /**
   The range line this package belongs to, which is the last one read.
   */
  const current = issue.wants
    .at(-1,);
  if (current === undefined)
    return;
  current.wanters
    .push(trimmed,);
}

/**
 Whether a line belongs to the block at all, which the first line outside it answers.

 @param line - one line

 @returns true for a blank line, an indented one, a section header, a project heading or a hint

 @example
 ```ts
 belongsToBlock('  ✕ missing peer x'); // true
 belongsToBlock('[info] [1.7.0] pnpm update failed'); // false
 ```
 */
function belongsToBlock(line: string,): boolean {
  /**
   The line without its indentation.
   */
  const trimmed = line.trim();
  if (trimmed === '')
    return true;
  if ((trimmed === SECTION_MARKER) || trimmed.startsWith(`${SECTION_MARKER} `,))
    return true;
  if (trimmed.startsWith(HINT_PREFIX,))
    return true;
  // A project heading is the only indented-free line that is not blank, a header or a hint.
  if (!line.startsWith(' ',))
    return !trimmed.startsWith('[');
  return true;
}

/**
 Reads pnpm's peer-dependency block out of a command's output.

 @param output - the text a command printed, both streams interleaved

 @returns every issue the block lists with the block's own text, or `undefined` when the command printed no block

 @example
 ```ts
 peerConflictOf('x\n[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies\n  ✕ unmet peer a\n    Installed: 2.0.0\n');
 ```
 */
export function peerConflictOf(output: string,): PeerConflict | typeof NO_PEER_CONFLICT {
  /**
   The output split into lines, without carriage returns.
   */
  const lines = output.split('\n',)
    .map(function withoutCarriageReturn(line,) {
      return line.endsWith('\r',) ? line.slice(
        0,
        -1,
      ) : line;
    },);
  /**
   Position of the block's first line.
   */
  const start = lines.findIndex(function isHeader(line,) {
    return line.trim() === BLOCK_HEADER;
  },);
  if (start === (-1))
    return NO_PEER_CONFLICT;
  /**
   Lines of the block, which end at the first line that belongs to something else.
   */
  const blockLines: string[] = [
    lines[start] ?? BLOCK_HEADER,
  ];
  /**
   The issues read so far, and the one the current line belongs to.
   */
  const issues: IssueInProgress[] = [];
  /**
   The section a line continues, kept in one place so the walk reads it without a mutable binding of its own.
   */
  const open: IssueInProgress[] = [];
  /**
   The walk itself: it stops at the first line that belongs to something else, and it reads the closing hints as text
   only, because their indented lines are pnpm's advice rather than an issue's body.
   */
  (function walk(): void {
    /**
     Whether the walk has reached the closing hints, whose indented lines are pnpm's advice rather than a body.
     */
    let inHints = false;
    for (const line of lines.slice(start + 1,)) {
      if (!belongsToBlock(line,))
        break;
      blockLines.push(line,);
      /**
       The section this line starts, when it starts one.
       */
      const section = sectionOf(line,);
      if (section !== NO_SECTION) {
        /**
         The section being opened.
         */
        const issue: IssueInProgress = {
          ...section,
          installed: '',
          wants: [],
          rangeIndent: NO_RANGE_READ,
        };
        issues.push(issue,);
        open.push(issue,);
        continue;
      }
      // The closing hints are pnpm's advice, not part of any issue, so they end the sections and are only kept as text.
      if (line.trim()
        .startsWith(HINT_PREFIX,))
        inHints = true;
      if (inHints)
        continue;
      /**
       The section this line continues, when a section is open and the line is part of its body rather than a heading.
       */
      const current = open.at(-1,);
      if ((current === undefined) || (!line.startsWith(' ',)))
        continue;
      readBody({
        issue: current,
        line,
      },);
    }
  })();
  if (issues.length === 0)
    return NO_PEER_CONFLICT;
  return {
    issues: issues.map(function finished(issue: Readonly<{
      kind: PeerIssue['kind'];
      peer: string;
      installed: string;
      wants: readonly PeerWish[];
    }>,): PeerIssue {
      return {
        kind: issue.kind,
        peer: issue.peer,
        installed: issue.installed,
        wants: issue.wants,
      };
    },),
    text: blockLines.join('\n',)
      .trimEnd(),
  };
}

//endregion Reading

//region Reading a conflict as a whole

/**
 Every package the block names as installed at a version, with that version, once each.

 @param conflict - the read block

 @returns one entry per package, in the order the block lists them

 @example
 ```ts
 installedPackages(conflict); // [{ name: '@luma.gl/engine', version: '10.0.0' }]
 ```
 */
export function installedPackages(conflict: PeerConflict,): readonly {
  readonly name: string;
  readonly version: string
}[] {
  /**
   One entry per package name, the first version the block names kept for it.
   */
  const versions = new Map<string, string>();
  for (const issue of conflict.issues) {
    if ((issue.kind === 'unmet') && (issue.installed !== '')
      && (!versions.has(issue.peer,)))
      versions.set(
        issue.peer,
        issue.installed,
      );
  }
  return [...versions,].map(function entry([name, version,]: readonly [
    string,
    string
  ],) {
    return {
      name,
      version,
    };
  },);
}

/**
 Every range the block names for a peer, merged across the sections that name it, with the packages wanting it.

 @param conflict - the read block

 @returns one entry per peer and range, in the order the block first names them

 @example
 ```ts
 wishes(conflict); // [{ peer: '@luma.gl/core', range: '~9.4.0', wanters: ['@deck.gl/layers@9.4.2'] }]
 ```
 */
export function wishes(conflict: PeerConflict,): readonly PeerWish[] {
  /**
   One entry per peer and range, keyed by both, so two sections naming the same range say it once.
   */
  const merged = new Map<string, {
    peer: string;
    range: string;
    wanters: string[]
  }>();
  for (const issue of conflict.issues) {
    for (const wish of issue.wants) {
      /**
       Key of one peer's range.
       */
      const key = `${wish.peer}\u0000${wish.range}`;
      /**
       The entry this range already has, or a new one.
       */
      const existing = merged.get(key,);
      if (existing === undefined) {
        merged.set(
          key,
          {
            peer: wish.peer,
            range: wish.range,
            wanters: [...wish.wanters,],
          },
        );
        continue;
      }
      for (const wanter of wish.wanters) {
        if (!existing.wanters
          .includes(wanter,))
          existing.wanters
            .push(wanter,);
      }
    }
  }
  return [...merged.values(),];
}

/**
 The packages that want one package at a range, which are the ones a hold waits for.

 @param wishes - every range the block names

 @param name - the package a hold puts back

 @param installed - the version the hold puts back, whose ranges are the ones a wanter must leave

 @returns the packages wanting it at a range, in the block's order, once each

 @example
 ```ts
 wantersOf(conflictWishes, '@luma.gl/engine').wanting; // ['@deck.gl/layers@9.4.2']
 ```
 */
export function wantersOf({
  wishes: wishesOfConflict,
  name,
  installed,
}: {
  readonly wishes: readonly PeerWish[];
  readonly name: string;
  readonly installed: string;
},): readonly string[] {
  /**
   Packages wanting the held version, in the order the block lists them.
   */
  const wanters: string[] = [];
  for (const wish of wishesOfConflict) {
    if (wish.peer !== name)
      continue;
    for (const wanter of wish.wanters) {
      // A wanter asking for the version that stands installed is not the one a hold waits for.
      if ((wanter !== `${name}@${installed}`) && (!wanters.includes(wanter,)))
        wanters.push(wanter,);
    }
  }
  return wanters;
}

//endregion Reading a conflict as a whole
