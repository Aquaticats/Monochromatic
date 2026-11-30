import {
  mkdtempDisposable,
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { writeJsonAtomic, } from './state-files.ts';

/**
 How many writes of one file a case starts in the same turn.
 The watcher has two loops that write the heartbeat, which is the least that can overlap;
 more of them make the overlap happen on every run instead of only when the machine is slow.
 */
const WRITERS_AT_ONCE = 16;

/**
 The values the writers write, one each, so the test can tell whose write the file ended with.
 */
const VALUES: readonly { readonly writer: number; }[] = Array.from(
  { length: WRITERS_AT_ONCE, },
  function valueOf(_unused, writer,) {
    return { writer, };
  },
);

/**
 Starts every writer on one file in the same turn and waits for all of them.

 @param path - file every writer writes
 */
async function writeAllAtOnce(path: string,): Promise<void> {
  await Promise.all(VALUES.map(async function writeOne(value,) {
    await writeJsonAtomic({
      path,
      value,
    },);
  },),);
}

await describe({
  name: writeJsonAtomic.name,
  children: [
    it({
      name: 'lets every write of one file finish when they overlap, and leaves one writer\'s value whole',
      fn: async function overlapping() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'state-files-overlap-',),);
        const path = join(folder.path, 'heartbeat.json',);
        await writeAllAtOnce(path,);
        const written: unknown = JSON.parse(await readFile(path, 'utf8',),);
        expect(VALUES,).toContainEqual(written,);
      },
    },),
    it({
      name: 'leaves no temporary file beside the target once overlapping writes have finished',
      fn: async function noLeftover() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'state-files-leftover-',),);
        const path = join(folder.path, 'heartbeat.json',);
        await writeAllAtOnce(path,);
        expect(await readdir(folder.path,),).toEqual([basename(path,),],);
      },
    },),
  ],
},);
