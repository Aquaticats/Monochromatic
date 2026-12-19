/**
 Builds the Pants invocation for one task line the push checks or a workflow step names.

 A task reference keeps the colon-separated task name its `BUILD` target declares, while Pants target names replace each
 colon with a dot. A `run_shell_command` target takes forwarded words after `pants run <target> --`; an `adhoc_tool`
 target has a static argument list, so its forwarded flags become the `usage_*` environment variables the generated task
 reads, and the target package declares each name it accepts.

 Imports only `node:` modules, because a push-check step runs on the runner's own Node before any dependency is installed.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- push-check callers read one committed BUILD file synchronously before dependencies are installed. */

import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

//region Constants

/**
 The program that runs a Pants target.
 */
export const PANTS_PROGRAM = 'pants';

/**
 Prefix the Pants generation adds to a flag name to form the environment variable the task body reads.
 */
const USAGE_ENVIRONMENT_PREFIX = 'usage_';

/**
 The separator between a task reference's package and task name.
 */
const TASK_NAME_SEPARATOR = ':';

/**
 The replacement a Pants target name uses for that separator.
 */
const TARGET_NAME_SEPARATOR = '.';

/**
 Where a task reference's package path ends after its `//` prefix.
 */
const TASK_PREFIX_LENGTH = 2;

/**
 Segments a package path `package/<category>/<name>` holds.
 */
const PACKAGE_PATH_SEGMENTS = 3;

/**
 The forwarded-argument separator that marks usage words rather than task words.
 */
const FORWARDED_SEPARATOR = '--';

//endregion Constants

//region The Pants target and its arguments

/**
 The Pants target address of one task reference.

 @param task - a task reference such as `//package/logger/core:test:unit` or `prepare:pnpm`

 @returns the Pants address with every task-name colon replaced by a dot

 @example
 ```ts
 pantsTargetAddressOf({ task: '//package/logger/core:test:unit' });
 // '//package/logger/core:test.unit'
 ```
 */
export function pantsTargetAddressOf({ task, }: { readonly task: string; },): string {
  if (!task.startsWith('//',)) {
    /**
     The root task name with its colons replaced by dots.
     */
    const rootName = task.replaceAll(
      TASK_NAME_SEPARATOR,
      TARGET_NAME_SEPARATOR,
    );
    return `//:${rootName}`;
  }
  /**
   Where the target name starts after the package path.
   */
  const colonAt = task.indexOf(
    TASK_NAME_SEPARATOR,
    TASK_PREFIX_LENGTH,
  );
  if (colonAt === (-1)) return task;
  /**
   The package part, with its leading `//`.
   */
  const packagePart = task.slice(
    0,
    colonAt,
  );
  /**
   The target name with its colons replaced by dots.
   */
  const targetName = task.slice(colonAt + 1,)
    .replaceAll(
    TASK_NAME_SEPARATOR,
    TARGET_NAME_SEPARATOR,
    );
  return `${packagePart}:${targetName}`;
}

/**
 Finds the repository root above a starting directory.

 @param start - directory to search from

 @returns the directory holding `pants.toml`, or the start when none is found
 */
function repositoryRootOf(start: string,): string {
  if (
    existsSync(
      join(
        start,
        'pants.toml',
      ),
    )
  ) return start;
  /**
   Directory one level above the start.
   */
  const parent = dirname(start,);
  return parent === start ? start : repositoryRootOf(parent,);
}

/**
 Reads the target kind of one named target from a BUILD file's text.

 @param buildFile - committed BUILD file to read

 @param targetName - target name to find

 @returns the target kind before the named target
 */
function kindOfTargetInBuild({
  buildFile,
  targetName,
}: {
  readonly buildFile: string;
  readonly targetName: string;
},): 'adhoc_tool' | 'run_shell_command' {
  /**
   Lines of the BUILD file.
   */
  /**
   Text of the BUILD file.
   */
  const text = readFileSync(
    buildFile,
    'utf8',
  );
  /**
   Lines of the BUILD file.
   */
  const lines = text.split('\n',);
  /**
   Line index of the named target declaration.
   */
  const nameIndex = lines.findIndex(function isTargetName(line: string,): boolean {
    return (line === `    name="${targetName}",`) || (line === `    name='${targetName}',`);
  },);
  if (nameIndex === (-1)) return 'adhoc_tool';
  for (let index = nameIndex; index >= 0; index -= 1) {
    /**
     Line at the current position.
     */
    const line = lines[index] ?? '';
    if (line.startsWith('run_shell_command(',)) return 'run_shell_command';
    if (line.startsWith('adhoc_tool(',)) return 'adhoc_tool';
  }
  return 'adhoc_tool';
}

/**
 The Pants target type of one task reference, read from its committed BUILD file.

 @param task - a task reference such as `//package/logger/core.fuzz:fuzz`

 @returns `run_shell_command` for a runnable target and `adhoc_tool` otherwise

 @example
 ```ts
 pantsTargetKindOf({ task: '//package/mvm/cli:run' });
 // 'run_shell_command'
 ```
 */
export function pantsTargetKindOf({ task, }: { readonly task: string; },): 'adhoc_tool' | 'run_shell_command' {
  /**
   Pants target address the task reference names.
   */
  const address = pantsTargetAddressOf({ task, },);
  /**
   Address without its leading double slash.
   */
  const withoutSlashes = address.startsWith('//',) ? address.slice(TASK_PREFIX_LENGTH,) : address;
  /**
   Position of the colon ending the package path.
   */
  const colonAt = withoutSlashes.indexOf(TASK_NAME_SEPARATOR,);
  if (colonAt === (-1)) return 'adhoc_tool';
  /**
   Package path before the colon.
   */
  const packagePath = withoutSlashes.slice(
    0,
    colonAt,
  );
  /**
   Target name after the colon.
   */
  const targetName = withoutSlashes.slice(colonAt + 1,);
  /**
   Repository root that holds the checkout's pants.toml.
   */
  const directory = repositoryRootOf(
    resolve(
      process.cwd(),
    ),
  );
  /**
   Committed BUILD file declaring the target.
   */
  const buildFile = join(
    directory,
    packagePath,
    'BUILD',
  );
  if (!existsSync(buildFile,)) return 'adhoc_tool';
  return kindOfTargetInBuild({
    buildFile,
    targetName,
  },);
}

/**
 The argument list that runs one task target through Pants and makes its exit status the command's.

 @param task - a task reference such as `//package/logger/core:build`

 @returns the arguments after the `pants` program

 @example
 ```ts
 pantsExportCodegenArgsOf({ task: '//package/logger/core:build' });
 // ['--no-pantsd', 'export-codegen', '//package/logger/core:build']
 ```
 */
export function pantsExportCodegenArgsOf({ task, }: { readonly task: string; },): readonly string[] {
  return [
    '--no-pantsd',
    pantsTargetKindOf({ task, },) === 'run_shell_command' ? 'run' : 'export-codegen',
    pantsTargetAddressOf({ task, },),
  ];
}

/**
 The Pants arguments and environment one task line needs.

 @param words - one task line's words, whose first is the task reference

 @returns the arguments after `pants` and the environment additions for its child

 @throws {@link Error} When an `adhoc_tool` task line has a forwarded word that is not a usage flag

 @example
 ```ts
 pantsTaskInvocationOf({ words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000'] });
 ```
 */
export function pantsTaskInvocationOf({ words, }: { readonly words: readonly string[]; },): {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
} {
  /**
   Task reference named by the line's first word.
   */
  const task = words[0] ?? '';
  /**
   Base Pants arguments selected by the target kind.
   */
  const args = pantsExportCodegenArgsOf({ task, },);
  if (pantsTargetKindOf({ task, },) === 'run_shell_command') {
    /**
     Where the forwarded words begin after the optional separator.
     */
    const start = words[1] === FORWARDED_SEPARATOR ? 2 : 1;
    /**
     Words forwarded to the runnable target.
     */
    const forwarded = words.slice(start,);
    return {
      args: forwarded.length === 0
        ? args
        : [
          ...args,
          FORWARDED_SEPARATOR,
          ...forwarded,
        ],
      env: {},
    };
  }
  return {
    args,
    env: pantsForwardedEnvironmentOf({ words, },),
  };
}

/**
 The command line that runs one task target through Pants.

 @param task - task reference such as `//package/logger/core:build`

 @returns command line a person types at the repository root

 @example
 ```ts
 pantsCommandLineOf({ task: '//package/logger/core:build' });
 // 'pants --no-pantsd export-codegen //package/logger/core:build'
 ```
 */
export function pantsCommandLineOf({ task, }: { readonly task: string; },): string {
  return [
    PANTS_PROGRAM,
    ...pantsExportCodegenArgsOf({ task, },),
  ].join(' ',);
}

/**
 Answer of {@link taskReferenceOfPantsAddress} for an address that names no package task target.
 */
export const NOT_A_TASK_REFERENCE: unique symbol = Symbol('the address names no package task target',);

/**
 The task reference a Pants target address names, with every task-name dot back as a colon.

 File targets and targets outside a package folder that holds exactly a category and a name answer
 {@link NOT_A_TASK_REFERENCE}, because the task listing keeps only package task targets.

 @param address - Pants target address such as `package/a/b:lint.types` or `//:chromapm.update`

 @returns task reference such as `//package/a/b:lint:types` or `//:chromapm:update`, or the sentinel for a file target

 @example
 ```ts
 taskReferenceOfPantsAddress({ address: 'package/a/b:lint.types' });
 // '//package/a/b:lint:types'
 ```
 */
export function taskReferenceOfPantsAddress({ address, }: { readonly address: string; },): string | typeof NOT_A_TASK_REFERENCE {
  /**
   Address without a leading double slash.
   */
  const normalized = address.startsWith('//',) ? address.slice(TASK_PREFIX_LENGTH,) : address;
  /**
   Position of the colon that ends the package path.
   */
  const colonAt = normalized.indexOf(TASK_NAME_SEPARATOR,);
  if (colonAt === (-1)) return NOT_A_TASK_REFERENCE;
  /**
   Package path before the colon, empty for a root target.
   */
  const packagePath = normalized.slice(
    0,
    colonAt,
  );
  /**
   Target name after the colon.
   */
  const targetName = normalized.slice(colonAt + TASK_NAME_SEPARATOR.length,);
  if (targetName === '') return NOT_A_TASK_REFERENCE;
  /**
   Package path's segments, which must be `package/<category>/<name>` for a package target.
   */
  const segments = packagePath.split('/',);
  if ((packagePath !== '') && ((segments.length !== PACKAGE_PATH_SEGMENTS) || (segments[0] !== 'package')))
    return NOT_A_TASK_REFERENCE;
  /**
   Task name with its colon separators restored.
   */
  const taskName = targetName.replaceAll(
    TARGET_NAME_SEPARATOR,
    TASK_NAME_SEPARATOR,
  );
  return packagePath === '' ? `//:${taskName}` : `//${packagePath}:${taskName}`;
}

//endregion The Pants target and its arguments

//region Forwarded usage words

/**
 Translates a task line's forwarded usage words into the environment Pants passes to its target.

 The workflow writes a forwarded flag as `--budget 3000` after `--`; mise's own runner exposed it as
 `usage_budget=3000`, which the generated task body reads from its environment. A word that is neither `--flag` nor
 `--flag=value` cannot be expressed and is refused rather than dropped.

 @param words - one task line's words, whose first is the task reference

 @returns environment additions for the Pants child process

 @throws {@link Error} When a forwarded word is neither a flag nor a flag's value

 @example
 ```ts
 pantsForwardedEnvironmentOf({ words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000'] });
 // { usage_budget: '3000' }
 ```
 */
export function pantsForwardedEnvironmentOf({
  words,
}: {
  readonly words: readonly string[];
},): Readonly<Record<string, string>> {
  /**
   Environment additions, keyed by the name the task body reads.
   */
  const environment: Record<string, string> = {};
  /**
   Where the first forwarded word stands, after the task and its optional separator.
   */
  const start = words[1] === FORWARDED_SEPARATOR ? 2 : 1;
  for (let index = start; index < words.length;) {
    /**
     The forwarded word being read.
     */
    const word = words[index] ?? '';
    if (!word.startsWith(FORWARDED_SEPARATOR,)) {
      throw new Error(`cannot pass forwarded word ${JSON.stringify(word,)} to a Pants target: only --flag and --flag=value words translate to usage_* environment variables`,);
    }
    /**
     Where a `--flag=value` word joins its flag and value.
     */
    const equalsAt = word.indexOf('=',);
    /**
     Flag name without its leading dashes.
     */
    const flag = equalsAt === (-1)
      ? word.slice(FORWARDED_SEPARATOR.length,)
      : word.slice(
        FORWARDED_SEPARATOR.length,
        equalsAt,
      );
    if (flag === '') {
      throw new Error(`cannot pass forwarded word ${JSON.stringify(word,)} to a Pants target: it names no flag`,);
    }
    /**
     The word after the flag, when it can be the flag's value.
     */
    const next = words[index + 1];
    /**
     Whether the value is the following word rather than `=`, a value or the boolean `true`.
     */
    const takesNextWord = (equalsAt === (-1)) && (next !== undefined)
      && (!next.startsWith(FORWARDED_SEPARATOR,));
    /**
     The flag's value.
     */
    const value = equalsAt !== (-1)
      ? word.slice(equalsAt + 1,)
      : takesNextWord
        ? next ?? ''
        : 'true';
    /**
     The environment name a generated task reads for this flag.
     */
    const variableName = flag.replaceAll(
      '-',
      '_',
    );
    environment[`${USAGE_ENVIRONMENT_PREFIX}${variableName}`] = value;
    index += takesNextWord ? 2 : 1;
  }
  return environment;
}

//endregion Forwarded usage words
