/**
 The uses of one crate by another, as the crate split's round 5 counts them: the `crate::` paths one file writes, the module
 each path names, and the direction the plan's dependency order forbids.

 The plan's own criterion is that a library file uses no program file and that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"), so a use of a library the order puts *above* the file's own
 is a dependency the plan lets a library have, and one the order puts *below* is the direction a loop is made of.
 */
import {
  PROGRAM_CRATE,
  TEST_FOLDERS_LIBRARY,
} from './the-crate-split-rounds-left-reading.ts';

/**
 The plan's dependency order over the crates of the split, the library lifted first standing first.

 The order is the one the plan's section "Next" gives for step 10's lifts; the program stands last because every library
 stands under it.
 */
export const DEPENDENCY_ORDER: readonly string[] = [
  TEST_FOLDERS_LIBRARY,
  'text-time-and-log-line-formats',
  'dependent-version-bump-check',
  'talking-to-the-systemd-user-manager',
  'parallel-work-within-a-budget',
  'safe-file-saving',
  'starting-and-watching-programs',
  'linux-file-and-disk-calls',
  'fix-packages-after-copying-a-folder',
  PROGRAM_CRATE,
];

/**
 The spelling of a path from the crate root, which this crate's own modules are named through.
 */
const AT_THE_CRATE_ROOT = 'crate::';

/**
 The segments of every `crate::` path one text writes, each in the order the text names them.

 @param text - one source file's text

 @returns one array of segments per `crate::` path

 @example
 ```ts
 const paths = cratePathsIn({ text: 'use crate::foundation::private_storage::rename_noreplace;' });
 ```
 */
export function cratePathsIn({ text, }: {
  readonly text: string;
},): readonly (readonly string[])[] {
  /**
   The paths found so far.
   */
  const paths: (readonly string[])[] = [];
  /**
   Where the next `crate::` stands, and `-1` once none stands further on.
   */
  const found = { at: text.indexOf(AT_THE_CRATE_ROOT,), };
  while (found.at !== (-1)) {
    /**
     Where the path after `crate::` begins.
     */
    const from = found.at + AT_THE_CRATE_ROOT.length;
    /**
     How far the path runs.
     */
    const run = { end: from, };
    while (run.end < text.length) {
      /**
       The character at this place in the path.
       */
      const at = text.charAt(run.end,);
      /**
       Whether the character may stand in a path of names.
       */
      const inPath = (at === ':') || (at === '_')
        || ((at >= 'a') && (at <= 'z'))
        || ((at >= 'A') && (at <= 'Z'))
        || ((at >= '0') && (at <= '9'));
      if (!inPath)
        break;
      run.end += 1;
    }
    paths.push(text.slice(
      from,
      run.end,
    )
      .split(':',)
      .filter(function isName(segment) {
        return segment !== '';
      },),);
    found.at = text.indexOf(
      AT_THE_CRATE_ROOT,
      run.end,
    );
  }
  return paths;
}

/**
 The `crate::` path one line of a finding names, which a reader can search the file for.

 @param segments - the path's segments, in the order the text names them

 @returns the path as the file wrote it

 @example
 ```ts
 const written = cratePath({ segments: ['foundation', 'private_storage'] });
 ```
 */
export function cratePath({ segments, }: {
  readonly segments: readonly string[];
},): string {
  return `${AT_THE_CRATE_ROOT}${segments.join('::',)}`;
}

/**
 The module one `crate::` path names: the first segment of it the plan places.

 `crate::foundation::private_storage` names the module `private_storage` in the folder `foundation`, and `crate::lock` names
 the folder's own module, so a path is read segment by segment and the first one the data knows is the module.

 @param segments - the path's segments, in the order the text names them

 @param moduleCrates - each module the plan places, by its crate

 @returns the module's name, and nothing when no segment is a module the plan places

 @example
 ```ts
 const module = moduleNamedBy({ segments: ['foundation', 'private_storage'], moduleCrates });
 ```
 */
export function moduleNamedBy({
  segments,
  moduleCrates,
}: {
  readonly segments: readonly string[];
  readonly moduleCrates: ReadonlyMap<string, string>;
},): { readonly module?: string } {
  /**
   The first segment the plan places, which is the module the path names.
   */
  const module = segments.find(function placed(segment) {
    return moduleCrates.has(segment,);
  },);
  return module === undefined ? {} : { module, };
}

/**
 Whether the order puts the named library above the file's own, which the plan lets a library use.

 @param order - the plan's dependency order over the crates

 @param user - the crate the using file stands in

 @param named - the crate the named file stands in

 @returns true when the named library stands before the user's in the order

 @example
 ```ts
 const above = isAbove({ order: DEPENDENCY_ORDER, user: 'starting-and-watching-programs', named: 'safe-file-saving' });
 ```
 */
export function isAbove({
  order,
  user,
  named,
}: {
  readonly order: readonly string[];
  readonly user: string;
  readonly named: string;
},): boolean {
  /**
   The user's place in the order, and the named crate's.
   */
  const places = {
    user: order.indexOf(user,),
    named: order.indexOf(named,),
  };
  if ((places.user === (-1)) || (places.named === (-1)))
    return false;
  return places.named < places.user;
}
