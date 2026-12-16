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
    { recursive: true },
  );
  return await mkdtempDisposable(join(
    parent,
    'golden-task-source-',
  ));
}

/**
 Run `taskSource` on a mise file and return what it threw.

 @param miseFile - mise file to read

 @param task - task name to look up

 @returns the caught value

 @example
 ```ts
 const caught = await failureOf({ miseFile, task: 'missing' });
 ```
 */
async function failureOf({
  miseFile,
  task,
}: {
  readonly miseFile: string;
  readonly task: string;
}): Promise<unknown> {
  try {
    await taskSource({
      miseFile,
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
      name: 'names the task and the mise file when the file has no such task',
      fn: async () => {
        await using directory = await scratchDirectory();
        const miseFile = join(directory.path, 'mise.toml');
        await writeFile(
          miseFile,
          '[tasks."present"]\nrun = \'echo present\'\n',
        );
        const caught = await failureOf({
          miseFile,
          task: 'missing',
        });
        expect(caught).toBeInstanceOf(TypeError);
        expect((caught as Error).message).toBe(`The mise file ${miseFile} has no task missing; check the task name.`);
      },
    }),
    it({
      name: 'names the task and the mise file when the task has no run setting, instead of reading the next task',
      fn: async () => {
        await using directory = await scratchDirectory();
        const miseFile = join(directory.path, 'mise.toml');
        await writeFile(
          miseFile,
          '[tasks."present"]\ndescription = "no run here"\n\n[tasks."next"]\nrun = \'echo next\'\n',
        );
        const caught = await failureOf({
          miseFile,
          task: 'present',
        });
        expect(caught).toBeInstanceOf(TypeError);
        expect((caught as Error).message).toBe(`The task present in ${miseFile} has no run setting.`);
      },
    }),
  ],
});
