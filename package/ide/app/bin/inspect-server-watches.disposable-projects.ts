/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// disposable projects for inspect-server-watches.
import {
  join,
  resolve
} from 'node:path';
import { execFileProcess } from './async-child-process.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import { homedir } from 'node:os';
import {
  chmod,
  mkdir,
  mkdtemp,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The mode of the private agent scratch root.
 */
const PRIVATE_AGENT_SCRATCH_MODE = 0o700;
/**
 The VALUE_3_000 value used by this script.
 */
export const VALUE_3_000 = 3_000;
/**
 The VALUE_4 value used by this script.
 */
export const VALUE_4 = 4;
/**
 The VALUE_256 value used by this script.
 */
const VALUE_256 = 256;
/**
 The VALUE_40 value used by this script.
 */
export const VALUE_40 = 40;
/**
 The VALUE_3 value used by this script.
 */
export const VALUE_3 = 3;
/**
 The VALUE_25 value used by this script.
 */
export const VALUE_25 = 25;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_500 value used by this script.
 */
export const VALUE_500 = 500;

/**
 The binary value.
 */
export const binary: string = resolve('target/debug/ide-language-inspect');
/**
 The store value.
 */
const store = join(
  (await execFileProcess({
    program: 'pnpm',
    args: [
      'store',
      'path'
    ],
    options: { encoding: 'utf8' }
  }))
    .trim(),
  'links'
);
/**
 The tsrs value.
 */
export const typescript: {
  readonly compiler: string;
  readonly platformBinary: string
} = await typescriptInStore({ store });
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: PRIVATE_AGENT_SCRATCH_MODE,
  },
);
await chmod(
  privateRoot,
  PRIVATE_AGENT_SCRATCH_MODE,
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The base value.
 */
export const base: string = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-server-watches-'
  ))),
));
/**
 The results value.
 */
export const results: string = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`SERVER_WATCHES_ARTIFACT=${  base}`);
/**
 Production cases wait for the servers to register watchers and for the baseline diagnostics before this
 pause, so it only has to cover the scan and the watches; an older build's rust-analyzer adds its own
 watches only after loading and building compile-time dependencies, which took up to 60 s on a loaded host.
 */
export const sampleSeconds: number = Number(process.env
  .SERVER_WATCH_SECONDS
  ?? '20');
/**
 An older build's cases only open, wait, and close; its rust-analyzer needs the long wait to add its watches.
 */
export const beforeSeconds: number = Number(process.env
  .SERVER_WATCH_BEFORE_SECONDS
  ?? '150');

/**
 The write function.

 @internal
 */
export async function write({
  root,
  relative,
  text
}: {
  readonly root: string;
  readonly relative: string;
  readonly text: string
}): Promise< void > {
  /**
   The target value.
   */
  const target = join(
    root,
    relative
  );
  (await mkdir(
    join(
      target,
      '..'
    ),
    { recursive: true }
  ));
  (await writeFile(
    target,
    text
  ));
}
/**
 The directory counter for fixture trees.
 */
const directoryCount = { value: 0 };
/**
 Record one more directory in a fixture tree.

 @internal
 */
export function incrementDirectoryCount(): void {
  directoryCount.value += 1;
}
/**
 The folder function.

 @internal
 */
export async function folder({
  root,
  relative
}: {
  readonly root: string;
  readonly relative: string
}): Promise< void > {
  (await mkdir(
    join(
      root,
      relative
    ),
    { recursive: true }
  ));
  directoryCount.value += 1;
}
/**
 Directories that should not affect results: a build tree and a git directory of realistic shape.
 
@param root - The root argument.

 @internal
 */
export async function filler(root: string): Promise<void> {
  for (let index = 0; index < VALUE_3_000; index++) (await folder({
    root,
    relative: `target/debug/build/dep-${
       String(index)
         .padStart(
        VALUE_4,
        '0'
        )
       }/out`
  }));
  for (let index = 0; index < VALUE_256; index++) (await folder({
    root,
    relative: `.git/objects/${
       index.toString(16)
         .padStart(
        2,
        '0'
        )}`
  }));
  (await folder({
    root,
    relative: '.git/refs/heads'
  }));
}
