import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isJsonRecord, } from './json-shape.ts';

//region Which task tests a package

/**
 Logger root for test planning.
 */
const moduleLogger = tagged({ tag: 'pnpr-test-plan', },);

/**
 Target names that run a package's tests, the preferred one first.
 */
export const TEST_TARGET_NAMES = [
  'test.unit',
  'test',
] as const;

/**
 Pants goal that really runs a target of each kind.
 `export-codegen` on a `run_shell_command` target runs nothing and exits 0.
 */
const GOAL_BY_TARGET_KIND: ReadonlyMap<string, 'export-codegen' | 'run'> = new Map([
  [
    'adhoc_tool',
    'export-codegen',
  ],
  [
    'run_shell_command',
    'run',
  ],
],);

/**
 How one package's tests run before its archive is uploaded.
 */
export type PackageTestPlan =
  | {
    /**
     The package declares a test target.
     */
    readonly kind: 'task';
    /**
     Target name in the package's `BUILD`.
     */
    readonly target: string;
    /**
     Pants goal that runs a target of its kind.
     */
    readonly goal: 'export-codegen' | 'run';
  }
    | {
    /**
     The package declares no test target.
     */
      readonly kind: 'none';
    };

/**
 Error for a test target of a kind this program has no way to run, so the package cannot count as tested.
 */
export class UnrunnableTestTargetError extends Error {
  /**
   Creates the error naming the target, its kind, and both ways to resolve it.

   @param directory - Repository-relative package directory.

   @param target - Test target name.

   @param targetKind - Pants target type that declares it.

   @example
   ```ts
   throw new UnrunnableTestTargetError({ directory: 'package/example/core', target: 'test.unit', targetKind: 'shell_command' });
   ```
   */
  constructor(
    {
      directory,
      target,
      targetKind,
    }: {
      readonly directory: string;
      readonly target: string;
      readonly targetKind: string;
    },
  ) {
    super(
      `${directory}/BUILD declares ${target} as ${targetKind}, which this publish program does not know how to run, `
        + `so the package is not counted as tested. Declare ${target} as ${[...GOAL_BY_TARGET_KIND.keys(),].join(' or ',)}, `
        + 'or teach GOAL_BY_TARGET_KIND in package/config/pnpr/src/package-test-plan.ts the goal that runs that kind.',
    );
    this.name = 'UnrunnableTestTargetError';
  }
}

/**
 Whether a line opens a call at its start, such as `adhoc_tool(`:
 the text before the first parenthesis holds no space, comment, quote or equals sign.

 @param line - One line of a `BUILD` file.

 @returns Whether the text before the first parenthesis is a call name.

 @example
 ```ts
 opensCall('adhoc_tool(name="x",');
 // => true
 ```
 */
function opensCall(line: string,): boolean {
  /**
   Position of the first opening parenthesis.
   */
  const parenthesis = line.indexOf('(',);
  if (parenthesis <= 0)
    return false;
  /**
   Text before the parenthesis.
   */
  const call = new Set(line.slice(
    0,
    parenthesis,
  ));
  return ![
    ' ',
    '\t',
    '#',
    '"',
    "'",
    '=',
  ].some(function isInCall(character,) {
    return call.has(character,);
  },);
}

/**
 Records the target a line names with a `name` argument, when it names one.

 @param text - Line of a `BUILD` file, or the part of it after an opening parenthesis.

 @param call - Call the line belongs to.

 @param kinds - Target type by target name, which gains the named target.

 @mutates kinds - gains one entry when the line declares a name.

 @example
 ```ts
 recordNamedTarget({ text: '    name="test.unit",', call: 'adhoc_tool', kinds });
 ```
 */
function recordNamedTarget(
  {
    text,
    call,
    kinds,
  }: {
    readonly text: string;
    readonly call: string;
    readonly kinds: Map<string, string>;
  },
): void {
  /**
   Line without its indentation.
   */
  const trimmed = text.trim();
  if (!trimmed.startsWith('name',))
    return;
  /**
   What follows the word, which declares a name only when an equals sign and a quote come next.
   */
  const afterWord = trimmed.slice('name'.length,)
    .trimStart();
  if (!afterWord.startsWith('=',))
    return;
  /**
   Quoted value and whatever follows it.
   */
  const value = afterWord.slice('='.length,)
    .trimStart();
  /**
   Quote character opening the value.
   */
  const quote = value.charAt(0,);
  if ((quote !== '"') && (quote !== "'"))
    return;
  /**
   Position of the closing quote.
   */
  const end = value.indexOf(
    quote,
    quote.length,
  );
  if (end === (-1))
    return;
  kinds.set(
    value.slice(
      quote.length,
      end,
    ),
    call,
  );
}

/**
 Pants target type of every named target a `BUILD` file declares, read in one pass over its lines.

 @param buildText - Contents of a `BUILD` file.

 @returns Target type by target name.

 @example
 ```ts
 targetKindsByName('adhoc_tool(\n    name="test.unit",\n)\n');
 // => Map { 'test.unit' => 'adhoc_tool' }
 ```
 */
function targetKindsByName(buildText: string,): ReadonlyMap<string, string> {
  /**
   Kinds found so far.
   */
  const kinds = new Map<string, string>();
  /**
   Call the following lines belong to; each line that opens a call rebinds it.
   */
  let call = '';
  for (const line of buildText.split('\n',)) {
    /**
     Whether this line opens a call.
     */
    const opens = opensCall(line,);
    /**
     Position of the parenthesis that opened it.
     */
    const parenthesis = line.indexOf('(',);
    if (opens)
      call = line.slice(
        0,
        parenthesis,
      );
    recordNamedTarget({
      text: opens ? line.slice(parenthesis + '('.length,) : line,
      call,
      kinds,
    },);
  }
  return kinds;
}

/**
 Text of a package's `BUILD` file, empty when it has none.

 @param path - `BUILD` file to read.

 @returns File contents, or an empty string when the file is absent.

 @throws Error when the file cannot be read for a reason other than being absent.

 @example
 ```ts
 await readBuildText({ path: '/repo/package/logger/core/BUILD' });
 ```
 */
async function readBuildText({ path, }: { readonly path: string; },): Promise<string> {
  try {
    await stat(path,);
  }
  catch (error) {
    if (isJsonRecord(error,) && (error.code === 'ENOENT')) {
      moduleLogger.debug(`${path} is absent`,);
      return '';
    }
    throw error;
  }
  return readFile(
    path,
    'utf8',
  );
}

/**
 Decides which task tests a package before its archive is uploaded.

 @param packageDirectory - Absolute package directory.

 @param directory - Repository-relative package directory, for diagnostics.

 @returns `task` with the target and the goal that runs it, or `none` when `BUILD` declares no test target.

 @throws {@link UnrunnableTestTargetError} when the test target is of a kind with no known goal.

 @example
 ```ts
 await planPackageTest({ packageDirectory: '/repo/package/logger/core', directory: 'package/logger/core' });
 // => { kind: 'task', target: 'test.unit', goal: 'export-codegen' }
 ```
 */
export async function planPackageTest(
  {
    packageDirectory,
    directory,
  }: {
    readonly packageDirectory: string;
    readonly directory: string;
  },
): Promise<PackageTestPlan> {
  /**
   Target type by name, from the package's `BUILD`.
   */
  const kinds = targetKindsByName(await readBuildText({
    path: join(
      packageDirectory,
      'BUILD',
    ),
  },),);
  /**
   First test target name the package declares.
   */
  const target = TEST_TARGET_NAMES.find(function isDeclared(name,) {
    return kinds.has(name,);
  },);
  if (target === undefined) {
    moduleLogger.debug(`${directory}: BUILD declares no test target`,);
    return { kind: 'none', };
  }
  /**
   Pants target type declaring it.
   */
  const targetKind = kinds.get(target,) ?? '';
  /**
   Goal that runs that type.
   */
  const goal = GOAL_BY_TARGET_KIND.get(targetKind,);
  if (goal === undefined)
    throw new UnrunnableTestTargetError({
      directory,
      target,
      targetKind,
    },);
  moduleLogger.debug(`${directory}: ${target} is ${targetKind}, run with pants ${goal}`,);
  return {
    kind: 'task',
    target,
    goal,
  };
}

//endregion Which task tests a package
