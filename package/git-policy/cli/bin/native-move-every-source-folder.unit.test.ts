/**
 The every-folder command and the order it takes, run against a crate of the test's own.

 Two controls read the order and the sweep as functions. Two more start the command itself, as a program: one dry run that
 must write nothing and list every folder with its files, targets and refusals, and one real run that must stop at the
 first refusal, naming the folder it stopped at, what it moved and what is left.

 `git` in the fixture is the stand-in `native-source-folder-move.unit.test.ts` also writes: it records the words it was
 given and answers `rev-parse` with a made-up hash. A stand-in holds no claim about Git; what the real run proves is the
 shape of the sweep, not a repository's own answers.
 */
import { spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  folderUses,
  foldersBottomFirst,
  foldersPlaced,
} from './native-move-every-source-folder.ts';
import { readPlacement, } from './native-source-folder-move.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The folder holding the Node this test runs under, which the fixture's stand-in `git` starts through its `env node` line.

 A search path of `/usr/bin:/bin` alone found this image's own Node and none at all on a rented machine, where the pinned
 release stands under `/home/ubuntu/git-policy-cli-rented/node` and every other program the toolchain carries stands under
 `/home/ubuntu/.cargo/bin`: measured on 2026-12-10, a run there read `git rev-parse HEAD exited 127: env: 'node': No such
 file or directory`, and the mover's own formatter was not found either. The fixture's search path is therefore the
 stand-in's folder, this folder, and the path this test runs with, so the toolchain a move formats through is the one the
 test itself runs under.
 */
const NODE_DIRECTORY: string = dirname(process.execPath,);

/**
 The hash the fixture's stand-in `git` answers to `rev-parse HEAD`, which no repository holds.
 */
const STAND_IN_HASH = '0123456789abcdef0123456789abcdef01234567';

/**
 The data one fixture writes: one folder whose files a row places, and one whose file no rule places.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      first_module: ['cli', 'first_target', 'first_module',],
      second_module: ['cli', 'second_target', 'second_module',],
      kept_module: ['cli', 'kept_folder', 'kept_module',],
      a_module_of_a_folded_crate: ['a_folded_crate', 'a_folded_folder', 'a_module_of_a_folded_crate',],
    },
    folder_placement: {
      'native/first_folder': [{ target: 'cli/first_target', files: 1, },],
      'native/second_folder': [{ target: 'cli/second_target', files: 1, },],
      'native/kept_folder': [{ target: 'cli/kept_folder', files: 1, },],
    },
    new_target_folders: {},
    rows_whose_file_is_gone: [],
  },
};

/**
 The target tree's page the fixture writes, whose blocks name each target folder's one file.
 */
const FIXTURE_TARGET_TREE = `# Target tree of the fixture

\`\`\`text
package/fixture/src/
  first_target/
    first_module.rs  <- src/native/first_folder/first_module.rs
      The first module of the fixture.
  second_target/
    second_module.rs  <- src/native/second_folder/second_module.rs
      The second module of the fixture.
\`\`\`
`;

/**
 The group file the fixture writes: one entry of one folder for each target the data names, so the sweep reads a whole
 path for each of them.
 */
const FIXTURE_GROUP = {
  shelves: {
    first_target: { kind: 'entry', purpose: 'The fixture\'s first entry of one folder.', children: ['first_target',], },
    second_target: { kind: 'entry', purpose: 'The fixture\'s second entry of one folder.', children: ['second_target',], },
    kept_folder: { kind: 'entry', purpose: 'The fixture\'s entry of the folder a first sweep already moved.', children: ['kept_folder',], },
    decided_target: { kind: 'entry', purpose: 'The fixture\'s entry of the folder a decided row places a file in.', children: ['decided_target',], },
  },
  target_folders: {
    'cli/first_target': { crate: 'cli', folder: 'first_target', stands_under: 'first_target', why: 'The fixture keeps this folder as an entry of one folder.', },
    'cli/second_target': { crate: 'cli', folder: 'second_target', stands_under: 'second_target', why: 'The fixture keeps this folder as an entry of one folder.', },
    'cli/kept_folder': { crate: 'cli', folder: 'kept_folder', stands_under: 'kept_folder', why: 'The fixture keeps this folder as an entry of one folder.', },
    'cli/decided_target': { crate: 'cli', folder: 'decided_target', stands_under: 'decided_target', why: 'The fixture keeps the folder a decided row sends its file to as an entry of one folder.', },
  },
  libraries: {},
};

/**
 The crate's manifest the fixture writes.
 */
const FIXTURE_MANIFEST = `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/native/lib.rs"
`;

/**
 One fixture crate, made under the run's scratch parent.

 @returns the fixture's root and the words the command is given

 @example
 ```ts
 const fixture = await makeFixture();
 ```
 */
async function makeFixture({ root: givenRoot, refuseTheIndex = false, }: {
  readonly root?: string;
  readonly refuseTheIndex?: boolean;
} = {},): Promise<{
  readonly root: string;
  readonly liftsPath: string;
  readonly gitLog: string;
  readonly gitEnvironment: NodeJS.ProcessEnv;
  readonly words: readonly string[];
}> {
  const root: string = givenRoot ?? (await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-move-every-source-folder-',
  ),)).path;
  await writeFile(
    join(
      root,
      'data.json',
    ),
    `${JSON.stringify(FIXTURE_DATA, null, 2,)}\n`,
  );
  await writeFile(
    join(
      root,
      'target-tree.md',
    ),
    FIXTURE_TARGET_TREE,
  );
  await writeFile(
    join(
      root,
      'Cargo.toml',
    ),
    FIXTURE_MANIFEST,
  );
  /**
   The group file, which gives each target the data names its whole path.
   */
  const groupPath: string = join(
    root,
    'the-group-of-each-target-folder.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify(FIXTURE_GROUP, null, 2,)}\n`,
  );
  const liftsPath: string = join(
    root,
    'lifts.json',
  );
  await writeFile(
    liftsPath,
    `${JSON.stringify({
      'lifted, in the order of the lifts': ['a_lifted_crate',],
      'folded into the program': ['a_folded_crate',],
    }, null, 2,)}\n`,
  );
  await mkdir(
    join(
      root,
      'decided',
    ),
  );
  await mkdir(
    join(
      root,
      'layout-allow-list',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'layout-allow-list',
      'folder-rule.txt',
    ),
    '# The fixture\'s allow list.\n',
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'first_folder',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'second_folder',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'source_guard',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_guard',
      'items_nameable_from_outside_release.txt',
    ),
    '# The fixture\'s published names.\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'lib.rs',
    ),
    '//! The fixture\'s crate root.\npub mod first_folder;\npub mod second_folder;\n',
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'kept_folder',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'kept_folder',
      'kept_module.rs',
    ),
    '//! The module the data places at the name it already holds.\n/// The kept function.\npub fn kept() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'first_module.rs',
    ),
    '//! The first module of the fixture.\n/// The first function.\npub fn first() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'second_folder',
      'second_module.rs',
    ),
    '//! The second module of the fixture.\n/// The second function.\npub fn second() {}\n',
  );
  /**
   The link the first folder holds, which names the folder it uses and is what the move order reads.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'uses',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'second_folder',
      'uses',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'a_note_no_move_writes.txt',
    ),
    'A file of the fixture that no move of either folder writes.\n',
  );
  const gitLog: string = join(
    root,
    'git.jsonl',
  );
  const standInFolder: string = join(
    root,
    'stand-in',
  );
  await mkdir(standInFolder,);
  const standIn: string = join(
    standInFolder,
    'git',
  );
  await writeFile(
    standIn,
    [
      '#!/usr/bin/env node',
      'const fs = require(\'node:fs\');',
      'const log = process.env.FIXTURE_GIT_LOG;',
      String.raw`fs.appendFileSync(log, JSON.stringify({ args: process.argv.slice(2) }) + '\n');`,
      String.raw`if (process.env.FIXTURE_GIT_ONLY_AT_ROOT && process.cwd() !== process.env.FIXTURE_REPOSITORY_ROOT) { process.stdout.write(JSON.stringify({ type: 'finding', policyId: 'require-root', code: 'require-root/not-at-root', message: 'not at the root of the git repository' }) + '\n'); process.exit(1); }`,
      String.raw`if (process.argv[2] === 'rev-parse') process.stdout.write('0123456789abcdef0123456789abcdef01234567\n');`,
      'if (process.argv[2] === \'status\' && process.env.FIXTURE_GIT_TREE_STATUS) process.stdout.write(process.env.FIXTURE_GIT_TREE_STATUS);',
      ...refuseTheIndex
        ? [String.raw`if (process.argv[2] === 'add' || process.argv[2] === 'commit') { process.stderr.write('fatal: the fixture refuses its index\n'); process.exit(128); }`,]
        : [],
      'process.exit(0);',
      '',
    ].join('\n',),
  );
  await chmod(
    standIn,
    0o755,
  );
  return {
    root,
    liftsPath,
    gitLog,
    gitEnvironment: {
      PATH: `${join(
        root,
        'stand-in',
      )}:${NODE_DIRECTORY}:${process.env.PATH ?? ''}`,
      FIXTURE_GIT_LOG: gitLog,
      FIXTURE_REPOSITORY_ROOT: root,
    },
    words: [
      join(
        root,
        'data.json',
      ),
      join(
        root,
        'decided',
      ),
      join(
        root,
        'target-tree.md',
      ),
      liftsPath,
      groupPath,
    ],
  };
}

/**
 One fixture crate inside a folder no repository holds, so a move that declines to write it can be read byte for byte.

 The stand-in `git` answers `rev-parse HEAD` with the empty answer, which is the commit a move starts from in a folder
 no repository holds: the move writes its files, and Git refuses the index `git status` asks for, so the move stops and
 puts back every path it wrote.

 @returns the fixture's root and the words the command is given

 @example
 ```ts
 const fixture = await makeFixtureOutsideARepository();
 ```
 */
async function makeFixtureOutsideARepository(): Promise<{
  readonly root: string;
  readonly liftsPath: string;
  readonly gitLog: string;
  readonly gitEnvironment: NodeJS.ProcessEnv;
  readonly words: readonly string[];
}> {
  const outer = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-move-every-source-folder-',
  ),);
  /**
   The fixture's own folder, which stands inside no repository: `git status` here answers that there is no repository.
   */
  const root: string = join(
    outer.path,
    'a_folder_no_repository_holds',
  );
  await mkdir(root,);
  return makeFixture({
    root,
    refuseTheIndex: true,
  },);
}

/**
 Every file of one fixture tree with its bytes, keyed by its path relative to the fixture's root.

 @param options - the fixture's root

 @returns each regular file's text, keyed by its own path under the root

 @example
 ```ts
 const before = await treeOf({ root: fixture.root });
 ```
 */
async function treeOf({ root, }: {
  readonly root: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each file's text, keyed by its path under the root, without the stand-in `git` and its log.
   */
  const files = new Map<string, string>();
  for (const path of await sourceTreeFiles({ root, },)) {
    const name: string = relative(
      root,
      path,
    );
    if ((name === 'git.jsonl') || name.startsWith('stand-in/',)) continue;
    files.set(
      name,
      // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
      await readFile(
        path,
        'utf8',
      ),
    );
  }
  return files;
}

/**
 The command's own program, which a control starts as `node` starts it.

 @returns its absolute path

 @example
 ```ts
 commandPath(); // '/repo/package/git-policy/cli/bin/native-move-every-source-folder.ts'
 ```
 */
function commandPath(): string {
  return join(
    import.meta.dirname,
    'native-move-every-source-folder.ts',
  );
}

await describe({
  name: 'native-move-every-source-folder',
  children: [
    //region The order the plan gives

    it({
      name: 'orders the folders bottom first, each folder after the folders it uses',
      fn: async () => {
        const order: readonly string[] = foldersBottomFirst({
          folders: ['native/uses_both', 'native/bottom', 'native/uses_bottom',],
          uses: new Map([
            ['native/uses_both', ['native/uses_bottom', 'native/bottom',],],
            ['native/uses_bottom', ['native/bottom',],],
            ['native/bottom', [],],
          ],),
        },);
        expect(order,).toEqual(['native/bottom', 'native/uses_bottom', 'native/uses_both',],);
      },
    },),

    it({
      name: 'reads the folders each folder\'s uses/ links name, and the group a folder stands under',
      fn: async () => {
        const fixture = await makeFixture();
        const uses = await folderUses({
          crateRoot: fixture.root,
          sourceRoot: 'native',
          folders: ['native/first_folder', 'native/first_folder/a_child', 'native/second_folder',],
        },);
        expect(uses.get('native/first_folder/a_child',),).toEqual(['native/first_folder',],);
        expect(uses.get('native/first_folder',),).toEqual([],);
      },
    },),

    it({
      name: 'takes every folder the data names and every folder of the source root that holds Rust files',
      fn: async () => {
        expect(foldersPlaced({
          folders: ['native/a_folder_of_the_data',],
          sourceFolders: ['native/a_folder_of_the_source_root',],
          targetFolders: ['native/a_folder_of_the_data', 'native/a_target_folder',],
        },),).toEqual(['native/a_folder_of_the_data', 'native/a_folder_of_the_source_root',],);
      },
    },),

    //endregion The order the plan gives

    //region The command

    it({
      name: 'lists every folder with its files, targets and refusals in a dry run, and writes nothing',
      fn: async () => {
        const fixture = await makeFixture();
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        const result = await runCommand({
          fixture,
          words: ['--dry-run',],
        },);
        expect(result.status,).toBe(0,);
        expect(result.output,).toContain('first_target/first_module.rs <- native/first_folder/first_module.rs',);
        expect(result.output,).toContain('second_target/second_module.rs <- native/second_folder/second_module.rs',);
        expect(result.output,).toContain('dry run of every folder the data places',);
        expect(result.output,).toContain('already at its target: native/kept_folder (1 files)',);
        expect(result.output,).toContain('folders: 2 read, 0 refused, 1 already at their target, 0 not in this crate, 0 left, 0 unnamed',);
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
      },
    },),

    it({
      name: 'leaves a tree byte for byte as it stood when its move declines to write it, the sweep going on',
      fn: async () => {
        const fixture = await makeFixtureOutsideARepository();
        /**
         The whole tree before the sweep, and the bytes of every file in it.
         */
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        /**
         Every file of the tree, which the fixture's stand-in `rev-parse` answers, so the move lands on a tree of its own.
         */
        const bytes: ReadonlyMap<string, string> = new Map(
          await Promise.all([...before.keys(),].filter(function isFile(name): boolean {
            return before.get(name,) !== undefined;
          },).map(async function read(path): Promise<[string, string]> {
            return [
              path,
              before.get(path,) ?? '',
            ];
          },),),
        );
        const result = await runCommand({
          fixture,
          words: [],
        },);
        expect(result.status,).toBe(1,);
        expect(result.output,).toContain('stopped at \'native/first_folder\'',);
        expect(result.output,).toContain('put back',);
        expect(result.output,).toContain('folders: 0 moved, 0 refused, 0 already at their target, 0 not in this crate, 3 left (native/first_folder, native/kept_folder, native/second_folder), 0 unnamed',);
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
        for (const [path, text] of bytes) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          expect(await readFile(
            join(
              fixture.root,
              path,
            ),
            'utf8',
          ),).toBe(text,);
        }
        /**
         The stand-in's calls, which hold no commit: the move never reached its commit.
         */
        const calls: string = await readFile(
          fixture.gitLog,
          'utf8',
        );
        expect(calls.includes('["commit"',),).toBe(false,);
      },
    },),

    it({
      name: 'refuses a tree a kill left half moved, names how to put it back, and moves nothing',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The tree as a kill between a move's renames and its commit would leave it: a path of the source root that differs
         from HEAD, and the target folder the move had written.
         */
        const dirty: string = ' M src/native/first_folder/first_module.rs\n?? src/native/first_target/first_module.rs\n';
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        const result = await runCommand({
          fixture,
          words: [],
          environment: {
            FIXTURE_GIT_TREE_STATUS: dirty,
          },
        },);
        /**
         The refusal, which names the paths and the commands that put the tree back.
         */
        expect(result.status,).toBe(1,);
        expect(result.output,).toContain('the tree holds 2 paths with changes against HEAD',);
        expect(result.output,).toContain('src/native/first_folder/first_module.rs',);
        expect(result.output,).toContain('git restore --source=HEAD --staged --worktree --',);
        expect(result.output,).toContain('git clean --force --',);
        /**
         Nothing moved and nothing committed, and the tree as it stood.
         */
        const calls: string = await readFile(
          fixture.gitLog,
          'utf8',
        );
        expect(calls,).not.toContain('["commit"',);
        expect(calls,).not.toContain('native/first_target',);
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
      },
    },),

    it({
      name: 'lists every folder standing that the order does not name, and ends with a status that is not 0',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A folder the data does not name, which holds a Rust file of its own: no move visits it, and a sweep that ended
         with nothing left would never say so.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'a_folder_no_round_named',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'a_folder_no_round_named',
            'a_module.rs',
          ),
          '//! A module in a folder the placement data does not name.\n/// The module.\npub fn unplaced() {}\n',
        );
        /**
         The dry run, which lists it, and the real run, which visits none of it.
         */
        const dry: { readonly output: string; readonly status: number; } = await runCommand({
          fixture,
          words: ['--dry-run',],
        },);
        expect(dry.output,).toContain('UNNAMED native/a_folder_no_round_named: the order does not name this folder, and no move visits it',);
        expect(dry.output,).toContain('1 unnamed',);
        expect(dry.status,).toBe(1,);
        const real: { readonly output: string; readonly status: number; } = await runCommand({
          fixture,
          words: [],
        },);
        expect(real.output,).toContain('UNNAMED native/a_folder_no_round_named',);
        expect(real.status,).toBe(1,);
        /**
         The folder, which no move touched.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'a_folder_no_round_named',
            'a_module.rs',
          ),
          'utf8',
        ),).toContain('pub fn unplaced() {}',);
      },
    },),

    it({
      name: 'queues a folder whose files only a decided row places, and prints no UNNAMED for it',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The folder no row of the planning data and no `folder_placement` entry names, and the decided row that places its
         one module: the folder the sweep must visit all the same.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'a_decided_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'a_decided_folder',
            'a_module.rs',
          ),
          '//! A module only a decided row places.\n/// The module.\npub fn decided() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'decided',
            'native__a_decided_folder.json',
          ),
          `${JSON.stringify({
            'native/a_decided_folder/a_module.rs': {
              crate: 'cli',
              folder: 'decided_target',
              file: 'a_module',
              why: 'The fixture places this module by a decided row alone.',
            },
          }, null, 2,)}\n`,
        );
        /**
         The dry run, which reads the folder the rows under `decided/` place as one the order visits.
         */
        const dry: { readonly output: string; readonly status: number; } = await runCommand({
          fixture,
          words: ['--dry-run',],
        },);
        expect(dry.output,).toContain('would move native/a_decided_folder: 1 placed, 0 refused',);
        expect(dry.output,).not.toContain('UNNAMED native/a_decided_folder',);
        expect(dry.output,).toContain('folders: 3 read, 0 refused, 1 already at their target, 0 not in this crate, 0 left, 0 unnamed',);
        expect(dry.status,).toBe(0,);
      },
    },),

    it({
      name: 'ends at a folder that refuses first, and moves and commits nothing after it',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A module no row, no split and no one target places, which the FIRST folder holds, and two targets for that folder,
         so the one-target rule cannot place it: the walk meets its refusal before any folder that would move.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'first_folder',
            'lonely_module.rs',
          ),
          'pub fn lonely() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'data.json',
          ),
          `${JSON.stringify({
            after_the_reformat: {
              ...FIXTURE_DATA.after_the_reformat,
              folder_placement: {
                'native/first_folder': [{ target: 'cli/first_target', files: 1, }, { target: 'cli/other_target', files: 0, },],
                'native/second_folder': [{ target: 'cli/second_target', files: 1, },],
                'native/kept_folder': [{ target: 'cli/kept_folder', files: 1, },],
              },
            },
          }, null, 2,)}\n`,
        );
        const result = await runCommand({
          fixture,
          words: [],
        },);
        /**
         The stop, which names the folder that refused.
         */
        expect(result.output,).toContain('stopped at \'native/first_folder\':',);
        expect(result.status,).toBe(1,);
        /**
         The folder after it, which no walk may move or commit once the one before it refused: no line of the output,
         and no call of the stand-in, names it.
         */
        expect(result.output,).not.toContain('moved native/second_folder:',);
        expect(result.output,).not.toContain('native/second_target',);
        const calls: string = await readFile(
          fixture.gitLog,
          'utf8',
        );
        expect(calls,).not.toContain('native/second_folder',);
        expect(calls,).not.toContain('native/second_target',);
        expect(calls,).not.toContain('["commit"',);
        /**
         The tree: the folder that refused stands as it stood, and no target folder of the one after it exists.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'second_module.rs',
          ),
          'utf8',
        ),).toContain('//! The second module of the fixture.',);
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'second_target',
          ),),
        ).toBe(false,);
      },
    },),

    it({
      name: 'moves every folder that places and stops at the first refusal, naming what it moved and what is left',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A module no row, no split and no one target places, which the second folder holds so the sweep meets it: the
         data gives that folder two targets, so the one-target rule cannot place a module no row names.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'lonely_module.rs',
          ),
          'pub fn lonely() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'data.json',
          ),
          `${JSON.stringify({
            after_the_reformat: {
              ...FIXTURE_DATA.after_the_reformat,
              folder_placement: {
                'native/first_folder': [{ target: 'cli/first_target', files: 1, },],
                'native/second_folder': [{ target: 'cli/second_target', files: 1, }, { target: 'cli/other_target', files: 0, },],
                'native/kept_folder': [{ target: 'cli/kept_folder', files: 1, },],
              },
            },
          }, null, 2,)}\n`,
        );
        const result = await runCommand({
          fixture,
          words: [],
        },);
        expect(result.output,).toContain('moved native/first_folder:',);
        expect(result.output,).toContain('stopped at \'native/second_folder\':',);
        expect(result.output,).toContain('folders: 1 moved, 0 refused, 1 already at their target, 0 not in this crate, 1 left (native/second_folder), 0 unnamed',);
        expect(result.status,).toBe(1,);
        /**
         The commit the first folder made, which the sweep leaves standing, and the second folder's own tree, which no
         move touched.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'first_target',
            'first_module.rs',
          ),
          'utf8',
        ),).toContain('//! The first module of the fixture.',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'second_module.rs',
          ),
          'utf8',
        ),).toContain('//! The second module of the fixture.',);
      },
    },),

    it({
      name: 'refuses a tree of one uncommitted path by name when the run is started below the repository root',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The run started two folders below the repository's root, with a stand-in `git` that refuses every question asked
         anywhere but that root, as this wrapper on `PATH` does, and one path Git reports as changed.
         */
        const run = await runCommand({
          fixture,
          words: ['--dry-run'],
          startedIn: join(
            fixture.root,
            'src',
            'native',
          ),
          environment: {
            FIXTURE_GIT_ONLY_AT_ROOT: '1',
            FIXTURE_GIT_TREE_STATUS: ' M src/native/first_folder/first_module.rs\n',
          },
        },);
        expect(run.status,).toBe(1,);
        /**
         The guard's own refusal, which reads the tree at the repository root whatever folder the run was started in, and
         names the path Git reported.
         */
        expect(run.output,).toContain('the tree holds 1 paths with changes against HEAD',);
        expect(run.output,).toContain('src/native/first_folder/first_module.rs',);
        expect(run.output,).not.toContain('not at the root of the git repository',);
      },
    },),

    it({
      name: 'reads a nested folder whose parent\'s move took its files as already at its target',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A nested folder whose one module the data sends to the parent's target folder, and which uses the parent, so the
         order visits the parent first and the walk of the parent reads the nested folder's file.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'a_nested_folder',
            'uses',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'a_nested_folder',
            'nested_module.rs',
          ),
          '//! The nested folder\'s one module.\n/// The nested function.\npub fn nested() {}\n',
        );
        await symlink(
          join(
            '..',
            '..',
          ),
          join(
            fixture.root,
            'src',
            'native',
            'second_folder',
            'a_nested_folder',
            'uses',
            'second_folder',
          ),
          'dir',
        );
        const data = JSON.parse(await readFile(
          join(
            fixture.root,
            'data.json',
          ),
          'utf8',
        ),) as { after_the_reformat: { placements: Record<string, readonly string[]>; folder_placement: Record<string, readonly { readonly target: string; readonly files: number; }[]>; }; };
        data.after_the_reformat.placements.nested_module = ['cli', 'second_target', 'nested_module',];
        data.after_the_reformat.folder_placement = {
          ...data.after_the_reformat.folder_placement,
          'native/second_folder/a_nested_folder': [{ target: 'cli/second_target', files: 1, },],
        };
        await writeFile(
          join(
            fixture.root,
            'data.json',
          ),
          `${JSON.stringify(data, null, 2,)  }\n`,
        );
        const run = await runCommand({
          fixture,
          words: [],
        },);
        expect(run.status,).toBe(0,);
        /**
         The nested folder's own entry, which finds its file gone and says so rather than moving nothing or refusing.
         */
        expect(run.output,).toContain('already at its target: native/second_folder/a_nested_folder (0 files)',);
        expect(run.output,).not.toContain('REFUSED native/second_folder/a_nested_folder',);
        /**
         The nested folder's file, which the parent's walk moved, and the folder itself, which stands with its link only.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'second_target',
            'nested_module.rs',
          ),),
        ).toBe(true,);
      },
    },),

    it({
      name: 'reads a folder a first sweep already moved as already at its target, and moves the rest',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The first sweep, which moves both folders and commits each.
         */
        const first = await runCommand({
          fixture,
          words: [],
        },);
        expect(first.status,).toBe(0,);
        expect(first.output,).toContain('folders: 2 moved, 0 refused, 1 already at their target, 0 not in this crate, 0 left, 0 unnamed',);
        /**
         The second sweep, which meets neither folder the first one moved and moves nothing, and leaves the folder the
         data places at its own name where it stands.
         */
        const second = await runCommand({
          fixture,
          words: [],
        },);
        expect(second.status,).toBe(0,);
        expect(second.output,).toContain('not in this crate: \'native/first_folder\'',);
        expect(second.output,).toContain('already at its target: native/kept_folder (1 files)',);
        expect(second.output,).toContain('folders: 0 moved, 0 refused, 1 already at their target, 2 not in this crate, 0 left, 0 unnamed',);
        const calls = await readFile(
          fixture.gitLog,
          'utf8',
        );
        /**
         The commits the two sweeps made, which are the first sweep's two and the second sweep's none.
         */
        expect(calls.split('\n',).filter(function isCommit(line): boolean {
          return line.includes('["commit"',);
        },).length,).toBe(2,);
      },
    },),

    //endregion The command

    //region The data this checkout carries

    it({
      name: 'places every file of the folders the split carried the two refused folders into, so the sweep passes them',
      fn: async () => {
        /**
         The crate's root, which is the folder this file's `bin/` sits in.
         */
        const crateRoot: string = join(
          import.meta.dirname,
          '..',
        );
        /**
         The repository's root, which is three folders above the crate's own.
         */
        const repositoryRoot: string = join(
          crateRoot,
          '..',
          '..',
          '..',
        );
        /**
         The two folders the split carried the refused ones into. A real sweep of 2026-12-08 stopped at `testing` and at
         `worktree_copying`, each of whose indexes declared a test file no row of the data and no rule placed; the split
         of 2026-12-07 emptied `src/testing` into the Git half that `the_real_git_and_the_stand_ins_a_control_starts`
         holds and sent the Git-free half to `package/disposable-test-folders/core-rust`, and it sent the `worktree_copy`
         files of `src/worktree_copying` to `copying_ignored_files_into_a_stage` and its three siblings (the group file's
         own sentences for each target folder, `layout-placement/the-group-of-each-target-folder.json`). Neither old
         name stands as a source folder of this crate now, so the two post-split folders carry what the case proves.
         */
        const folders: readonly string[] = [
          'the_real_git_and_the_stand_ins_a_control_starts',
          'extra_working_folders_for_one_project/copying_ignored_files_into_a_stage',
        ];
        for (const folder of folders) {
          // oxlint-disable-next-line no-await-in-loop -- one reading per folder, each over the same unchanging data
          const answer = await readPlacement({
            crateRoot,
            sourceFolder: folder,
            dataPath: join(
              repositoryRoot,
              'doc',
              'planning',
              'cli-git-source-layout-groups.json',
            ),
            decidedPath: join(
              crateRoot,
              'layout-placement',
              'decided',
            ),
          },);
          /**
           What one reading refused, each sentence with the folder it refused in: the sweep stops at the first folder
           this list names.
           */
          const refusals: readonly string[] = answer.refused.map(function sentence(refused): string {
            return `${folder}: ${refused.message}`;
          },);
          expect(answer.placements.length,).toBeGreaterThan(0,);
          expect(refusals,).toEqual([],);
        }
      },
    },),

    //endregion The data this checkout carries

    it({
      name: 'hands the stand-in git a search path that holds the Node this test runs under, so its env node line starts',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         What the first `node` of the fixture's own search path is: the stand-in's `#!/usr/bin/env node` line starts it.
         */
        const found = spawnSync('node', ['--print', 'process.execPath',], {
          env: fixture.gitEnvironment,
          encoding: 'utf8',
        },);
        expect(found.error?.message ?? '',).toBe('',);
        expect((found.stdout ?? '').trim(),).toBe(process.execPath,);
        /**
         The stand-in itself, started the way a run starts it.
         */
        const standIn = spawnSync('git', ['rev-parse', 'HEAD',], {
          env: fixture.gitEnvironment,
          encoding: 'utf8',
        },);
        expect(standIn.error?.message ?? '',).toBe('',);
        expect(standIn.status,).toBe(0,);
        expect((standIn.stdout ?? '').trim(),).toBe(STAND_IN_HASH,);
      },
    }),
  ],
},);

/**
 Runs the command as a program, with the fixture's own words.

 @param options - the fixture and the words the run is given

 @returns what the command printed, and the exit status it ended with

 @example
 ```ts
 const result = await runCommand({ fixture, words: ['--dry-run'] });
 ```
 */
async function runCommand({ fixture, words, environment = {}, startedIn, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly words: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly startedIn?: string;
},): Promise<{ readonly output: string; readonly status: number; }> {
  const { spawn, } = await import('node:child_process',);
  const { once, } = await import('node:events',);
  const child = spawn('node', [
    commandPath(),
    '--crate-root',
    fixture.root,
    '--repository-root',
    fixture.root,
    '--data',
    fixture.words[0] ?? '',
    '--decided',
    fixture.words[1] ?? '',
    '--target-tree-files',
    fixture.words[2] ?? '',
    '--lifts',
    fixture.words[3] ?? '',
    ...fixture.words[4] === undefined ? [] : ['--group', fixture.words[4],],
    '--message-prefix',
    'refactor',
    ...words,
  ], {
    cwd: startedIn ?? undefined,
    env: {
      ...fixture.gitEnvironment,
      ...environment,
    },
  },);
  /**
   Every chunk the command wrote to either of its streams, in the order the streams delivered them.
   */
  const chunks: Buffer[] = [];
  child.stdout.on('data', function stdout(chunk: Buffer): void {
    chunks.push(chunk,);
  },);
  child.stderr.on('data', function stderr(chunk: Buffer): void {
    chunks.push(chunk,);
  },);
  /**
   The child's status, read at its `close`: `exit` fires before its streams have delivered the last lines a refusal writes, so a
   run that refused early could be read as having printed nothing (`AGENTS.md`, rule `QIV`).
   */
  const [status,] = await new Promise<[number]>(function done(resolve): void {
    child.on('close', function closed(code): void {
      resolve([code ?? 1,],);
    },);
  },);
  return {
    output: Buffer.concat(chunks,).toString(),
    status,
  };
}
