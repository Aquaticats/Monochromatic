/**
 Lists the package targets the daily update's checks and build decisions read, through Pants itself: `pants list` gives
 the target addresses and `pants peek` gives each target's runnable, arguments and task dependencies.

 @module
 */

import spawn from 'nano-spawn';

import { TASK_LISTING_TIMEOUT_MS, } from './daily-update-check-bounds.ts';
import type { ListedTask, } from './daily-update-package-check-types.ts';
import {
  NOT_A_TASK_REFERENCE,
  PANTS_PROGRAM,
  pantsTargetAddressOf,
  taskReferenceOfPantsAddress,
} from './pants-task-invocation.ts';

//region Constants

/**
 Target names the task listing keeps: the checks, the build tasks and the tasks that say which build a test runs.
 */
const CHECK_TARGET_NAMES: ReadonlySet<string> = new Set([
  'lint.clippy',
  'lint.types',
  'test.unit',
  'lint.oxlint',
]);

/**
 Target name of the combined build-and-type-check task.
 */
const COMBINED_TARGET_NAME = 'buildAndLint.types';

/**
 Target name of the test task, whose dependencies or command name the build that runs before a check.
 */
const TEST_TARGET_NAME = 'test';

/**
 Target name of the plain build task.
 */
const BUILD_TARGET_NAME = 'build';

/**
 Prefix of target names that build a package.
 */
const BUILD_TARGET_PREFIX = 'build.';

/**
 Target names whose command text is needed to tell a Rust compile from a TypeScript type check.
 */
const PEEK_CHECK_TARGET_NAMES: ReadonlySet<string> = new Set([
  'lint.clippy',
  'lint.types',
]);

/**
 Most target addresses one `pants peek` invocation is asked for, so one command's output stays a manageable size.
 */
const PEEK_BATCH_SIZE = 100;

/**
 Leading slashes a Pants target address may carry.
 */
const LEADING_SLASHES = '//';

//endregion Constants

//region Reading one peeked target

/**
 What one target's command text is, read from its runnable and arguments as `pants peek` reports them.

 @param target - one target object from `pants peek`

 @returns command text, empty for a value that names no command

 @example
 ```ts
 taskCommandOf({ runnable: '//:node', args: ['--input-type=module-typescript', '-e', 'cargo check'] });
 ```
 */
export function taskCommandOf(target: unknown,): string {
  if (((typeof target) !== 'object') || (target === null))
    return '';
  /**
   Command text pieces, runnable first then each argument.
   */
  const pieces: string[] = [];
  if (('runnable' in target) && ((typeof target.runnable) === 'string'))
    pieces.push(target.runnable,);
  if (('args' in target) && Array.isArray(target.args,)) {
    for (const argument of target.args) {
      if ((typeof argument) === 'string')
        pieces.push(argument,);
    }
  }
  return pieces.join(' ',);
}

/**
 Strips a leading `//` from a Pants address.

 @param address - a Pants address

 @returns address without leading slashes

 @example
 ```ts
 withoutLeadingSlashes('//package/a/b:build'); // 'package/a/b:build'
 ```
 */
function withoutLeadingSlashes(address: string,): string {
  return address.startsWith(LEADING_SLASHES,) ? address.slice(LEADING_SLASHES.length,) : address;
}

/**
 Target name of one Pants address.

 @param address - a Pants address such as `package/a/b:lint.types`

 @returns target name after the colon

 @example
 ```ts
 targetNameOf('package/a/b:lint.types'); // 'lint.types'
 ```
 */
function targetNameOf(address: string,): string {
  /**
   Address without leading slashes.
   */
  const normalized = withoutLeadingSlashes(address,);
  /**
   Position of the colon that starts the target name.
   */
  const colonAt = normalized.lastIndexOf(':',);
  return colonAt === (-1) ? '' : normalized.slice(colonAt + 1,);
}

/**
 Package path of one Pants address.

 @param address - a Pants address

 @returns path before the colon

 @example
 ```ts
 packagePathOf('package/a/b:build'); // 'package/a/b'
 ```
 */
function packagePathOf(address: string,): string {
  /**
   Address without leading slashes.
   */
  const normalized = withoutLeadingSlashes(address,);
  /**
   Position of the colon that starts the target name.
   */
  const colonAt = normalized.lastIndexOf(':',);
  return colonAt === (-1) ? '' : normalized.slice(
    0,
    colonAt,
  );
}

/**
 Whether this target is a build task.

 @param address - a Pants address

 @returns true for a build target

 @example
 ```ts
 isBuildTarget('package/a/b:build.js'); // true
 ```
 */
function isBuildTarget(address: string,): boolean {
  /**
   Target name after the package path.
   */
  const targetName = targetNameOf(address,);
  return (targetName === BUILD_TARGET_NAME) || targetName.startsWith(BUILD_TARGET_PREFIX,);
}

/**
 Whether this target is one the task listing keeps.

 @param address - a Pants address

 @returns true for a check, build, test or combined target

 @example
 ```ts
 isListedTarget('package/a/b:lint.types'); // true
 ```
 */
export function isListedTarget(address: string,): boolean {
  /**
   Target name after the package path.
   */
  const targetName = targetNameOf(address,);
  return CHECK_TARGET_NAMES.has(targetName,)
    || (targetName === TEST_TARGET_NAME)
    || (targetName === COMBINED_TARGET_NAME)
    || isBuildTarget(address,);
}

/**
 Whether this target's command text is needed to classify a check or find the build its test runs.

 @param address - a Pants address

 @returns true for a check target whose command tells its kind and for a test target

 @example
 ```ts
 needsCommandText('package/a/b:lint.types'); // true
 ```
 */
function needsCommandText(address: string,): boolean {
  /**
   Target name after the package path.
   */
  const targetName = targetNameOf(address,);
  return PEEK_CHECK_TARGET_NAMES.has(targetName,)
    || (targetName === TEST_TARGET_NAME);
}

/**
 Task references of the Pants package task targets one target depends on.

 @param target - one target object from `pants peek`

 @param knownTargets - every adhoc_tool target address the listing reported, without leading slashes

 @returns task references of the dependencies that are package task targets

 @example
 ```ts
 taskDependenciesOf({ dependencies: ['package/a/b:_test_step_0',], }, knownTargets);
 ```
 */
function taskDependenciesOf({
  target,
  knownTargets,
}: {
  readonly target: unknown;
  readonly knownTargets: ReadonlySet<string>;
},): readonly string[] {
  if (((typeof target) !== 'object')
    || (target === null)
    || (!('dependencies' in target))
    || (!Array.isArray(target.dependencies,)))
    return [];
  /**
   Task references of the dependency targets, in the order Pants lists them.
   */
  const dependencies: string[] = [];
  for (const dependency of target.dependencies) {
    if ((typeof dependency) !== 'string')
      continue;
    /**
     Dependency address without leading slashes.
     */
    const address = withoutLeadingSlashes(dependency,);
    if (!knownTargets.has(address,))
      continue;
    /**
     Task reference the address names, absent for a file or non-package target.
     */
    const reference = taskReferenceOfPantsAddress({ address, },);
    if ((reference !== NOT_A_TASK_REFERENCE) && (!dependencies.includes(reference,)))
      dependencies.push(reference,);
  }
  return dependencies;
}

//endregion Reading one peeked target

//region Listing the targets

/**
 One target object from `pants peek`, reduced to the fields the listing reads.
 */
type PeekedTarget = {
  /**
   Command text, from runnable and arguments.
   */
  readonly command: string;
  /**
   Task references of package task dependencies.
   */
  readonly dependencies: readonly string[];
};

/**
 Asks Pants for the details of a batch of target addresses.

 @param repository - absolute repository path

 @param addresses - target addresses without leading slashes

 @returns parsed peek objects, one per target

 @throws Error when Pants prints something other than a JSON list

 @example
 ```ts
 const targets = await peekTargets({ repository: '/r', addresses: ['package/a/b:lint.types',], });
 ```
 */
async function peekTargets({
  repository,
  addresses,
}: {
  readonly repository: string;
  readonly addresses: readonly string[];
},): Promise<readonly unknown[]> {
  /**
   What `pants peek` printed.
   */
  const { stdout, } = await spawn(
    PANTS_PROGRAM,
    [
      '--no-pantsd',
      'peek',
      ...addresses.map(function addressed(address,) {
        return `//${address}`;
      },),
    ],
    {
      cwd: repository,
      timeout: TASK_LISTING_TIMEOUT_MS,
    },
  );
  /**
   Parsed target list.
   */
  const targets: unknown = JSON.parse(stdout,);
  if (!Array.isArray(targets,))
    throw new Error('pants peek printed something other than a JSON list',);
  return targets.map(function asUnknown(target: unknown,): unknown {
    return target;
  },);
}

/**
 Every check, build and test target of every package, with command text for the checks and tests and their task
 dependencies, read through Pants.

 @param repository - absolute repository path

 @returns listed tasks, ordered by address

 @throws SubprocessError when Pants fails or runs past its time bound

 @throws Error when Pants prints something other than a JSON list

 @example
 ```ts
 const tasks = await listPantsTasks('/var/home/user/Monochromatic',);
 ```
 */
export async function listPantsTasks(repository: string,): Promise<readonly ListedTask[]> {
  /**
   What `pants list` printed for the package adhoc targets.
   */
  const { stdout: listing, } = await spawn(
    PANTS_PROGRAM,
    [
      '--no-pantsd',
      'list',
      '--filter-target-type=adhoc_tool',
      'package::',
    ],
    {
      cwd: repository,
      timeout: TASK_LISTING_TIMEOUT_MS,
    },
  );
  /**
   Every adhoc tool target address, in listing order.
   */
  const allAddresses = listing.split('\n',)
    .map(function trimmed(line,) {
      return withoutLeadingSlashes(line.trim(),);
    },)
    .filter(function nonEmpty(address,) {
      return address !== '';
    },);
  /**
   Address set used to keep only task dependencies and file dependencies out of the task dependency graph.
   */
  const knownTargets = new Set(allAddresses,);
  /**
   Targets the listing keeps.
   */
  const selectedAddresses = allAddresses.filter(isListedTarget,);
  /**
   Targets whose command text and dependencies are read.
   */
  const toPeek = new Set(selectedAddresses.filter(needsCommandText,),);
  /**
   Details of every peeked target, by address.
   */
  const peeked = new Map<string, PeekedTarget>();
  /**
   Addresses waiting to be peeked, including local dependency targets whose command text the kind chain reads.
   */
  let pending = [...toPeek,];
  /**
   Whether the build targets of packages with test targets have been added to the peek queue.
   */
  let buildTargetsQueued = false;
  while ((pending.length > 0) || (!buildTargetsQueued)) {
    if ((pending.length === 0) && (!buildTargetsQueued)) {
      buildTargetsQueued = true;
      /**
       Packages whose test target was peeked, whose build targets decide the build a check runs first.
       */
      const testedPackages = new Set([...peeked.keys(),]
        .filter(function isTestTarget(address,) {
          return targetNameOf(address,) === TEST_TARGET_NAME;
        },)
        .map(function packageOf(address,) {
          return packagePathOf(address,);
        },),);
      for (const address of selectedAddresses) {
        if (isBuildTarget(address,)
          && testedPackages.has(packagePathOf(address,),)
          && (!toPeek.has(address,))) {
          toPeek.add(address,);
          pending.push(address,);
        }
      }
      if (pending.length === 0)
        break;
    }
    /**
     Next batch of addresses to peek.
     */
    const batch = pending.slice(
      0,
      PEEK_BATCH_SIZE,
    );
    pending = pending.slice(PEEK_BATCH_SIZE,);
    /**
     Target objects Pants printed for this batch, one batch at a time because each batch's dependencies decide the next.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the next batch is the dependencies this batch reports, so one batch waits before the next is known
    const targets = await peekTargets({
      repository,
      addresses: batch,
    },);
    for (const target of targets) {
      if (((typeof target) !== 'object')
        || (target === null)
        || (!('address' in target))
        || ((typeof target.address) !== 'string'))
        continue;
      /**
       Peeked target's address without leading slashes.
       */
      const address = withoutLeadingSlashes(target.address,);
      if (peeked.has(address,))
        continue;
      /**
       Package task dependencies of this target.
       */
      const dependencies = taskDependenciesOf({
        target,
        knownTargets,
      },);
      peeked.set(
        address,
        {
          command: taskCommandOf(target,),
          dependencies,
        },
      );
      for (const dependency of dependencies) {
        /**
         Address a dependency reference names, without its leading slashes.
         */
        const dependencyAddress = withoutLeadingSlashes(pantsTargetAddressOf({ task: dependency, },),);
        if (knownTargets.has(dependencyAddress,)
          && (!peeked.has(dependencyAddress,))
          && (!pending.includes(dependencyAddress,)))
          pending.push(dependencyAddress,);
      }
    }
  }
  /**
   Every listed task, selected targets first with unpeeked build targets as commandless entries.
   */
  const listed: ListedTask[] = [];
  /**
   Addresses already emitted, so a peeked dependency target is emitted once.
   */
  const emitted = new Set<string>();
  for (const address of [
    ...selectedAddresses,
    ...peeked.keys(),
  ]) {
    if (emitted.has(address,))
      continue;
    emitted.add(address,);
    /**
     Task reference this address names, absent for a file target.
     */
    const name = taskReferenceOfPantsAddress({ address, },);
    if (name === NOT_A_TASK_REFERENCE)
      continue;
    /**
     Details Pants gave for this target, absent when only its address was listed.
     */
    const detail = peeked.get(address,);
    listed.push({
      name,
      command: detail?.command ?? '',
      dependencies: detail?.dependencies ?? [],
    },);
  }
  return listed;
}

//endregion Listing the targets
