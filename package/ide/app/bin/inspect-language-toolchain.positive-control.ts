// Positive control for inspect-language-toolchain.
import { write } from './inspect-language-toolchain.fixture-writers.ts';
import {
  cp,
  rm
} from 'node:fs/promises';
import { join } from 'node:path';
import { pathExists } from './async-file-system.ts';
import {
  base,
  broken,
  hung,
  outside,
  uninstalled,
  withToolchain
} from './inspect-language-toolchain.fixtures-and-toolchains.ts';
import {
  difference,
  report,
  snapshot
} from './inspect-language-toolchain.snapshots-and-results.ts';

/**
 Prove the tree comparison sees a created file and leaves no scratch note behind.

 @internal
 */
export async function runPositiveControl(): Promise<void> {
  /**
   The disposable control project directory.
   */
  const control = join(
    base,
    'control-project'
  );
  (await cp(
    withToolchain,
    control,
    { recursive: true }
  ));
  /**
   The control project tree before writing the note.
   */
  const controlBefore = await snapshot(control);
  (await write({
    root: control,
    relative: 'scratch-note.txt',
    text: '# written by the control\n'
  }));
  /**
   The difference the control write produced.
   */
  const controlTree = difference({
    before: controlBefore,
    after: await snapshot(control)
  });
  report({
    name: 'control: the tree comparison sees a created file',
    passed: controlTree.added
      .includes('scratch-note.txt')
  });
  (await rm(
    control,
    {
      recursive: true,
      force: true
    }
  ));
  report({
    name: 'no scratch note exists in any project',
    passed: (await Promise.all([
      withToolchain,
      broken,
      hung,
      uninstalled,
      outside
    ].map(async function noScratchNote(root) { return !(await pathExists(join(
      root,
      'scratch-note.txt'
    ))); }))).every(function allClean(clean) { return clean; })
  });
}
