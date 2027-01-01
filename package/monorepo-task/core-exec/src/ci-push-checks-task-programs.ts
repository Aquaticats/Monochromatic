/**
 What a task's own work runs: Cargo, Node, the Oxlint wrapper or the repository linter, and the targets of its own file
 one task reaches, read from the targets of a `BUILD` file.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import {
  bodiesOf,
  lintAndInspectTaskNamesOf,
} from './ci-push-checks-test-tasks.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';

//region Constants

/**
 The runnable of a target that runs Node.
 */
const NODE_RUNNABLE = '//:node';

/**
 The runnable of the TypeScript compiler, which comes with the npm packages and so stands in every job that runs Node
 tasks. Type checks start it themselves since 2027-01-01; before, each of them ran Node first.
 */
const COMPILER_RUNNABLE = '//:tsrs';

/**
 The runnable an Oxlint task starts the linter with.
 */
const OXLINT_RUNNABLE = '//:oxlint';

/**
 The program name an Oxlint task starts directly in a shell line.
 */
const OXLINT_PROGRAM = 'oxlint';

/**
 The name the repository linter's wrapper is run by, which another job runs.
 */
const REPOSITORY_LINTER_WRAPPER = 'lint-monochromatic-lint';

/**
 What the Rust targets of a `BUILD` file are run with.
 */
const RUST_RUNNABLES: ReadonlySet<string> = new Set([
  '//:cargo',
  '//:cargo-nextest',
  '//:cargo-shadow',
]);

/**
 The first word of the names of lint tasks.
 */
const LINT_FAMILY = 'lint';

//endregion Constants

//region What a task runs

/**
 The words one body is given, including the groups of its inline scripts.

 @param body - the target that does the work

 @returns each word

 @example
 ```ts
 wordsOf({ body: targetsIn(buildText).get('lint.oxlint') });
 ```
 */
function wordsOf({ body, }: { readonly body: BuildTarget; },): readonly string[] {
  /**
   What the target is given.
   */
  const given = givenByBlock({ block: body.text, },);
  /**
   The words the target's scripts and groups hold.
   */
  const words: string[] = [...given.scripts,];
  for (const group of given.groups) words.push(...group,);
  return words;
}

/**
 Whether one body of a target runs Cargo, directly or in a script it starts.

 @param body - the target that does the work

 @returns whether it runs Cargo

 @example
 ```ts
 bodyRunsRust({ body: targetsIn(buildText).get('test') });
 ```
 */
function bodyRunsRust(body: BuildTarget,): boolean {
  if (RUST_RUNNABLES.has(body.runnable,)) return true;
  /**
   What the target is given, including its inline scripts.
   */
  const given = givenByBlock({ block: body.text, },);
  if (given.scripts
    .some(function scriptRunsCargo(script: string,): boolean {
      return script.includes('runCargo(',)
        || script.includes('containerCargo(',)
        || script.includes('\'cargo\'',)
        || script.includes('"cargo"',)
        || script.includes('\'cargo-nextest\'',)
        || script.includes('"cargo-nextest"',)
        || script.includes('\'cargo-shadow\'',)
        || script.includes('"cargo-shadow"',)
        || script.includes('cargo-with-lock-toolchain',)
        || script.includes('cargo-fmt-of-the-locked-toolchain',);
    },)) return true;
  return given.groups
    .some(function groupRunsCargo(group: readonly string[],): boolean {
      return group.some(function namesCargo(word: string,): boolean {
        /**
         The last part of the word, as a path names its program.
         */
        const base = word.slice(
          Math.max(
            0,
            word.lastIndexOf('/',),
          ) + 1,
        );
        return (base === 'cargo')
          || (base === 'cargo-nextest')
          || (base === 'cargo-shadow')
          || (base === 'cargo-with-lock-toolchain.ts')
          || (base === 'cargo-fmt-of-the-locked-toolchain.ts');
      },);
    },);
}

/**
 Whether a task does any of its work with Cargo, which makes it Rust's.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether it does

 @example
 ```ts
 runsRust({ targets: targetsIn(buildText), name: 'test' });
 ```
 */
export function runsRust({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return bodiesOf({
    targets,
    name,
  },)
    .some(bodyRunsRust,);
}

/**
 The targets of its own file one task runs after, directly or through others, itself included.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @param folder - the package folder, so own targets named by their full address are followed

 @returns their names

 @example
 ```ts
 ownTargetsRunBy({ targets: targetsIn(buildText), name: 'test' });
 ```
 */
export function ownTargetsRunBy({
  targets,
  name,
  folder = '',
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
  readonly folder?: string;
},): ReadonlySet<string> {
  /**
   The names reached so far.
   */
  const reached = new Set<string>();
  /**
   The names still to follow.
   */
  const pending = [name,];
  /**
   The prefix of this folder's own absolute addresses, empty without a folder.
   */
  const ownPrefix = folder === '' ? '' : `//${folder}:`;
  while (pending.length > 0) {
    /**
     The next name.
     */
    const next = pending.pop() ?? '';
    if (reached.has(next,)) continue;
    reached.add(next,);
    for (const address of [
      ...targets.get(next,)
        ?.dependencies
        ?? [],
      ...targets.get(next,)
        ?.invokes
        ?? [],
    ]) {
      // A target of the same folder is written `:name`, or by its full address.
      if (address.startsWith(':',)) pending.push(address.slice(1,),);
      else if ((ownPrefix !== '') && address.startsWith(ownPrefix,)) {
        pending.push(address.slice(ownPrefix.length,),);
      }
    }
  }
  return reached;
}

/**
 Whether one body of a target runs Node or the TypeScript compiler of the npm packages: a target of either, or a shell
 line that starts Node.

 @param body - the target that does the work

 @returns whether it runs Node

 @example
 ```ts
 bodyRunsNode({ body: targetsIn(buildText).get('test.unit') });
 ```
 */
function bodyRunsNode(body: BuildTarget,): boolean {
  if ((body.runnable === NODE_RUNNABLE) || (body.runnable === COMPILER_RUNNABLE)) return true;
  if ((body.kind !== 'run_shell_command') && (body.kind !== 'shell_command')) return false;
  /**
   What the shell line is given.
   */
  const given = givenByBlock({ block: body.text, },);
  return given.groups
    .some(function startsNode(group: readonly string[],): boolean {
      return (group[0] === 'node')
        || ((group[0] === 'exec') && (group[1] === 'node'));
    },);
}

/**
 Whether a word names the oxlint program, as `oxlint` or a path ending in it.

 @param word - one word of a target

 @returns whether the word names oxlint
 */
function wordRunsOxlint(word: string,): boolean {
  /**
   Last path segment of the word.
   */
  const base = word.slice(word.lastIndexOf('/',) + 1,);
  return base === OXLINT_PROGRAM;
}

/**
 Whether one body of a target runs Oxlint, read from its runnable and words rather than its name.

 @param body - the target that does the work

 @returns whether it runs Oxlint

 @example
 ```ts
 bodyRunsOxlint({ body: targetsIn(buildText).get('lint.oxlint') });
 ```
 */
function bodyRunsOxlint(body: BuildTarget,): boolean {
  if (body.runnable === OXLINT_RUNNABLE) return true;
  return wordsOf({ body, },)
    .some(wordRunsOxlint,);
}

/**
 Whether a task's own work runs Node or the TypeScript compiler of the npm packages in every body.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether every body runs Node

 @example
 ```ts
 runsNode({ targets: targetsIn(buildText), name: 'lint.style' });
 ```
 */
export function runsNode({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  /**
   What does the task's own work.
   */
  const bodies = bodiesOf({
    targets,
    name,
  },);
  return (bodies.length > 0)
    && bodies.every(bodyRunsNode,);
}

/**
 Whether any body of a task's own work is the TypeScript compiler of the npm packages.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether the compiler is started

 @example
 ```ts
 startsTheCompiler({ targets: targetsIn(buildText), name: 'lint.types' });
 ```
 */
export function startsTheCompiler({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return bodiesOf({
    targets,
    name,
  },)
    .some(function isTheCompiler(body: BuildTarget,): boolean {
      return body.runnable === COMPILER_RUNNABLE;
    },);
}

/**
 Whether a task's own work runs the Oxlint wrapper.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether any body runs Oxlint

 @example
 ```ts
 runsOxlint({ targets: targetsIn(buildText), name: 'lint.scripts.oxlint' });
 ```
 */
export function runsOxlint({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return bodiesOf({
    targets,
    name,
  },)
    .some(bodyRunsOxlint,);
}

/**
 Whether a task's own work runs the repository linter's wrapper.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether any body runs the repository linter

 @example
 ```ts
 runsRepositoryLinter({ targets: targetsIn(buildText), name: 'lint.monochromatic-lint' });
 ```
 */
export function runsRepositoryLinter({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return bodiesOf({
    targets,
    name,
  },)
    .some(function bodyRunsRepositoryLinter(body: BuildTarget,): boolean {
      return wordsOf({ body, },)
        .some(function namesWrapper(word: string,): boolean {
          return word.includes(REPOSITORY_LINTER_WRAPPER,);
        },);
    },);
}

/**
 The names of the lint tasks one `BUILD` file declares whose targets run the Oxlint wrapper, ordered.

 @param targets - the targets of the file

 @returns each name

 @example
 ```ts
 oxlintTaskNamesOf({ targets: targetsIn(buildText) }); // ['lint.oxlint', 'lint.scope']
 ```
 */
export function oxlintTaskNamesOf({
  targets,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  return lintAndInspectTaskNamesOf({ targets, },)
    .filter(function isOxlintLintTask(name: string,): boolean {
      return ((name.split('.',)[0] ?? '') === LINT_FAMILY)
        && runsOxlint({
          targets,
          name,
        },);
    },);
}

//endregion What a task runs
