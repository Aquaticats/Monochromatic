/**
 The tool that writes the `uses/` links the folder rule's allow list names, run against a crate of the test's own.

 The fixture is a crate under a folder the test makes (`mkdtempDisposable`): its own `src/`, its own
 `layout-allow-list/folder-rule.txt`, and, where a control needs one, a link that already stands. No test touches
 `package/git-policy/cli/src/`, and every test makes its own fixture, which goes with it, so two tests never share one
 folder (`AGENTS.md`, rule `THR`).

 Every control pins the line the tool prints, word for word, because the line is what a person reads beside the list:
 it names the entry, what the tool did to it, and the line of the list that decided it.
 */
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FolderRuleListError,
} from './native-folder-rule-line.ts';
import type { EntryAnswer, } from './native-link-answers.ts';
import {
  type WriteUsesLinksReport,
  answerLine,
  reportLines,
  writeUsesLinks,
} from './native-write-uses-links.ts';

/**
 The text every source file of a fixture crate holds.

 Nothing reads it: it is there so a folder is a source folder, which is what the group reading asks of one.
 */
const sourceFileText = '// A source file of the fixture crate.\n';

/**
 The line break one fixture's list is written with, which is the one the tool reads back.
 */
const lineBreak = '\n';

/**
 A link a fixture writes before its run, which stands where the tool would write one.
 */
type FixtureLink = {
  /**
   The link's path, relative to the crate's root.
   */
  readonly at: string;
  /**
   The text the link holds, relative to the folder the link sits in.
   */
  readonly to: string;
};

/**
 One fixture crate: its root, and the list it was made with.
 */
type Fixture = {
  /**
   The crate's root, which every call names.
   */
  readonly root: string;
  /**
   The list the fixture wrote.
   */
  readonly allowListPath: string;
};

/**
 The files, links and list one fixture crate is made of.
 */
type FixtureShape = {
  /**
   The source files the crate holds, each relative to its root.
   */
  readonly files: readonly string[];
  /**
   The list's data lines, in the order the file holds them.
   */
  readonly entries: readonly string[];
  /**
   The links that stand before the run, if any.
   */
  readonly links?: readonly FixtureLink[];
};

/**
 A crate the test makes, holding one file per source file the control names and the list's own lines.

 A control ends with its fixture: the folder is made under the run's own `~/temp/agent`, and `mkdtempDisposable`'s own
 disposal removes it however the control ends.

 @param shape - the source files, the list's lines, and the links that already stand

 @returns the fixture's root and the path of its list

 @example
 ```ts
 const fixture = await makeCrate({ files: ['src/alpha/alpha.rs'], entries: ['missing-link src/alpha -> src/beta'] });
 ```
 */
async function makeCrate(shape: FixtureShape,): Promise<Fixture> {
  /**
   The folder this fixture lives in, which goes with the control that made it.
   */
  const folder = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-write-uses-links-',
  ),);
  /**
   The crate's root, which every path of this control is read against.
   */
  const root = folder.path;
  await Promise.all([
    ...shape.files.map(async function writeSource(file): Promise<void> {
      /**
       The absolute path of one source file of the fixture.
       */
      const path = join(
        root,
        file,
      );
      await mkdir(dirname(path,), { recursive: true, },);
      await writeFile(path, sourceFileText,);
    },),
    ...(shape.links ?? []).map(async function writeLink(link): Promise<void> {
      /**
       The absolute path of one link of the fixture.
       */
      const path = join(
        root,
        link.at,
      );
      await mkdir(dirname(path,), { recursive: true, },);
      await symlink(link.to, path,);
    },),
  ],);
  /**
   The list the crate's folder rule reads, which is the path this tool reads by default.
   */
  const allowListPath = join(
    root,
    'layout-allow-list',
    'folder-rule.txt',
  );
  await mkdir(dirname(allowListPath,), { recursive: true, },);
  await writeFile(
    allowListPath,
    [...shape.entries, '',].join(lineBreak,),
  );
  return {
    root,
    allowListPath,
  };
}

/**
 One control's answer for one line of its list.

 @param options - what the run answered and the line the answer stands on

 @returns the answer, which no two lines of one list share

 @throws Error when the run answered no line of that number

 @example
 ```ts
 const answer = answerAt({ report, line: 4 });
 ```
 */
function answerAt({ report, line }: {
  readonly report: WriteUsesLinksReport;
  readonly line: number;
},): EntryAnswer {
  for (const answer of report.answered) {
    if (answer.line === line) return answer;
  }
  throw new Error(`no answer for line ${String(line,)}`,);
}

/**
 The list's data lines, which are its lines without the comments and the empty ones.

 @param options - the list's text

 @returns the data lines, in the order the file holds them

 @example
 ```ts
 dataLines({ text: '# why\nuses a -> b\n' }); // => ['uses a -> b']
 ```
 */
function dataLines({ text }: { readonly text: string; }): readonly string[] {
  return text.split(lineBreak,).filter(function isData(line): boolean {
    return (line !== '') && (!line.startsWith('#',));
  },);
}

/**
 The text one fixture's list holds now.

 @param options - the fixture whose list is read

 @returns the file's whole text

 @example
 ```ts
 const text = await listTextOf({ fixture });
 ```
 */
async function listTextOf({ fixture }: { readonly fixture: Fixture; }): Promise<string> {
  return await readFile(fixture.allowListPath, 'utf8',);
}

/**
 The text one entry of a fixture's `uses` folder holds.

 @param options - the crate's root and the entry's path relative to it

 @returns the text the link holds

 @example
 ```ts
 const text = await linkTextAt({ root, entryPath: 'src/a/uses/b' });
 ```
 */
async function linkTextAt({ root, entryPath }: {
  readonly root: string;
  readonly entryPath: string;
},): Promise<string> {
  return await readlink(join(
    root,
    entryPath,
  ),);
}

/**
 Whether a path of one fixture stands at all.

 @param options - the crate's root and a path relative to it

 @returns whether anything stands there

 @example
 ```ts
 standsAt({ root, path: 'src/a/uses' }); // => false
 ```
 */
function standsAt({ root, path }: {
  readonly root: string;
  readonly path: string;
},): boolean {
  return existsSync(join(
    root,
    path,
  ),);
}

await describe({
  name: writeUsesLinks.name,
  children: [
    //region A link the record forbids

    it({
      name: 'a mutually using pair is refused, and its line and its tree are left as they stand',
      fn: async () => {
        /**
         The crate this control runs over, which holds a pair of folders that use each other.
         */
        const fixture = await makeCrate({
          files: ['src/alpha/alpha.rs', 'src/beta/beta.rs',],
          entries: [
            '# a fixture list',
            'uses src/alpha -> src/beta',
            'uses src/beta -> src/alpha',
            'missing-link src/alpha -> src/beta',
          ],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's fourth line got.
         */
        const answer = answerAt({
          report,
          line: 4,
        },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 4: REFUSED missing-link src/alpha -> src/beta, '
            + 'decided by line 2: the list holds uses src/alpha -> src/beta, '
            + 'a use inside a loop it tolerates',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/alpha/uses',
        },),).toBe(false,);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([
          'uses src/alpha -> src/beta',
          'uses src/beta -> src/alpha',
          'missing-link src/alpha -> src/beta',
        ],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a target that is an ancestor of its folder is refused',
      fn: async () => {
        /**
         The crate this control runs over, whose one entry points at a folder above its own.
         */
        const fixture = await makeCrate({
          files: ['src/team/one/one.rs',],
          entries: ['missing-link src/team/one -> src/team',],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's first line got.
         */
        const answer = answerAt({
          report,
          line: 1,
        },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 1: REFUSED missing-link src/team/one -> src/team, '
            + 'decided by line 1: src/team is an ancestor of src/team/one, '
            + 'so the link would point up its own tree',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/team/one/uses',
        },),).toBe(false,);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a pair whose folders sit in one loop is refused even when no line names the pair',
      fn: async () => {
        /**
         The crate this control runs over, whose three folders use each other in a ring.
         */
        const fixture = await makeCrate({
          files: [
            'src/chain_one/chain_one.rs',
            'src/chain_two/chain_two.rs',
            'src/chain_three/chain_three.rs',
          ],
          entries: [
            'uses src/chain_one -> src/chain_two',
            'uses src/chain_two -> src/chain_three',
            'uses src/chain_three -> src/chain_one',
            'missing-link src/chain_one -> src/chain_three',
          ],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's fourth line got.
         */
        const answer = answerAt({
          report,
          line: 4,
        },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 4: REFUSED missing-link src/chain_one -> src/chain_three, '
            + 'decided by line 1: src/chain_one and src/chain_three sit in one loop, '
            + 'and none of the uses lines 1, 2, 3 names the pair',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/chain_one/uses',
        },),).toBe(false,);
      },
    },),

    it({
      name: 'a summary line whose group sits on one side of a uses line is refused',
      fn: async () => {
        /**
         The crate this control runs over, whose one group is named by a use.
         */
        const fixture = await makeCrate({
          files: [
            'src/household/mod.rs',
            'src/household/one/mod.rs',
            'src/neighbour/mod.rs',
          ],
          entries: [
            'uses src/neighbour -> src/household',
            'summary-missing src/household src/neighbour',
          ],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's second line got.
         */
        const answer = answerAt({
          report,
          line: 2,
        },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 2: REFUSED summary-missing src/household src/neighbour, '
            + 'decided by line 1: the list holds uses src/neighbour -> src/household, '
            + 'so the group src/household sits on one side of a loop it tolerates',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/household/uses',
        },),).toBe(false,);
      },
    },),

    //endregion A link the record forbids

    //region A link the record allows

    it({
      name: 'a use inside no loop has its link written and its line deleted',
      fn: async () => {
        /**
         The crate this control runs over, whose one entry joins two folders no use names.
         */
        const fixture = await makeCrate({
          files: ['src/gamma/gamma.rs', 'src/delta/delta.rs',],
          entries: [
            '# a fixture list',
            'missing-link src/gamma -> src/delta',
          ],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's second line got.
         */
        const answer = answerAt({
          report,
          line: 2,
        },);
        expect(answer.kind,).toBe('write',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 2: wrote src/gamma/uses/delta -> ../../delta, and deleted the line',
        );
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/gamma/uses/delta',
        },),).toBe('../../delta',);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a group folder has its summary link written',
      fn: async () => {
        /**
         The crate this control runs over, whose group owes one summary link.
         */
        const fixture = await makeCrate({
          files: [
            'src/household/mod.rs',
            'src/household/one/mod.rs',
            'src/neighbour/mod.rs',
          ],
          entries: ['summary-missing src/household src/neighbour',],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's first line got.
         */
        const answer = answerAt({
          report,
          line: 1,
        },);
        expect(answer.kind,).toBe('write',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 1: wrote src/household/uses/neighbour -> ../../neighbour, and deleted the line',
        );
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/household/uses/neighbour',
        },),).toBe('../../neighbour',);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([],);
      },
    },),

    //endregion A link the record allows

    //region A tree the list does not explain

    it({
      name: 'an entry that already stands as a link elsewhere is a fault, and the old link is untouched',
      fn: async () => {
        /**
         The crate this control runs over, which already links the entry to a third folder.
         */
        const fixture = await makeCrate({
          files: [
            'src/iota/iota.rs',
            'src/kappa/kappa.rs',
            'src/lambda/lambda.rs',
          ],
          entries: ['missing-link src/iota -> src/kappa',],
          links: [{ at: 'src/iota/uses/kappa', to: '../../lambda', },],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's first line got.
         */
        const answer = answerAt({
          report,
          line: 1,
        },);
        expect(answer.kind,).toBe('fault',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 1: FAULT missing-link src/iota -> src/kappa, '
            + 'src/iota/uses/kappa already stands as a link to ../../lambda',
        );
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/iota/uses/kappa',
        },),).toBe('../../lambda',);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([
          'missing-link src/iota -> src/kappa',
        ],);
        expect(report.exitCode,).toBe(1,);
      },
    },),

    it({
      name: 'a tree with no group folder reads no summary line and says so',
      fn: async () => {
        /**
         The crate this control runs over, which holds no folder whose index is a `mod.rs`.
         */
        const fixture = await makeCrate({
          files: ['src/flat/flat.rs', 'src/other/other.rs',],
          entries: ['summary-missing src/flat src/other',],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        expect(report.answered,).toEqual([],);
        expect(reportLines(report,),).toEqual([
          'native-write-uses-links: write run of layout-allow-list/folder-rule.txt',
          'note: no group folder in this tree, so no summary-missing line was read '
            + '(a group is a folder holding a mod.rs and a source folder directly inside it)',
          'totals: entries read: 1, this tool\'s: 0, writes: 0, refusals: 0, faults: 0',
        ],);
        expect(standsAt({
          root: fixture.root,
          path: 'src/flat/uses',
        },),).toBe(false,);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([
          'summary-missing src/flat src/other',
        ],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a line the tool cannot read refuses the whole list',
      fn: async () => {
        /**
         The crate this control runs over, whose one entry holds no target.
         */
        const fixture = await makeCrate({
          files: ['src/alpha/alpha.rs', 'src/beta/beta.rs',],
          entries: ['missing-link src/alpha',],
        },);
        /**
         The failure the run raised, which is the list it could not read.
         */
        let caught: unknown;
        try {
          await writeUsesLinks({
            crateRoot: fixture.root,
            dryRun: false,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(FolderRuleListError,);
        expect((caught as Error).message,).toContain(
          'line 1 holds `missing-link src/alpha`, which is not the shape a line of this list takes',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/alpha/uses',
        },),).toBe(false,);
      },
    },),

    it({
      name: 'an entry whose link already stands as this entry wants it has its line closed, and no second link is made',
      fn: async () => {
        /**
         The crate this control runs over, which holds the very link one line records as owed.
         */
        const fixture = await makeCrate({
          files: ['src/mu/mu.rs', 'src/nu/nu.rs',],
          entries: [
            '# a list whose one line a link already closes',
            'missing-link src/mu -> src/nu',
            'group-file src/mu mu.rs',
          ],
          links: [{ at: 'src/mu/uses/nu', to: '../../nu', },],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's second line got.
         */
        const answer = answerAt({
          report,
          line: 2,
        },);
        expect(answer.kind,).toBe('write',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 2: wrote src/mu/uses/nu -> ../../nu, and deleted the line',
        );
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/mu/uses/nu',
        },),).toBe('../../nu',);
        expect(await listTextOf({ fixture, }),).toBe(
          `# a list whose one line a link already closes${lineBreak}`
            + `group-file src/mu mu.rs${lineBreak}`,
        );
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a summary line naming a folder that is no group is refused, while the tree holds a group',
      fn: async () => {
        /**
         The crate this control runs over, whose one group is a different folder from the line's subject.
         */
        const fixture = await makeCrate({
          files: [
            'src/household/mod.rs',
            'src/household/one/mod.rs',
            'src/neighbour/mod.rs',
            'src/plain/plain.rs',
          ],
          entries: ['summary-missing src/plain src/neighbour',],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's first line got.
         */
        const answer = answerAt({
          report,
          line: 1,
        },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 1: REFUSED summary-missing src/plain src/neighbour, '
            + 'decided by line 1: src/plain is not a group folder of this tree, '
            + 'so its summary link is not this tool\'s to write',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/plain/uses',
        },),).toBe(false,);
        expect(report.groupFolders,).toBe(1,);
      },
    },),

    it({
      name: 'a folder standing where a link must go is a fault, and the folder is untouched',
      fn: async () => {
        /**
         The crate this control runs over, which holds a folder where the entry's link must go.
         */
        const fixture = await makeCrate({
          files: [
            'src/xi/xi.rs',
            'src/omicron/omicron.rs',
            'src/xi/uses/omicron/held.rs',
          ],
          entries: ['missing-link src/xi -> src/omicron',],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's first line got.
         */
        const answer = answerAt({
          report,
          line: 1,
        },);
        expect(answer.kind,).toBe('fault',);
        expect(answerLine({
          answer,
          dryRun: false,
        },),).toBe(
          'line 1: FAULT missing-link src/xi -> src/omicron, '
            + 'src/xi/uses/omicron already stands, and it is not a link',
        );
        expect(standsAt({
          root: fixture.root,
          path: 'src/xi/uses/omicron/held.rs',
        },),).toBe(true,);
        expect(dataLines({ text: await listTextOf({ fixture, },), },),).toEqual([
          'missing-link src/xi -> src/omicron',
        ],);
        expect(report.exitCode,).toBe(1,);
      },
    },),

    it({
      name: 'a target inside a group is written as the path from its own uses folder, and the whole list but that line is kept',
      fn: async () => {
        /**
         The crate this control runs over, whose one link points at a folder one level below its own.
         */
        const fixture = await makeCrate({
          files: [
            'src/household/mod.rs',
            'src/household/one/mod.rs',
            'src/visitor/visitor.rs',
          ],
          entries: [
            '# a fixture list, whose header stays',
            'names-group src/household',
            'group-file src/household mod.rs',
            'missing-link src/visitor -> src/household/one',
            'unused-link src/visitor/uses/household',
          ],
        },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        /**
         The answer the list's fourth line got.
         */
        const answer = answerAt({
          report,
          line: 4,
        },);
        expect(answer.kind,).toBe('write',);
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/visitor/uses/one',
        },),).toBe('../../household/one',);
        expect(
          existsSync(join(
            fixture.root,
            'src/visitor/uses/one',
          ),),
        ).toBe(true,);
        expect(await listTextOf({ fixture, }),).toBe(
          `# a fixture list, whose header stays${lineBreak}`
            + `names-group src/household${lineBreak}`
            + `group-file src/household mod.rs${lineBreak}`
            + `unused-link src/visitor/uses/household${lineBreak}`,
        );
      },
    },),

    //endregion A tree the list does not explain

    //region A dry run

    it({
      name: 'a dry run writes nothing, deletes nothing and exits 0',
      fn: async () => {
        /**
         The crate this control runs over, which holds one entry of every shape this tool answers.
         */
        const fixture = await makeCrate({
          files: [
            'src/alpha/alpha.rs',
            'src/beta/beta.rs',
            'src/gamma/gamma.rs',
            'src/delta/delta.rs',
            'src/team/one/one.rs',
            'src/iota/iota.rs',
            'src/kappa/kappa.rs',
            'src/lambda/lambda.rs',
            'src/household/mod.rs',
            'src/household/one/mod.rs',
            'src/neighbour/mod.rs',
          ],
          entries: [
            '# a fixture list for a dry run',
            'uses src/alpha -> src/beta',
            'uses src/beta -> src/alpha',
            'missing-link src/alpha -> src/beta',
            'missing-link src/gamma -> src/delta',
            'missing-link src/team/one -> src/team',
            'missing-link src/iota -> src/kappa',
            'missing-link src/lambda -> src/lambda',
            'summary-missing src/household src/neighbour',
          ],
          links: [{ at: 'src/iota/uses/kappa', to: '../../lambda', },],
        },);
        /**
         The list's text before the run, which the run must leave as it stands.
         */
        const before = await listTextOf({ fixture, },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: true,
        },);
        expect(report.answered.map(function kindOf(answer): string {
          return answer.kind;
        },),).toEqual(['refused', 'write', 'refused', 'fault', 'refused', 'write',],);
        expect(reportLines(report,),).toEqual([
          'native-write-uses-links: dry run of layout-allow-list/folder-rule.txt',
          'line 4: REFUSED missing-link src/alpha -> src/beta, '
            + 'decided by line 2: the list holds uses src/alpha -> src/beta, '
            + 'a use inside a loop it tolerates',
          'line 5: would write src/gamma/uses/delta -> ../../delta, and delete the line',
          'line 6: REFUSED missing-link src/team/one -> src/team, '
            + 'decided by line 6: src/team is an ancestor of src/team/one, '
            + 'so the link would point up its own tree',
          'line 7: FAULT missing-link src/iota -> src/kappa, '
            + 'src/iota/uses/kappa already stands as a link to ../../lambda',
          'line 8: REFUSED missing-link src/lambda -> src/lambda, '
            + 'decided by line 8: src/lambda is the folder itself, '
            + 'so a link would point at the folder it sits in',
          'line 9: would write src/household/uses/neighbour -> ../../neighbour, and delete the line',
          'totals: entries read: 8, this tool\'s: 6, writes: 2, refusals: 3, faults: 1',
        ],);
        expect(await listTextOf({ fixture, },),).toBe(before,);
        expect(standsAt({
          root: fixture.root,
          path: 'src/gamma/uses',
        },),).toBe(false,);
        expect(standsAt({
          root: fixture.root,
          path: 'src/household/uses',
        },),).toBe(false,);
        expect(await linkTextAt({
          root: fixture.root,
          entryPath: 'src/iota/uses/kappa',
        },),).toBe('../../lambda',);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a dry run over a tree with no group folder writes nothing and exits 0',
      fn: async () => {
        /**
         The crate this control runs over, which holds a summary line and no group folder.
         */
        const fixture = await makeCrate({
          files: ['src/flat/flat.rs', 'src/other/other.rs',],
          entries: [
            '# a fixture list for a dry run',
            'summary-missing src/flat src/other',
          ],
        },);
        /**
         The list's text before the run, which the run must leave as it stands.
         */
        const before = await listTextOf({ fixture, },);
        /**
         What the run answered.
         */
        const report = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: true,
        },);
        expect(reportLines(report,),).toEqual([
          'native-write-uses-links: dry run of layout-allow-list/folder-rule.txt',
          'note: no group folder in this tree, so no summary-missing line was read '
            + '(a group is a folder holding a mod.rs and a source folder directly inside it)',
          'totals: entries read: 1, this tool\'s: 0, writes: 0, refusals: 0, faults: 0',
        ],);
        expect(await listTextOf({ fixture, },),).toBe(before,);
        expect(standsAt({
          root: fixture.root,
          path: 'src/flat/uses',
        },),).toBe(false,);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    //endregion A dry run
  ],
},);
