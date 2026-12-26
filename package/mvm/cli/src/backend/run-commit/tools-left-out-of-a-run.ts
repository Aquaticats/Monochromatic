/**
 The sentence a `run-commit` says when its machine gets none of the
 repository's pinned tools, because the command line names none of them.

 The needs are read from the words of the command. A command that hides its
 programs, such as an encoded script piped into a shell, then ends with status
 127 on every step, which reads like a red test.

 @module
 */

import type { RunCommitNeeds, } from './run-commit-work-needs.ts';

/**
 Lines that say which tools the machine is left without, and how to have them.

 @param needs - what the words of the command asked the preparation for

 @returns one line when the repository pins tools and the command names none, else no line

 @example
 ```ts
 linesOfToolsLeftOut({ needsAndroidSdk: false, needsCCompiler: false, needsToolchain: false, needsWorkspace: false });
 // [], because no repository with pinned tools was found
 ```
 */
export function linesOfToolsLeftOut(needs: RunCommitNeeds,): readonly string[] {
  if ((needs.lockRoot === undefined) || needs.needsToolchain)
    return [];
  return [
    'the command names no package of this repository and none of its pinned tools (such as cargo, node or pants), so this run installs none of them and the machine has only what its image brings. A command hidden in an encoded script is not seen: when it needs a tool, name that tool in the command line too, as in `command -v cargo; ...`',
  ];
}
