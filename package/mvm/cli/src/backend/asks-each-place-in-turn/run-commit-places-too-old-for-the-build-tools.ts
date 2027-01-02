/**
 Places whose system is older than the repository's build tools ask for, left out
 of a `run-commit` that needs those tools.

 Beam's default sandbox runs Ubuntu 22.04 with glibc 2.35, and the locked `cargo`
 asks for the versions 2.38 and 2.39 of it. A build that reaches a Rust crate
 ended there with exit 1 on 2026-12-25, which reads like a failure of the commit
 (`doc/what-a-beam-container-run-commit-starts-from.md`). A task of the repository
 can reach one through what it depends on, so every job that gets the pinned tools
 is kept away.

 @module
 */

import { runCommitNeedsOf, } from '../run-commit/run-commit-work-needs.ts';
import type { ImageExclusions, } from './image-exclusions.ts';

//region Places left out

/**
 Why a job that needs the build tools gets no Beam container.
 */
const BEAM_CONTAINER_TOO_OLD = 'Beam\'s container was left out, because this job needs the repository\'s build tools and that container runs Ubuntu 22.04, whose glibc is older than they ask for; Beam\'s virtual machine costs the same and is offered';

/**
 The places that cannot run the repository's build tools, when the command needs
 them.

 @param addedNeeds - things named by `--needs`, each a known name or a package folder

 @param root - any folder inside the worktree

 @param words - the command line words after `--`

 @returns each place left out with why, empty when the command needs no build tool

 @example
 ```ts
 await placesTooOldForTheBuildTools({ root: process.cwd(), words: ['pants', 'export-codegen', '//package/a/b:build'] });
 ```
 */
export async function placesTooOldForTheBuildTools({
  addedNeeds,
  root,
  words,
}: {
  readonly addedNeeds?: readonly string[];
  readonly root: string;
  readonly words: readonly string[];
},): Promise<ImageExclusions> {
  /**
   What the command needs prepared.
   */
  const { needsToolchain, } = await runCommitNeedsOf({
    ...(addedNeeds === undefined ? {} : { addedNeeds, }),
    root,
    words,
  },);
  return new Map(needsToolchain
    ? [[
      'beam-container',
      BEAM_CONTAINER_TOO_OLD,
    ],]
    : [],);
}

//endregion Places left out
