/**
 Checks that no workflow installs a runtime at a version of its own instead of the one `chromapm.lock.json` records.

 `.github/actions/task-cli-setup` installs the Node and pnpm the lock lists whenever its `node-version` and
 `pnpm-version` inputs are empty, and `.github/actions/rust-toolchain-setup` installs the Rust toolchain the lock names,
 which is the documented way for a workflow to read the lock. A workflow that passes a runtime version of its own runs
 one no developer, no release job and no other workflow uses, and the value drifts away from the lock silently: the
 pinned Node of this repository has moved on while a workflow kept a hand-written version, and a workflow that installed
 the floating `nightly` channel built a release under a compiler the container gate never ran.

 The check reports the file and the line it fails on, so a job that needs another runtime on purpose can replace it with
 the reason it needs one.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

//region Reading the workflows

/**
 One workflow file: its repository-relative path, its text, and its lines.
 */
type Workflow = {
  readonly path: string;
  readonly text: string;
  readonly lines: readonly string[];
};

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a glob without this would match nothing and every override would go unseen.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Repository-relative paths of every workflow file, in sorted order so a message does not depend on directory order.
 */
const workflowPaths = (await Array.fromAsync(glob('.github/workflows/*.yml', { cwd: repositoryRoot, },),)).toSorted();

/**
 Every workflow of the repository.
 */
const workflows: readonly Workflow[] = await Promise.all(
  workflowPaths.map(async function read(path,): Promise<Workflow> {
    /**
     Whole text of the workflow file.
     */
    const text = await readFile(
      new URL(`../../../../${path}`, import.meta.url,),
      'utf8',
    );
    return {
      path,
      text,
      lines: text.split('\n',),
    };
  },),
);

/**
 Read a file at a repository-relative path, in this test's own tree, or the empty string when the tree holds none: the
 Rust toolchain action does not exist on `main` yet, and a check that threw on its absence would not say what is missing.

 @param path - repository-relative path of the file

 @returns the whole text, and the empty string when there is no such file

 @example
 ```ts
 const action = await repositoryFile('.github/actions/rust-toolchain-setup/action.yml');
 ```
 */
async function repositoryFile(path: string,): Promise<string> {
  try {
    return await readFile(
      new URL(`../../../../${path}`, import.meta.url,),
      'utf8',
    );
  }
  catch (error) {
    // A tree without the file says so by the empty text; any other failure is real and travels.
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return '';
    throw error;
  }
}

/**
 The action whose inputs decide which Node and pnpm a job installs.
 */
const setupAction = await repositoryFile('.github/actions/task-cli-setup/action.yml',);

/**
 The action that installs the Rust toolchain the lock names, which every workflow that compiles Rust uses.
 */
const rustSetupAction = await repositoryFile('.github/actions/rust-toolchain-setup/action.yml',);

/**
 The step program the Rust action runs, which reads the lock's row for it.
 */
const rustSetupProgramPath = 'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts';

/**
 The address of that action, as a step that uses it spells it.
 */
const rustSetupActionUse = 'uses: ./.github/actions/rust-toolchain-setup';

/**
 Version inputs of the setup action that a workflow may pass to override the lock, with the lock row each one falls back
 to when it is empty.
 */
const overridableInputs: readonly { readonly input: string; readonly lockRow: string }[] = [
  { input: 'node-version', lockRow: '.tools.node.version' },
  { input: 'pnpm-version', lockRow: '.tools.pnpm.version' },
];

/**
 Row of `chromapm.lock.json` that names the Rust toolchain every build of this repository compiles with: a dated
 nightly, which the daily update keeps at the newest nightly
 (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`: "Everything nightly." and "the lock's nightly
 is always the latest nightly anyway.").
 */
const rustLockRow = '.tools.rust.version';

//endregion

//region Reading a downloaded script pipe out of a line

/**
 The characters a shell name is made of, so the scan stops at a space, a quote or a semicolon.
 */
const lowercaseLetters = 'abcdefghijklmnopqrstuvwxyz';

/**
 Shells a workflow could pipe a downloaded script into.
 */
const shells = new Set(['sh', 'bash',],);

/**
 The word after the first pipe on one line.

 @param line - One line of a workflow file

 @returns The word after the pipe, or an empty string when there is no pipe

 @example
 ```ts
 commandAfterPipe('          curl -fsSL https://example.test/i.sh | sh'); // 'sh'
 ```
 */
function commandAfterPipe(line: string,): string {
  /**
   Position of the first pipe character.
   */
  const pipeAt = line.indexOf('|',);
  if (pipeAt === (-1)) return '';
  /**
   The text after that pipe.
   */
  const rest = line.slice(pipeAt + 1,);
  /**
   Offset of the first non-space character of that text.
   */
  const from = rest.length - rest.trimStart().length;
  /**
   Letters collected until a non-letter appears.
   */
  const word: string[] = [];
  for (let index = from; index < rest.length; index += 1) {
    /**
     The character at this position.
     */
    const character = rest.charAt(index,);
    if (!lowercaseLetters.includes(character,)) break;
    word.push(character,);
  }
  return word.join('',);
}

/**
 Whether any line of a workflow pipes a download into a shell.

 @param workflow - One workflow file

 @returns True when a shell runs the output of a pipe

 @example
 ```ts
 pipesIntoShell('          curl -fsSL https://example.test/i.sh | sh'); // true
 ```
 */
function pipesIntoShell(workflow: Workflow,): boolean {
  return workflow.lines.some(function feedsAShell(line,) {
    return shells.has(commandAfterPipe(line,),);
  },);
}

//endregion Reading a downloaded script pipe out of a line

//region Reading a rustup command out of a line

/**
 Words of one line, with the empty strings a run of spaces leaves between them dropped.

 YAML forbids a tab in indentation, and these commands are code rather than prose, so a plain space is the separator.

 @param line - one line of a workflow file

 @returns its words, in order

 @example
 ```ts
 wordsOf('    rustup default nightly'); // ['rustup', 'default', 'nightly']
 ```
 */
function wordsOf(line: string,): readonly string[] {
  return line.split(' ',)
    .filter(function notEmpty(word,) {
      return word !== '';
    },);
}

/**
 The word that follows a `rustup` command's own subcommands, which is the toolchain a `rustup toolchain install` or a
 `rustup default` names.

 @param line - one line of a workflow file

 @returns the toolchain word as the line spells it, quotes included, as the only member, or nothing when the line runs
 no `rustup`, runs another subcommand, or stops before naming a toolchain

 @example
 ```ts
 rustupToolchainWord('        rustup default "$RUST_TOOLCHAIN"'); // ['"$RUST_TOOLCHAIN"']
 rustupToolchainWord('      run: rustup target add "$TARGET"'); // []
 ```
 */
function rustupToolchainWord(line: string,): readonly string[] {
  /**
   Words of the line.
   */
  const words = wordsOf(line,);
  if (!words.includes('rustup',))
    return [];
  /**
   The subcommands after it: `toolchain install` is two words and `default` is one.
   */
  const [command, argument, toolchain] = words.slice(words.indexOf('rustup',) + 1,);
  if ((command === 'toolchain') && (argument === 'install'))
    return toolchain === undefined ? [] : [toolchain];
  if (command === 'default')
    return argument === undefined ? [] : [argument];
  return [];
}

/**
 Every place a workflow names a Rust toolchain itself rather than through a variable the lock fills.

 @param workflow - one workflow file

 @returns one `<path>:<line>: <text>` entry per naming line, empty when the workflow types no toolchain

 @example
 ```ts
 typedToolchainSites(workflow); // ['path/.github/workflows/a.yml:12:        rustup default nightly']
 ```
 */
function typedToolchainSites(workflow: Workflow,): readonly string[] {
  return workflow.lines.flatMap(function typedIn(line, index,) {
    /**
     The toolchain word of the line's `rustup toolchain install` or `rustup default`, when it has one.
     */
    const [toolchain] = rustupToolchainWord(line,);
    if (toolchain === undefined)
      return [];
    /**
     Whether the workflow reads the name from a variable instead of typing it.
     */
    const namesAVariable = toolchain.includes('$',);
    return namesAVariable
      ? []
      : [`${workflow.path}:${String(index + 1)}: ${line.trim()}`];
  },);
}

//endregion

await describe({
  name: 'workflow toolchain versions',
  children: [
    it({
      name: 'finds the workflows it reads, so an empty selection cannot pass the checks below',
      fn: async function findsItsSubjects() {
        expect(workflowPaths.length,).toBeGreaterThan(0,);
      },
    }),
    it({
      name: 'leave every version input of the setup action empty, so each job installs the toolchain the lock records',
      fn: async function noOverrides() {
        const overrides = workflows.flatMap(function overridesOf(workflow,) {
          return workflow.lines.flatMap(function inputsOf(line, index,) {
            const trimmed = line.trim();
            const passesInput = overridableInputs.some(function isVersionInput({ input, },) {
              return trimmed.startsWith(`${input}:`);
            },);
            return passesInput ? [`${workflow.path}:${String(index + 1)}: ${trimmed}`] : [];
          },);
        },);
        expect(overrides,).toEqual([],);
      },
    }),
    it({
      name: 'take both versions from chromapm.lock.json when a job passes neither, so emptying an input cannot leave a guess in place',
      fn: async function defaultsReadTheLock() {
        for (const { lockRow } of overridableInputs) expect(setupAction,).toContain(lockRow,);
      },
    }),

    it({
      name: 'never pipe a downloaded script into a shell, which would run whatever the endpoint serves on a runner with the job\'s credentials',
      fn: async function noInstallerScripts() {
        expect(workflows.filter(pipesIntoShell,)
          .map(function pathOf(workflow,) {
            return workflow.path;
          },),).toEqual([],);
      },
    }),
    it({
      name: 'report a download piped into a shell and leave a download piped into a checksum command alone, so the check above cannot pass by reading nothing',
      fn: async function detectorHasBothOutcomes() {
        /**
         A workflow that pipes a downloaded installer into a shell, as pnpr-publish did until 2026-12-17.
         */
        const installers: Workflow = {
          path: '.github/workflows/example.yml',
          text: '',
          lines: [
            '      - name: Install a tool',
            '        run: |',
            '          curl -fsSL https://example.test/install.sh | sh',
          ],
        };
        /**
         A workflow that verifies a downloaded archive, which pipes into a checksum command and not a shell.
         */
        const verified: Workflow = {
          path: '.github/workflows/example.yml',
          text: '',
          lines: [
            '      - name: Verify an archive',
            '        run: |',
            '          echo "$sum  $archive" | sha256sum --check --strict',
          ],
        };
        expect(pipesIntoShell(installers,),).toBe(true,);
        expect(pipesIntoShell(verified,),).toBe(false,);
      },
    }),

    //region The Rust toolchain

    it({
      name: 'name a shell variable rather than a typed toolchain in every rustup install or default, so a build gets the compiler the gate ran',
      fn: async function noTypedRustToolchain() {
        expect(workflows.flatMap(typedToolchainSites,),).toEqual([],);
      },
    }),
    it({
      name: 'report a typed toolchain in the text a workflow would hold, so the check above cannot pass by reading nothing',
      fn: async function typedToolchainIsReported() {
        /**
         A workflow that installs the floating channel, as sixteen release jobs did until 2026-12-02.
         */
        const typed: Workflow = {
          path: '.github/workflows/example.yml',
          text: '',
          lines: [
            '    - name: Install Rust toolchain',
            '      run: |',
            '        rustup toolchain install nightly --profile minimal --no-self-update',
            '        rustup default nightly',
          ],
        };
        /**
         A workflow that takes the name from a variable, which is the shape the check asks for.
         */
        const throughAVariable: Workflow = {
          path: '.github/workflows/example.yml',
          text: '',
          lines: [
            '    - name: Install Rust toolchain',
            '      run: |',
            '        rustup toolchain install "$toolchain" --profile minimal --no-self-update',
            '        rustup run "$toolchain" rustc --version --verbose',
          ],
        };
        expect(typedToolchainSites(typed,),).toHaveLength(2,);
        expect(typedToolchainSites(throughAVariable,),).toEqual([],);
      },
    }),
    it({
      name: 'install the lock\'s toolchain through the action, whose step program names the row it reads',
      fn: async function rustActionReadsTheLock() {
        expect(rustSetupAction,).toContain(`node ${rustSetupProgramPath}`,);
        /**
         The step program the action runs.
         */
        const program = await repositoryFile(rustSetupProgramPath,);
        expect(program,).toContain(rustLockRow,);
      },
    }),
    it({
      name: 'take the Rust toolchain from the lock wherever a job compiles one, through the action or by reading the row, rather than from the runner image',
      fn: async function everyRustJobUsesTheAction() {
        /**
         Workflows whose jobs compile Rust, and that name neither the action nor the lock's row.
         */
        const compilers = workflows.filter(function compilesRust(workflow,) {
          return workflow.lines.some(function runsCargo(line,) {
            /**
             The line without its indentation, which is what a `run:` value of a step looks like.
             */
            const trimmed = line.trim();
            return (trimmed === 'run: cargo package') || trimmed.startsWith('run: cargo build ')
              || trimmed.startsWith('run: cargo publish');
          },);
        },)
          .filter(function notTheToolchainSetupItself(workflow,) {
            return !workflow.path.includes('rust-toolchain-setup',);
          },)
          .filter(function namesNeither(workflow,) {
            return !(workflow.text.includes(rustSetupActionUse,) || workflow.text.includes(rustLockRow,));
          },)
          .map(function pathOf(workflow,) {
            return workflow.path;
          });
        expect(compilers,).toEqual([],);
      },
    }),

    //endregion
  ],
},);
