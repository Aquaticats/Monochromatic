/**
 The tool that writes the `uses/` links the folder rule's allow list names, run against a crate of the test's own.

 The fixture is a crate under a folder the test makes (`mkdtempDisposable`): its own `src/`, its own
 `layout-allow-list/folder-rule.txt`, and, where a control needs one, a link that already stands. No test touches
 `package/git-policy/cli/src/`, and every test makes its own fixture, which goes with it, so two tests never share one
 folder (`AGENTS.md`, rule `THR`).

 Every control pins the line the tool prints, word for word, because the line is what a person reads beside the list:
 it names the entry, what the tool did to it, and the line of the list that decided it.
 */
import {
  existsSync,
} from 'node:fs';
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
  type EntryAnswer,
  FolderRuleListError,
  type WriteUsesLinksReport,
  answerLine,
  reportLines,
  writeUsesLinks,
} from './native-write-uses-links.ts';

/**
 One fixture crate: its root, and the list it was made with.

 `src/native` is the folder the list's paths name, and `layout-allow-list` is where the list sits, which is where the
 crate holds both.
 */
type Fixture = {
  /** The crate's root, which every call names. */
  readonly root: string;
  /** The list the fixture wrote. */
  readonly allowListPath: string;
};

/**
 A crate the test makes, holding one file per source file the control names and the list's own lines.

 @param options - the source files, the list's lines, and the links that already stand

 @returns the fixture's root and the path of its list

 @example
 ```ts
 const fixture = await makeCrate({ files: ['src/native/alpha/alpha.rs'], entries: ['missing-link src/native/alpha -> src/native/beta'] });
 ```
 */
async function makeCrate({ files, entries, links, }: {
  readonly files: readonly string[];
  readonly entries: readonly string[];
  readonly links?: readonly { readonly at: string; readonly to: string; }[] | undefined;
},): Promise<Fixture> {
  const folder = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-write-uses-links-',
  ),);
  const root: string = folder.path;
  for (const file of files) {
    const path: string = join(
      root,
      file,
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      '// A source file of the fixture crate.\n',
    );
  }
  for (const link of links ?? []) {
    const path: string = join(
      root,
      link.at,
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await symlink(
      link.to,
      path,
    );
  }
  const allowListPath: string = join(
    root,
    'layout-allow-list',
    'folder-rule.txt',
  );
  await mkdir(
    dirname(allowListPath,),
    { recursive: true, },
  );
  await writeFile(
    allowListPath,
    `${[...entries, '',].join('\n',)}`,
  );
  return {
    root,
    allowListPath,
  };
}

/**
 One control's answer for one line of its list.

 @param report - what the run answered

 @param line - the line of the list the answer stands on

 @returns the answer, which no two lines of one list share

 @example
 ```ts
 const answer = answerAt({ report, line: 4 });
 ```
 */
function answerAt({ report, line, }: {
  readonly report: WriteUsesLinksReport;
  readonly line: number;
},): EntryAnswer {
  const answer: EntryAnswer | undefined = report.answered.find(function onLine(found): boolean {
    return found.line === line;
  },);
  if (answer === undefined) throw new Error(`no answer for line ${String(line,)}`,);
  return answer;
}

/**
 The list's data lines, which are its lines without the comments and the empty ones.

 @param text - the list's text

 @returns the data lines, in the order the file holds them

 @example
 ```ts
 dataLines({ text: '# why\nuses a -> b\n' }); // => ['uses a -> b']
 ```
 */
function dataLines({ text, }: {
  readonly text: string;
},): readonly string[] {
  return text.split('\n',).filter(function isData(line): boolean {
    return line !== '' && !line.startsWith('#',);
  },);
}

await describe({
  name: '',
  children: [
    //region A link the record forbids

    it({
      name: 'a mutually using pair is refused, and its line and its tree are left as they stand',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/alpha/alpha.rs', 'src/native/beta/beta.rs',],
          entries: [
            '# a fixture list',
            'uses src/native/alpha -> src/native/beta',
            'uses src/native/beta -> src/native/alpha',
            'missing-link src/native/alpha -> src/native/beta',
          ],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 4, },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 4: REFUSED missing-link src/native/alpha -> src/native/beta, '
          + 'decided by line 2: the list holds uses src/native/alpha -> src/native/beta, '
          + 'a use inside a loop it tolerates',
        );
        expect(existsSync(join(fixture.root, 'src/native/alpha/uses',)),).toBe(false,);
        expect(dataLines({ text: await readFile(fixture.allowListPath, 'utf8',), },),).toEqual([
          'uses src/native/alpha -> src/native/beta',
          'uses src/native/beta -> src/native/alpha',
          'missing-link src/native/alpha -> src/native/beta',
        ],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a target that is an ancestor of its folder is refused',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/team/one/one.rs',],
          entries: ['missing-link src/native/team/one -> src/native/team',],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 1, },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 1: REFUSED missing-link src/native/team/one -> src/native/team, '
          + 'decided by line 1: src/native/team is an ancestor of src/native/team/one, '
          + 'so the link would point up its own tree',
        );
        expect(existsSync(join(fixture.root, 'src/native/team/one/uses',)),).toBe(false,);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a pair whose folders sit in one loop is refused even when no line names the pair',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: [
            'src/native/chain_one/chain_one.rs',
            'src/native/chain_two/chain_two.rs',
            'src/native/chain_three/chain_three.rs',
          ],
          entries: [
            'uses src/native/chain_one -> src/native/chain_two',
            'uses src/native/chain_two -> src/native/chain_three',
            'uses src/native/chain_three -> src/native/chain_one',
            'missing-link src/native/chain_one -> src/native/chain_three',
          ],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 4, },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 4: REFUSED missing-link src/native/chain_one -> src/native/chain_three, '
          + 'decided by line 4: src/native/chain_one and src/native/chain_three sit in one loop '
          + 'of the uses lines this list tolerates, and no line names the pair',
        );
        expect(existsSync(join(fixture.root, 'src/native/chain_one/uses',)),).toBe(false,);
      },
    },),

    it({
      name: 'a summary line whose group sits on one side of a uses line is refused',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: [
            'src/native/household/mod.rs',
            'src/native/household/one/mod.rs',
            'src/native/neighbour/mod.rs',
          ],
          entries: [
            'uses src/native/neighbour -> src/native/household',
            'summary-missing src/native/household src/native/neighbour',
          ],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 2, },);
        expect(answer.kind,).toBe('refused',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 2: REFUSED summary-missing src/native/household src/native/neighbour, '
          + 'decided by line 1: the list holds uses src/native/neighbour -> src/native/household, '
          + 'so the group src/native/household sits on one side of a loop it tolerates',
        );
        expect(existsSync(join(fixture.root, 'src/native/household/uses',)),).toBe(false,);
      },
    },),

    //endregion A link the record forbids

    //region A link the record allows

    it({
      name: 'a use inside no loop has its link written and its line deleted',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/gamma/gamma.rs', 'src/native/delta/delta.rs',],
          entries: [
            '# a fixture list',
            'missing-link src/native/gamma -> src/native/delta',
          ],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 2, },);
        expect(answer.kind,).toBe('write',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 2: wrote src/native/gamma/uses/delta -> ../../delta, and deleted the line',
        );
        expect(await readlink(join(fixture.root, 'src/native/gamma/uses/delta',),),).toBe('../../delta',);
        expect(dataLines({ text: await readFile(fixture.allowListPath, 'utf8',), },),).toEqual([],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a group folder has its summary link written',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: [
            'src/native/household/mod.rs',
            'src/native/household/one/mod.rs',
            'src/native/neighbour/mod.rs',
          ],
          entries: ['summary-missing src/native/household src/native/neighbour',],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 1, },);
        expect(answer.kind,).toBe('write',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 1: wrote src/native/household/uses/neighbour -> ../../neighbour, and deleted the line',
        );
        expect(await readlink(join(fixture.root, 'src/native/household/uses/neighbour',),),).toBe(
          '../../neighbour',
        );
        expect(dataLines({ text: await readFile(fixture.allowListPath, 'utf8',), },),).toEqual([],);
      },
    },),

    //endregion A link the record allows

    //region A tree the list does not explain

    it({
      name: 'an entry that already stands as a link elsewhere is a fault, and the old link is untouched',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: [
            'src/native/iota/iota.rs',
            'src/native/kappa/kappa.rs',
            'src/native/lambda/lambda.rs',
          ],
          entries: ['missing-link src/native/iota -> src/native/kappa',],
          links: [{ at: 'src/native/iota/uses/kappa', to: '../../lambda', },],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        const answer: EntryAnswer = answerAt({ report, line: 1, },);
        expect(answer.kind,).toBe('fault',);
        expect(answerLine({ answer, dryRun: false, },),).toBe(
          'line 1: FAULT missing-link src/native/iota -> src/native/kappa, '
          + 'src/native/iota/uses/kappa already stands as a link to ../../lambda',
        );
        expect(await readlink(join(fixture.root, 'src/native/iota/uses/kappa',),),).toBe('../../lambda',);
        expect(dataLines({ text: await readFile(fixture.allowListPath, 'utf8',), },),).toEqual([
          'missing-link src/native/iota -> src/native/kappa',
        ],);
        expect(report.exitCode,).toBe(1,);
      },
    },),

    it({
      name: 'a tree with no group folder reads no summary line and says so',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/flat/flat.rs', 'src/native/other/other.rs',],
          entries: ['summary-missing src/native/flat src/native/other',],
        },);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: false,
        },);
        expect(report.answered,).toEqual([],);
        expect(report.summaryNote,).toBe(
          'no group folder in this tree, so no summary-missing line was read '
          + '(a group is a folder holding a mod.rs and a source folder directly inside it)',
        );
        expect(existsSync(join(fixture.root, 'src/native/flat/uses',)),).toBe(false,);
        expect(dataLines({ text: await readFile(fixture.allowListPath, 'utf8',), },),).toEqual([
          'summary-missing src/native/flat src/native/other',
        ],);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a line the tool cannot read refuses the whole list',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/alpha/alpha.rs', 'src/native/beta/beta.rs',],
          entries: ['missing-link src/native/alpha',],
        },);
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
        expect((caught as Error).message,).toContain('line 1 holds `missing-link src/native/alpha`',);
        expect(existsSync(join(fixture.root, 'src/native/alpha/uses',)),).toBe(false,);
      },
    },),

    //endregion A tree the list does not explain

    //region A dry run

    it({
      name: 'a dry run writes nothing, deletes nothing and exits 0',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: [
            'src/native/alpha/alpha.rs',
            'src/native/beta/beta.rs',
            'src/native/gamma/gamma.rs',
            'src/native/delta/delta.rs',
            'src/native/team/one/one.rs',
            'src/native/iota/iota.rs',
            'src/native/kappa/kappa.rs',
            'src/native/lambda/lambda.rs',
            'src/native/household/mod.rs',
            'src/native/household/one/mod.rs',
            'src/native/neighbour/mod.rs',
          ],
          entries: [
            '# a fixture list for a dry run',
            'uses src/native/alpha -> src/native/beta',
            'uses src/native/beta -> src/native/alpha',
            'missing-link src/native/alpha -> src/native/beta',
            'missing-link src/native/gamma -> src/native/delta',
            'missing-link src/native/team/one -> src/native/team',
            'missing-link src/native/iota -> src/native/kappa',
            'summary-missing src/native/household src/native/neighbour',
          ],
          links: [{ at: 'src/native/iota/uses/kappa', to: '../../lambda', },],
        },);
        const before: string = await readFile(fixture.allowListPath, 'utf8',);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: true,
        },);
        expect(report.answered.map(function kindOf(answer): string {
          return answer.kind;
        },),).toEqual(['refused', 'write', 'refused', 'fault', 'write',],);
        expect(reportLines({ report, },),).toEqual([
          'native-write-uses-links: dry run of layout-allow-list/folder-rule.txt',
          'line 4: REFUSED missing-link src/native/alpha -> src/native/beta, '
          + 'decided by line 2: the list holds uses src/native/alpha -> src/native/beta, '
          + 'a use inside a loop it tolerates',
          'line 5: would write src/native/gamma/uses/delta -> ../../delta, and delete the line',
          'line 6: REFUSED missing-link src/native/team/one -> src/native/team, '
          + 'decided by line 6: src/native/team is an ancestor of src/native/team/one, '
          + 'so the link would point up its own tree',
          'line 7: FAULT missing-link src/native/iota -> src/native/kappa, '
          + 'src/native/iota/uses/kappa already stands as a link to ../../lambda',
          'line 8: would write src/native/household/uses/neighbour -> ../../neighbour, and delete the line',
          'totals: 7 entries read, 5 this tool\'s, 2 to write, 2 refused, 1 fault',
        ],);
        expect(await readFile(fixture.allowListPath, 'utf8',),).toBe(before,);
        expect(existsSync(join(fixture.root, 'src/native/gamma/uses',)),).toBe(false,);
        expect(existsSync(join(fixture.root, 'src/native/household/uses',)),).toBe(false,);
        expect(await readlink(join(fixture.root, 'src/native/iota/uses/kappa',),),).toBe('../../lambda',);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    it({
      name: 'a dry run over a tree with no group folder writes nothing and exits 0',
      fn: async () => {
        const fixture: Fixture = await makeCrate({
          files: ['src/native/flat/flat.rs', 'src/native/other/other.rs',],
          entries: [
            '# a fixture list for a dry run',
            'summary-missing src/native/flat src/native/other',
          ],
        },);
        const before: string = await readFile(fixture.allowListPath, 'utf8',);
        const report: WriteUsesLinksReport = await writeUsesLinks({
          crateRoot: fixture.root,
          dryRun: true,
        },);
        expect(reportLines({ report, },),).toEqual([
          'native-write-uses-links: dry run of layout-allow-list/folder-rule.txt',
          'note: no group folder in this tree, so no summary-missing line was read '
          + '(a group is a folder holding a mod.rs and a source folder directly inside it)',
          'totals: 1 entries read, 0 this tool\'s, 0 to write, 0 refused, 0 faults',
        ],);
        expect(await readFile(fixture.allowListPath, 'utf8',),).toBe(before,);
        expect(existsSync(join(fixture.root, 'src/native/flat/uses',)),).toBe(false,);
        expect(report.exitCode,).toBe(0,);
      },
    },),

    //endregion A dry run
  ],
},);
