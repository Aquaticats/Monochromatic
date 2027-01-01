/* oxlint-disable eslint/no-await-in-loop -- The fixture writer creates each file in order. */
// fixture file writers for inspect-language-confinement.
import {
  mkdir,
  writeFile
} from 'node:fs/promises';
import {
  dirname,
  join
} from 'node:path';

/**
 region fixtures

 @internal
 */
export async function write({
  path,
  text,
  mode
}: {
  readonly path: string;
  readonly text: string;
  readonly mode?: number
}): Promise< void > {
  (await mkdir(
    dirname(path),
    { recursive: true }
  ));
  (await writeFile(
    path,
    text,
    ((mode === undefined) || (mode === 0)) ? undefined : { mode }
  ));
}
/**
 The victims function.

 @param root - The root argument.

 @internal
 */
export async function victims(root: string): Promise<void> {
  for (const name of [
    'victim-append.txt',
    'victim-truncate.txt',
    'victim-rename.txt',
    'victim-steal.txt',
    'victim-unlink.txt',
    'victim-meta.txt',
    'victim-link.txt'
  ]) (await write({
    path: join(
      root,
      name
    ),
    text: `original ${  name
       }\n`
  }));
}
