import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { taskSource } from './golden-task-source.ts';

/**
 Create a disposable directory under the agent scratch parent.

 @returns the disposable directory; declare it with `await using`

 @example
 ```ts
 await using directory = await scratchDirectory();
 ```
 */
async function scratchDirectory(): Promise<AsyncDisposable & { readonly path: string }> {
  const parent = join(
    homedir(),
    'temp',
    'agent',
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  return await mkdtempDisposable(join(
    parent,
    'golden-task-source-',
  ));
}

/**
 Write a made-up task file and return its path.

 @param directory - disposable directory to write in

 @param source - Pants BUILD file text

 @returns path of the written task file

 @example
 ```ts
 const taskFile = await taskFileOf({ directory, source: '' });
 ```
 */
async function taskFileOf({
  directory,
  source,
}: {
  readonly directory: string;
  readonly source: string;
}): Promise<string> {
  /**
   Path of the made-up task file.
   */
  const taskFile = join(
    directory,
    'made-up-tasks.BUILD',
  );
  await writeFile(
    taskFile,
    source,
  );
  return taskFile;
}

/**
 Run `taskSource` on a made-up task file and return what it threw.

 @param taskFile - task file to read

 @param task - target name to look up

 @returns the caught value

 @example
 ```ts
 const caught = await failureOf({ taskFile, task: 'missing' });
 ```
 */
async function failureOf({
  taskFile,
  task,
}: {
  readonly taskFile: string;
  readonly task: string;
}): Promise<unknown> {
  try {
    await taskSource({
      taskFile,
      task,
    });
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: taskSource.name,
  children: [
    it({
      name: 'reads a plain node target as a node command',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file holding one node target.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="made-up.campaign",',
            '    runnable="//:node",',
            '    args=["bin/made-up-campaign-adapter.ts"],',
            ')',
            '',
          ].join('\n',),
        },);
        const parsed = await taskSource({
          taskFile,
          task: 'made-up.campaign',
        },);
        expect(parsed,).toEqual({
          source: 'node bin/made-up-campaign-adapter.ts',
          inline: false,
        },);
      },
    },),
    it({
      name: 'reads an inline TypeScript node target as inline source',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Inline TypeScript source the target carries.
         */
        const inlineSource = 'console.log("inline");\n';
        /**
         Made-up task file holding one inline node target.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="made-up.list",',
            '    runnable="//:node",',
            `    args=["--input-type=module-typescript", "-e", ${JSON.stringify(inlineSource,)}],`,
            ')',
            '',
          ].join('\n',),
        },);
        const parsed = await taskSource({
          taskFile,
          task: 'made-up.list',
        },);
        expect(parsed,).toEqual({
          source: inlineSource,
          inline: true,
        },);
      },
    },),
    it({
      name: 'reads a shell target as a shell command',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file holding one shell target.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="made-up.shell",',
            '    runnable="//:sh",',
            '    args=["-c", "echo made-up"],',
            ')',
            '',
          ].join('\n',),
        },);
        const parsed = await taskSource({
          taskFile,
          task: 'made-up.shell',
        },);
        expect(parsed,).toEqual({
          source: 'echo made-up',
          inline: false,
        },);
      },
    },),
    it({
      name: 'names the target and the task file when the file has no such target',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file holding one different target.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    runnable="//:node",',
            '    args=["echo present"],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'missing',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe(`The task file ${taskFile} has no target missing; check the target name.`,);
      },
    },),
    it({
      name: 'names the target and the task file when the target has no args setting, instead of reading the next target',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file whose first target has no args and whose next one does.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    runnable="//:node",',
            ')',
            '',
            'adhoc_tool(',
            '    name="next",',
            '    runnable="//:node",',
            '    args=["echo next"],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'present',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe(`The target present in ${taskFile} has no args setting.`,);
      },
    },),
    it({
      name: 'refuses an args setting that is not a list of strings',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file whose target carries a non-string argument.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    runnable="//:node",',
            '    args=["echo", 1],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'present',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe(`The args setting of present in ${taskFile} is not a list of strings.`,);
      },
    },),
    it({
      name: 'refuses a shell target whose arguments are not a shell command',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file whose shell target misses `-c`.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    runnable="//:sh",',
            '    args=["echo made-up"],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'present',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe(`The args setting of present in ${taskFile} is not a shell command.`,);
      },
    },),
    it({
      name: 'refuses a target whose runnable is not one this golden harness runs',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file whose target names another runnable.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    runnable="//:rm",',
            '    args=["-rf", "dist"],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'present',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe(`The target present in ${taskFile} has an unsupported runnable //:rm.`,);
      },
    },),
    it({
      name: 'refuses a target that declares no runnable',
      fn: async () => {
        await using directory = await scratchDirectory();
        /**
         Made-up task file whose target has args but no runnable.
         */
        const taskFile = await taskFileOf({
          directory: directory.path,
          source: [
            'adhoc_tool(',
            '    name="present",',
            '    args=["echo present"],',
            ')',
            '',
          ].join('\n',),
        },);
        const caught = await failureOf({
          taskFile,
          task: 'present',
        },);
        expect(caught,).toBeInstanceOf(TypeError,);
        expect((caught as Error).message,).toBe('the target has no runnable setting',);
      },
    },),
  ],
});
