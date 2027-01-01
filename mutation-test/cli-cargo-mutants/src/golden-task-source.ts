import { readFile } from 'node:fs/promises';

/**
 One target's run text from a Pants BUILD file and how the target runs it.
 */
export type TaskSource = {
  readonly source: string;
  readonly inline: boolean;
};

/**
 Opening line of one generated `adhoc_tool` target, including its newline.
 */
const TARGET_HEADER = 'adhoc_tool(\n';

/**
 Line that closes one generated `adhoc_tool` target.
 */
const TARGET_CLOSE = '\n)';

/**
 Prefix of a target's name line.
 */
const NAME_PREFIX = 'name="';

/**
 Prefix of a target's runnable line.
 */
const RUNNABLE_PREFIX = 'runnable="';

/**
 Prefix of a target's argument list line.
 */
const ARGS_PREFIX = 'args=';

/**
 Runnable that starts Node with the argument list.
 */
const NODE_RUNNABLE = '//:node';

/**
 Runnable that starts the shell with the argument list.
 */
const SHELL_RUNNABLE = '//:sh';

/**
 First argument that makes Node run inline TypeScript source.
 */
const INLINE_NODE_MODULE_TYPE = '--input-type=module-typescript';

/**
 Second argument that makes Node run inline TypeScript source.
 */
const INLINE_NODE_EVALUATE = '-e';

/**
 Shell argument that carries the command text.
 */
const SHELL_COMMAND_FLAG = '-c';

/**
 Marker returned when a target line does not declare the quoted setting.
 */
const NOT_QUOTED: unique symbol = Symbol('target line does not declare the quoted setting',);

/**
 Marker returned when the task file declares no target with the asked-for name.
 */
const TARGET_NOT_FOUND: unique symbol = Symbol('task file declares no such target',);

/**
 Splits a Pants BUILD file into the inner lines of each `adhoc_tool` target block.

 @param source - Pants BUILD file text

 @returns each target block's inner lines

 @example
 ```ts
 targetBlocksOf('adhoc_tool(\n    name="x",\n)\n');
 ```
 */
function targetBlocksOf(source: string,): readonly (readonly string[])[] {
  return source.split(TARGET_HEADER,)
    .slice(1,)
    .map(function innerText(part: string,): string {
      /**
       Position where this target block closes.
       */
      const closeAt = part.indexOf(TARGET_CLOSE,);
      return closeAt === (-1) ? part : part.slice(
        0,
        closeAt,
      );
    },)
    .map(function innerLines(inner: string,): readonly string[] {
      return inner.split('\n',);
    },);
}

/**
 Reads one quoted value from a target line that starts with the prefix.

 @param line - trimmed target line

 @param prefix - text before the opening quote, ending with the quote

 @returns the quoted value, or {@link NOT_QUOTED} when the line does not carry the prefix

 @example
 ```ts
 quotedValueOf({ line: 'name="x",', prefix: 'name="' });
 ```
 */
function quotedValueOf({
  line,
  prefix,
}: {
  readonly line: string;
  readonly prefix: string;
}): string | typeof NOT_QUOTED {
  if (!line.startsWith(prefix,))
    return NOT_QUOTED;
  return line.slice(
    prefix.length,
    line.lastIndexOf('"',),
  );
}

/**
 Reads the target block named by `task`.

 @param blocks - all target blocks of the file

 @param task - Pants target name

 @returns the named target's lines, or {@link TARGET_NOT_FOUND} when the file has no such target

 @example
 ```ts
 namedBlockOf({ blocks, task: 'made-up.list' });
 ```
 */
function namedBlockOf({
  blocks,
  task,
}: {
  readonly blocks: readonly (readonly string[])[];
  readonly task: string;
}): readonly string[] | typeof TARGET_NOT_FOUND {
  /**
   Prefix of the target's name line.
   */
  const namePrefix = `${NAME_PREFIX}${task}",`;
  /**
   Target block whose name line matches, or the not-found marker.
   */
  const found = blocks.find(function hasName(block,): boolean {
    return block.some(function isNamed(line,): boolean {
      return line.trim()
        .startsWith(namePrefix,);
    },);
  },);
  return found ?? TARGET_NOT_FOUND;
}

/**
 Reads the argument list of one target block.

 @param targetLines - lines of the target block

 @param task - Pants target name, for a refusal message

 @param taskFile - path of the task file, for a refusal message

 @returns the argument strings in order

 @throws TypeError when the target declares no string argument list

 @example
 ```ts
 argumentsOf({ targetLines: ['    args=["bin/x.ts"],'], task: 'x', taskFile: '/tmp/BUILD' });
 ```
 */
function argumentsOf({
  targetLines,
  task,
  taskFile,
}: {
  readonly targetLines: readonly string[];
  readonly task: string;
  readonly taskFile: string;
}): readonly string[] {
  /**
   Line that sets the target's arguments, absent when the target declares none.
   */
  const argsLine = targetLines.find(function hasArgs(line,): boolean {
    return line.trim()
      .startsWith(ARGS_PREFIX,);
  },);
  if (argsLine === undefined)
    throw new TypeError(`The target ${task} in ${taskFile} has no args setting.`);
  /**
   JSON text of the argument list, without the trailing comma Starlark allows.
   */
  const rawArgs = argsLine.trim()
    .slice(ARGS_PREFIX.length,);
  /**
   Argument text without its trailing comma, when present.
   */
  const json = rawArgs.endsWith(',',)
    ? rawArgs.slice(
      0,
      (-1),
    )
    : rawArgs;
  /**
   Parsed argument list.
   */
  const parsed: unknown = JSON.parse(json,);
  if ((!Array.isArray(parsed,))
    || parsed.some(function isNotString(value,): boolean {
      return (typeof value) !== 'string';
    },))
    throw new TypeError(`The args setting of ${task} in ${taskFile} is not a list of strings.`);
  return parsed as readonly string[];
}

/**
 Reads the runnable of one target block.

 @param targetLines - lines of the target block

 @returns the runnable address

 @throws TypeError when the target declares no runnable

 @example
 ```ts
 runnableOf(['    runnable="//:node",']);
 ```
 */
function runnableOf(targetLines: readonly string[],): string {
  for (const line of targetLines) {
    /**
     Runnable address on this line, when it declares one.
     */
    const runnable = quotedValueOf({
      line: line.trim(),
      prefix: RUNNABLE_PREFIX,
    },);
    if (runnable !== NOT_QUOTED)
      return runnable;
  }
  throw new TypeError('the target has no runnable setting',);
}

/**
 Read the run text of a made-up Pants target.

 @param taskFile - path of the made-up Pants BUILD file

 @param task - Pants target name

 @returns the text the target runs and whether it runs it as TypeScript source

 @throws TypeError when the file has no such target or the target's settings cannot be read

 @example
 ```ts
 await taskSource({ taskFile, task: 'made-up.list' });
 ```
 */
export async function taskSource({
  taskFile,
  task,
}: {
  readonly taskFile: string;
  readonly task: string;
}): Promise<TaskSource> {
  /**
   Every target block the file declares.
   */
  const blocks = targetBlocksOf(await readFile(
    taskFile,
    'utf8',
  ),);
  /**
   Block of the target that was asked for.
   */
  const targetLines = namedBlockOf({
    blocks,
    task,
  },);
  if (targetLines === TARGET_NOT_FOUND)
    throw new TypeError(`The task file ${taskFile} has no target ${task}; check the target name.`);
  /**
   Runnable that starts the target's program.
   */
  const runnable = runnableOf(targetLines,);
  /**
   Argument list the runnable receives.
   */
  const args = argumentsOf({
    targetLines,
    task,
    taskFile,
  },);
  if (runnable === NODE_RUNNABLE) {
    /**
     Arguments the Node target carries: the module type, the evaluate flag and the source.
     */
    const [inlineModuleType, inlineEvaluate, inlineSource,] = args;
    if ((inlineModuleType === INLINE_NODE_MODULE_TYPE)
      && (inlineEvaluate === INLINE_NODE_EVALUATE)
      && ((typeof inlineSource) === 'string'))
      return {
        source: inlineSource,
        inline: true,
      };
    return {
      source: `node ${args.join(' ',)}`,
      inline: false,
    };
  }
  if (runnable === SHELL_RUNNABLE) {
    /**
     Shell flag and command text the target carries.
     */
    const [shellFlag, shellCommand,] = args;
    if ((shellFlag !== SHELL_COMMAND_FLAG) || ((typeof shellCommand) !== 'string'))
      throw new TypeError(`The args setting of ${task} in ${taskFile} is not a shell command.`);
    return {
      source: shellCommand,
      inline: false,
    };
  }
  throw new TypeError(`The target ${task} in ${taskFile} has an unsupported runnable ${runnable}.`);
}
