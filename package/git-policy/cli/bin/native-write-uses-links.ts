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
 others:

 - a `missing-link <folder> -> <target>` line is written only when no `uses` line names the pair, the two folders do not
   already sit in one loop the `uses` lines tolerate, and the target is neither the folder nor an ancestor of it;
 - a `summary-missing <group> <entry>` line is written only when the group is a group folder of this tree and no `uses`
   line names that group on either side.

 A link is made the way the linter's own help prints it (`link_command`,
 `package/linter/monochromatic-lint/src/layout_link_entries.rs:122`): `<folder>/uses/<the target's name>`, pointing at
 the target with a path relative to the `uses` folder, so the link the tool writes is the link the linter reads as the
 one its finding wanted.

 A dry run is the default and `--write` acts, because the allow list is written by rounds running at the same time and a
 run that wants to see what a write would do must not put its own link in their path.

 Unapproved and non-final: the owner declares completion.
 */
import { relative, resolve } from 'node:path';
import { parseArgs } from 'node:util';

/**
 The name this tool prints in every refusal it makes from the command line.

 `native-write-uses-links`.
 */
const programName = 'native-write-uses-links';

/**
 The crate's root, which is the folder this command's `bin/` sits in.

 `package/git-policy/cli`.
 */
const crateRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 What one line of the list says, in the words this tool acts on.

 A `write` is a link the record allows, a `refused` is a link the record forbids, and a `fault` is an entry the tool will
 not act on because the tree already stands in a way the line does not explain.
 */
export type EntryAnswer =
  | {
    /** The link this entry owes, which the record allows. */
    readonly kind: 'write';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** The entry's path, relative to the crate's root. */
    readonly entryPath: string;
    /** What the link's own text holds, relative to the `uses` folder. */
    readonly linkTarget: string;
  }
  | {
    /** The entry the record forbids, which the tool leaves as it stands. */
    readonly kind: 'refused';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** The line of the list that decides the refusal, which is the entry's own when nothing else does. */
    readonly decidedBy: number;
    /** One sentence saying why the record forbids the link. */
    readonly reason: string;
  }
  | {
    /** The entry the tool will not act on, because the tree stands in a way its line does not explain. */
    readonly kind: 'fault';
    /** The line of the list this entry stands on. */
    readonly line: number;
    /** The entry's own line, trimmed as the list holds it. */
    readonly text: string;
    /** One sentence saying what the tree holds where the entry must go. */
    readonly reason: string;
  };

/**
 What one run of the tool answered.

 The answers stand in the order the list holds its lines, so a reader compares the run with the file line by line.
 */
export type WriteUsesLinksReport = {
  /** The list the run read, relative to the crate's root. */
  readonly allowList: string;
  /** Whether the run changed nothing (`true`) or wrote the links and deleted their lines (`false`). */
  readonly dryRun: boolean;
  /** Every data line of the list, which is every line but the comments and the empty ones. */
  readonly entriesRead: number;
  /** One answer per line that names an owed link, in the order the list holds them. */
  readonly answered: readonly EntryAnswer[];
  /** The sentence a reader needs when the tree holds no group folder, and nothing otherwise. */
  readonly summaryNote: string | undefined;
  /** The status the command exits with: `0` for a run that answered its list, and `1` for a write run that met a fault. */
  readonly exitCode: number;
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
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'FolderRuleListError';
  }
}

/**
 Write each link the record allows, delete the lines of the links written, and answer every entry of the list.

 @param options - the crate, the list, and whether the run writes or only reports

 @returns one answer per entry, and the status the command exits with

 @throws FolderRuleListError when the list, or a line of a shape this tool acts on, cannot be read

 @example
 ```ts
 const report = await writeUsesLinks({ crateRoot: '/repo/package/git-policy/cli', dryRun: true });
 report.answered.filter(function written(answer) { return answer.kind === 'write'; });
 ```
 */
export async function writeUsesLinks({ crateRoot: root }: {
  readonly crateRoot: string;
  readonly allowListPath?: string | undefined;
  readonly dryRun: boolean;
},): Promise<WriteUsesLinksReport> {
  throw new FolderRuleListError(`${programName}: the tool is not written yet: nothing was read of ${root}`,);
}

/**
 One printed line for one answer of the list.

 @param options - the answer and whether the run wrote or only reported

 @returns the line this answer prints, without its line break

 @example
 ```ts
 answerLine({ answer, dryRun: true }); // => 'line 327: would write src/native/start_probe/uses/zfs_compatibility_gate -> ../../zfs_compatibility_gate, and delete the line'
 ```
 */
export function answerLine({ answer }: {
  readonly answer: EntryAnswer;
  readonly dryRun: boolean;
},): string {
  throw new Error(`${programName}: the tool is not written yet: no line for ${answer.text}`,);
}

/**
 Every line one run prints: the list it read, one line per entry in the list's order, and what the run counted.

 @param options - what the run answered

 @returns the lines, in the order they print

 @example
 ```ts
 const lines = reportLines({ report });
 ```
 */
export function reportLines({ report }: {
  readonly report: WriteUsesLinksReport;
},): readonly string[] {
  throw new Error(`${programName}: the tool is not written yet: no line for ${report.allowList}`,);
}

if (import.meta.main) {
  const options = parseArgs({
    options: {
      'crate-root': { type: 'string', default: crateRoot, },
      'allow-list': { type: 'string', },
      'write': { type: 'boolean', default: false, },
    },
    allowPositionals: false,
  },);
  try {
    const report: WriteUsesLinksReport = await writeUsesLinks({
      crateRoot: options.values['crate-root'],
      allowListPath: options.values['allow-list'],
      dryRun: !options.values.write,
    },);
    for (const line of reportLines({ report, },)) console.log(line,);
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
