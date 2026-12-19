/**
 Builds the Pants invocation for one task line the push checks or a workflow step names.

 A task reference keeps the colon-separated task name its `mise.toml` declares, while Pants target names replace each
 colon with a dot. Forwarded words use mise's usage flags (`-- --budget 3000`); an `adhoc_tool` target has a static
 argument list, so those flags become the `usage_*` environment variables the generated task reads, and the target
 package declares each name it accepts.

 Imports only `node:` modules, because a push-check step runs on the runner's own Node before any dependency is installed.

 @module
 */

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
    'export-codegen',
    pantsTargetAddressOf({ task, },),
  ];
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
