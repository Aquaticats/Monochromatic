#!/usr/bin/env node
/**
 Write each `uses/` link the folder rule's allow list names, delete that finding's line in the same change, and refuse
 every link the record forbids.

 The rule the record gives (`AGENTS.md` rules `LYD`, `LYL` and `LYF`, and
 `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`) is that a folder's `uses/` links are written when
 that folder's uses no longer loop, and that the lines recording them are deleted in the same change. Until this tool a
 person held that rule: the linter reported each owed link with the command that makes it, and the person typed the
 command and deleted the line by hand. Nothing checked that the link was one the record allows, and nothing deleted the
 line when the link was written.

 So this reads the list, answers every line that names an owed link, and writes the links the record allows and no
 others. `native-folder-rule-line.ts` answers what a line means, `native-folder-rule-tree.ts` what the tree holds, and
 `native-link-answers.ts` what one line gets; this file is the command that runs them and prints one line per entry.

 A link is made the way the linter's own help prints it (`link_command`,
 `package/linter/monochromatic-lint/src/layout_link_entries.ts:122`): `<folder>/uses/<the target's name>`, pointing at
 the target with a path relative to the `uses` folder, so the link the tool writes is the link the linter reads as the
 one its finding wanted.

 A dry run is the default and `--write` acts, because the allow list is written by rounds running at the same time, and a
 run that wants to see what a write would do must not put its own link in their path.

 Unapproved and non-final: the owner declares completion.
 */
import {
  mkdir,
  rename,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import { parseArgs } from 'node:util';

import {
  type EntryAnswer,
  type TreeReading,
  answerOf,
  decidingUseOf,
} from './native-link-answers.ts';
import {
  type ListReading,
  FolderRuleListError,
  readTheList,
  readTheListFile,
} from './native-folder-rule-line.ts';
import {
  allowListOf,
  groupFoldersOf,
  loopLinesOf,
  loopsOf,
  noGroupFolderNote,
  standingAt,
} from './native-folder-rule-tree.ts';

/**
 The name this tool prints in every refusal it makes from the command line.

 `native-write-uses-links`.
 */
const programName = 'native-write-uses-links';

/**
 The crate's root, which is the folder this command's `bin/` sits in.

 `package/git-policy/cli`.
 */
const defaultCrateRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 The arrow this tool prints between a link and its target, which is the list's own arrow.
 */
const arrow = '->';

/**
 The line break the list is split and written with.
 */
const lineBreak = '\n';

/**
 The word a run prints before a link it would write but has not.

 A dry run's whole point is that nothing changed, so its line says so in the tense of a plan.
 */
const dryRunVerb = 'would write';

/**
 The word a write run prints after a link it wrote, and after the line it deleted.
 */
const writeVerb = 'wrote';

/**
 The word a dry run prints after a link it would write, which names the line it would delete.
 */
const dryRunDeletion = 'delete the line';

/**
 The word a write run prints after a link it wrote, which names the line it deleted.
 */
const writeDeletion = 'deleted the line';

/**
 What one run of the tool answered.

 The answers stand in the order the list holds its lines, so a reader compares the run with the file line by line.
 */
export type WriteUsesLinksReport = {
  /**
   The list the run read, relative to the crate's root.
   */
  readonly allowList: string;
  /**
   Whether the run changed nothing (`true`) or wrote the links and deleted their lines (`false`).
   */
  readonly dryRun: boolean;
  /**
   Every data line of the list, which is every line but the comments and the empty ones.
   */
  readonly entriesRead: number;
  /**
   One answer per line that names an owed link, in the order the list holds them.
   */
  readonly answered: readonly EntryAnswer[];
  /**
   How many summary lines the list holds.
   */
  readonly summaryLinks: number;
  /**
   How many group folders the tree holds, which is `0` when no summary line was read.
   */
  readonly groupFolders: number;
  /**
   The status the command exits with: `0` for a run that answered its list, `1` for a write run that met a fault.
   */
  readonly exitCode: number;
};

/**
 Write the links one reading allows and delete their lines from the list, which is one change.

 A link is made the way the linter's help prints it: its `uses` folder is made if it is absent, and the link's own text
 is the target read from that folder. The list is rewritten once, without the lines of the links written, so a run that
 writes three links deletes three lines and leaves every other byte of the file as it stands.

 @param crateRoot - the crate's own folder, which every link's path is made below

 @param text - the list's own text, which the run rewrites without the lines it wrote

 @param path - the list's path

 @param answers - one answer per entry, of which the links the record allows are written

 @example
 ```ts
 await writeTheLinks({ crateRoot, text, path, answers });
 ```
 */
async function writeTheLinks({
  crateRoot,
  text,
  path,
  answers,
}: {
  readonly crateRoot: string;
  readonly text: string;
  readonly path: string;
  readonly answers: readonly EntryAnswer[];
},): Promise<void> {
  /**
   The answers whose link the record allows, each of which this run writes.
   */
  const written = answers.filter(function writing(answer): boolean {
    return answer.kind === 'write';
  },);
  await Promise.all(written.map(async function makeIt(answer): Promise<void> {
    if (answer.kind !== 'write') return;
    /**
     The absolute path of the link this answer owes.
     */
    const entry = join(
      crateRoot,
      answer.entryPath,
    );
    /**
     What already stands where this link goes, which a run that stopped halfway may have made.
     */
    const standing = await standingAt(entry,);
    if ((standing.kind === 'link') && (standing.text === answer.linkTarget)) return;
    await mkdir(
      dirname(entry,),
      { recursive: true, },
    );
    await symlink(
      answer.linkTarget,
      entry,
    );
  },),);
  /**
   The lines of the list whose link this run wrote, which are the lines that go.
   */
  const gone: ReadonlySet<number> = new Set(written.map(function itsLine(answer): number {
    return answer.line;
  },),);
  /**
   The list's lines without those, which is the whole file as it stands afterwards.
   */
  const kept = text.split(lineBreak,)
    .filter(function stays(
      _line,
      index,
    ): boolean {
      return !gone.has(index + 1);
    },);
  /**
   The file this run writes first, which takes the list's place in one rename only once every byte is there.

   A write that stops halfway leaves this file behind and the list as it stood, which is the whole reason the list is not
   written in place: the allow list is a file rounds write at the same time, and a lossy write would take their lines.
   */
  const temporary = `${path}.writing-${String(process.pid,)}`;
  await writeFile(
    temporary,
    kept.join(lineBreak,),
  );
  await rename(
    temporary,
    path,
  );
}

/**
 Write each link the record allows, delete the lines of the links written, and answer every entry of the list.

 @param crateRoot - the crate's own folder, whose list this run reads

 @param allowListPath - the list a caller names, which the crate's own stands in for when it is absent

 @param dryRun - whether this run answers without writing anything

 @returns one answer per entry, what the run read of the tree, and the status the command exits with

 @throws FolderRuleListError when the list, or a line of a shape this tool acts on, cannot be read

 @example
 ```ts
 const report = await writeUsesLinks({ crateRoot: '/repo/package/git-policy/cli', dryRun: true });
 report.answered.filter(function written(answer) { return answer.kind === 'write'; });
 ```
 */
export async function writeUsesLinks({
  crateRoot,
  allowListPath,
  dryRun,
}: {
  readonly crateRoot: string;
  readonly allowListPath?: string;
  readonly dryRun: boolean;
},): Promise<WriteUsesLinksReport> {
  /**
   The list this run reads, which is the crate's own unless a caller names another.
   */
  const path = allowListPath ?? allowListOf(crateRoot,);
  /**
   The list's path relative to the crate's root, which is how every line of the report names it.
   */
  const allowList = relative(
    crateRoot,
    path,
  );
  /**
   The list's own text.
   */
  const text = await readTheListFile(path,);
  /**
   Every use and owed link the list holds.
   */
  const reading: ListReading = readTheList({
    text,
    path: allowList,
  },);
  /**
   How many of the list's lines name a group's summary link.
   */
  const summaryLinks = reading.owed
    .filter(function isSummary(owed): boolean {
      return owed.summary;
    },)
    .length;
  /**
   The crate's group folders, which no summary line is read against when the tree holds none.
   */
  const groups = summaryLinks === 0 ? new Set<string>() : await groupFoldersOf(crateRoot,);
  /**
   The loop's mark for each folder the list's uses put in one.
   */
  const loopOf = loopsOf(reading.uses,);
  /**
   The trees the answers read: the loops of the list, the lines inside them, and the crate's group folders.
   */
  const tree: TreeReading = {
    loopOf,
    loopLines: loopLinesOf({
      uses: reading.uses,
      loopOf,
    },),
    groups,
  };
  /**
   The entries this run answers, which are all of them while the tree holds a group folder.
   */
  const planned = reading.owed
    .filter(function ours(owed): boolean {
      return (!owed.summary) || (groups.size > 0);
    },);
  /**
   One answer per entry, in the order the list holds them.
   */
  const answered = await Promise.all(planned.map(async function answer(owed): Promise<EntryAnswer> {
    return await answerOf({
      crateRoot,
      owed,
      decidingUse: decidingUseOf({
        uses: reading.uses,
        owed,
      },),
      tree,
    },);
  },),);
  if (!dryRun) {
    await writeTheLinks({
      crateRoot,
      text,
      path,
      answers: answered,
    },);
  }
  /**
   Whether this run met an entry the tree does not explain, which a write run reports as a failure.
   */
  const faulty = answered.some(function metOne(answer): boolean {
    return answer.kind === 'fault';
  },);
  return {
    allowList,
    dryRun,
    entriesRead: reading.entriesRead,
    answered,
    summaryLinks,
    groupFolders: groups.size,
    exitCode: dryRun || (!faulty) ? 0 : 1,
  };
}

/**
 One printed line for one answer of the list.

 @param answer - the entry's answer, which says what the tool did to it

 @param dryRun - whether the run wrote or only reports

 @returns the line this answer prints, without its line break

 @example
 ```ts
 answerLine({ answer, dryRun: true }); // => 'line 327: would write src/native/start_probe/uses/zfs_compatibility_gate -> ../../zfs_compatibility_gate, and delete the line'
 ```
 */
export function answerLine({
  answer,
  dryRun,
}: {
  readonly answer: EntryAnswer;
  readonly dryRun: boolean;
},): string {
  /**
   The head every answer shares, which is the line of the list it stands on.
   */
  const head = `line ${String(answer.line,)}: `;
  if (answer.kind === 'refused') {
    return `${head}REFUSED ${answer.text}, decided by line ${String(answer.decidedBy,)}: ${answer.reason}`;
  }
  if (answer.kind === 'fault') return `${head}FAULT ${answer.text}, ${answer.reason}`;
  /**
   What the run did with the link, in the tense its mode takes.
   */
  const verb = dryRun ? dryRunVerb : writeVerb;
  /**
   What the run did with the line of the link, in the tense its mode takes.
   */
  const deletion = dryRun ? dryRunDeletion : writeDeletion;
  return `${head}${verb} ${answer.entryPath} ${arrow} ${answer.linkTarget}, and ${deletion}`;
}

/**
 Every line one run prints: the list it read, one line per entry in the list's order, and what the run counted.

 @param report - what the run answered

 @returns the lines, in the order they print

 @example
 ```ts
 const lines = reportLines(report);
 ```
 */
export function reportLines(report: WriteUsesLinksReport,): readonly string[] {
  /**
   The lines this run prints, which every answer line is added to.
   */
  const lines: string[] = [
    `${programName}: ${report.dryRun ? 'dry run of' : 'write run of'} ${report.allowList}`,
  ];
  if ((report.summaryLinks > 0) && (report.groupFolders === 0)) lines.push(`note: ${noGroupFolderNote()}`,);
  for (const answer of report.answered) {
    lines.push(answerLine({
      answer,
      dryRun: report.dryRun,
    },),);
  }
  /**
   How many entries this run would write, or wrote.
   */
  const writes = report.answered
    .filter(function writingIt(answer): boolean {
      return answer.kind === 'write';
    },)
    .length;
  /**
   How many entries the record forbids.
   */
  const refusals = report.answered
    .filter(function forbade(answer): boolean {
      return answer.kind === 'refused';
    },)
    .length;
  /**
   How many entries the tree does not explain.
   */
  const faults = report.answered
    .filter(function metOne(answer): boolean {
      return answer.kind === 'fault';
    },)
    .length;
  lines.push(
    `totals: entries read: ${String(report.entriesRead,)}, this tool's: ${String(report.answered
      .length,)}, `
      + `writes: ${String(writes,)}, refusals: ${String(refusals,)}, faults: ${String(faults,)}`,
  );
  return lines;
}

if (import.meta.main) {
  /**
   The words this command reads, each with its own type.
   */
  const options = parseArgs({
    options: {
      'crate-root': {
        type: 'string',
        default: defaultCrateRoot,
      },
      'allow-list': { type: 'string', },
      'write': {
        type: 'boolean',
        default: false,
      },
    },
    allowPositionals: false,
  },);
  /**
   The crate this run reads, which is this package's own unless a caller names another.
   */
  const crateRoot = options.values['crate-root'];
  /**
   The list a caller named, which the crate's own stands in for when none is named.
   */
  const named = options.values['allow-list'];
  /**
   Whether this run changes nothing, which is what it does with no `--write`.
   */
  const dryRun = !options.values
    .write;
  try {
    /**
     What this run answered.
     */
    const report = await writeUsesLinks(named === undefined
      ? {
        crateRoot,
        dryRun,
      }
      : {
        crateRoot,
        allowListPath: named,
        dryRun,
      },);
    for (const line of reportLines(report,)) console.log(line,);
    process.exitCode = report.exitCode;
  }
  catch (error) {
    if (error instanceof FolderRuleListError) {
      console.error(`${programName}: ${error.message}`,);
      process.exitCode = 1;
    }
    else throw error;
  }
}
