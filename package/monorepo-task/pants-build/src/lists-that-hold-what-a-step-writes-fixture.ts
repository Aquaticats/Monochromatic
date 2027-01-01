/**
 Finds every `files` list that hands Pants a file a build step writes. Test support of the suite beside it.

 Pants reads listed files while build steps run, so such a file can change or vanish under it and end the command
 (`doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md`). A list no task names is
 never read: the root `BUILD` keeps some as a record of what a test reads for the push checks.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { listHolds, } from './what-a-step-writes-fixture.ts';
import type { Checkout, } from './what-each-pants-target-writes-and-runs-fixture.ts';

//region Folders Pants does not see

/**
 Start of the setting that names what Pants does not see.
 */
const IGNORE_SETTING = 'pants_ignore = [';

/**
 Names of the folders that `pants.toml` hides wherever they stand: its entries without a wildcard or a path. Those for a
 folder a build makes have no `/` at their end, and `pants.toml` says why.

 @param root - checkout's folder

 @returns the names, none for a checkout without the setting

 @example
 ```ts
 await foldersHiddenFromPants(process.cwd(),); // has 'dist'
 ```
 */
export async function foldersHiddenFromPants(root: string,): Promise<ReadonlySet<string>> {
  /**
   The settings, or nothing for a checkout that has none.
   */
  const [settings,] = await Promise.allSettled([readFile(
    join(
      root,
      'pants.toml',
    ),
    'utf8',
  ),]);
  if (settings.status === 'rejected') return new Set();
  /**
   The settings' text.
   */
  const text = settings.value;
  /**
   Position of the setting.
   */
  const at = text.indexOf(IGNORE_SETTING,);
  if (at === (-1)) return new Set();
  /**
   Text of the bracketed list.
   */
  const list = text.slice(
    at + IGNORE_SETTING.length,
    text.indexOf(
      '\n',
      at,
    ),
  );
  return new Set(list.split('"',)
    .filter(function isQuoted(
      _part,
      index,
    ) {
      return (index % 2) === 1;
    },)
    .map(function withoutTheSlash(entry,) {
      return entry.endsWith('/',) ? entry.slice(
        0,
        -1,
      ) : entry;
    },)
    .filter(function isPlainFolder(entry,) {
      return (!entry.includes('/',))
        && (!entry.includes('*',))
        && (!entry.startsWith('!',));
    },),);
}

/**
 Whether a path lies in a folder Pants does not see.

 @param path - repository-relative path or glob

 @param hidden - names of {@link foldersHiddenFromPants}

 @returns whether one of its folders is hidden

 @example
 ```ts
 isHiddenFromPants({ path: 'package/a/b/dist/x.mjs', hidden: new Set(['dist']), }); // true
 ```
 */
export function isHiddenFromPants({
  path,
  hidden,
}: {
  readonly path: string;
  readonly hidden: ReadonlySet<string>;
},): boolean {
  return path.split('/',)
    .slice(
    0,
    -1,
    )
    .some(function isHidden(folder,) {
      return hidden.has(folder,);
    },);
}

//endregion Folders Pants does not see

//region Lists that hold a written file

/**
 A glob some step writes, with that step.
 */
type WrittenByStep = {
  readonly written: string;
  readonly step: string;
};

/**
 Every list some task names that holds a file a build step writes where Pants can see it.

 @param checkout - the checkout

 @param hidden - names of {@link foldersHiddenFromPants}

 @returns one sentence for each list and written glob

 @example
 ```ts
 listsHoldingWhatAStepWrites({ checkout, hidden: new Set(['dist']), }); // []
 ```
 */
export function listsHoldingWhatAStepWrites({
  checkout,
  hidden,
}: {
  readonly checkout: Checkout;
  readonly hidden: ReadonlySet<string>;
},): readonly string[] {
  /**
   Written globs met so far.
   */
  const met = new Set<string>();
  /**
   Each written glob Pants can see with the first step that writes it.
   */
  const visible: WrittenByStep[] = [];
  for (const [step, globs,] of checkout.written) {
    for (const written of globs) {
      if (met.has(written,) || isHiddenFromPants({
        path: written,
        hidden,
      },))
        continue;
      met.add(written,);
      visible.push({
        written,
        step,
      },);
    }
  }
  /**
   Addresses of the lists some task names.
   */
  const named = new Set([...checkout.targets
    .values(),].flatMap(function dependenciesOf(target,) {
      return target.dependencies;
    },),);
  return [...checkout.targets
    .values(),]
    .filter(function isNamedList(target,) {
      return (target.kind === 'files') && named.has(target.address,);
    },)
    .flatMap(function findingsOf(list,) {
      return visible
        .filter(function isHeld({ written, }: WrittenByStep,) {
          return listHolds({
            list,
            written,
          },);
        },)
        .map(function sentence({
          written,
          step,
        }: WrittenByStep,) {
          return `the list ${list.address} holds ${written}, which ${step} writes`;
        },);
    },);
}

//endregion Lists that hold a written file
