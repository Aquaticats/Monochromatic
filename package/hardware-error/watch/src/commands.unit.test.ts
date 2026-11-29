import {
  commandPath,
  runCommand,
} from './commands.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

await describe({
  name: commandPath.name,
  children: [
    it({
      name: 'finds a command on the search path it is given, and answers absence for a name no folder holds',
      fn: async function finds() {
        expect(await commandPath({ name: 'true', searchPath: '/usr/bin:/bin', },),).toEqual({
          found: true,
          value: '/usr/bin/true',
        },);
        expect(await commandPath({ name: 'no-such-command-here', searchPath: '/usr/bin:/bin', },),).toEqual({
          found: false,
        },);
      },
    },),
  ],
},);

await describe({
  name: runCommand.name,
  children: [
    it({
      name: 'runs the words as one command with no shell between them, and hands back its output',
      fn: async function runs() {
        const result = await runCommand({
          words: ['/bin/echo', 'one word', ''],
          signal: new AbortController().signal,
        },);
        expect(result.ok,).toBe(true,);
        expect(result.text.trim(),).toBe('one word',);
      },
    },),
    it({
      name: 'keeps the output of a command that fails, because a failing tool still says why',
      fn: async function keeps() {
        const result = await runCommand({
          words: ['/bin/sh', '-c', 'echo broken >&2; exit 3'],
          signal: new AbortController().signal,
        },);
        expect(result.ok,).toBe(false,);
        expect(result.text,).toContain('broken',);
      },
    },),
  ],
},);
