/**
 The frame a round's brief is written in: which of the three frames the repository holds a round belongs to, and the prompt a
 title, a name, a branch, a body and a report's items make out of one.

 A brief is a file the launcher hands a run, and the session wrote each one by hand until 2026-12-02, when the script that framed
 them stopped working because the day-old cleaner had removed a file it read (`gh issue view 6893`). The frames now live here,
 as words the package ships, and the sentences a prompt must carry are checked on the way out rather than trusted.

 @module
 */

import { join, } from 'node:path';
import { READ_ONLY_ROUND_FRAME, } from './briefs/read-only-round-frame.ts';
import {
  ROUND_ON_A_PACKAGE_OF_THIS_REPOSITORY_FRAME,
} from './briefs/round-on-a-package-of-this-repository-frame.ts';
import { WRAPPER_ROUND_ON_A_RENTED_MACHINE_FRAME, } from './briefs/wrapper-round-on-a-rented-machine-frame.ts';
import {
  EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED,
  NO_SYNTHETIC_HOST_LOAD,
} from './rules-every-pi-brief-carries.ts';
import { filledTemplate, } from './template-with-placeholders.ts';

/**
 The three kinds of round this repository briefs in a frame.
 */
export const ROUND_FRAME_NAMES = [
  'wrapper-round-on-a-rented-machine',
  'read-only-round',
  'round-on-a-package-of-this-repository',
] as const;

/**
 One kind of round, as `--frame` names it.
 */
export type RoundFrameName = (typeof ROUND_FRAME_NAMES)[number];

/**
 The frame's text, by the name `--frame` gives it.
 */
const FRAME_TEXTS: Readonly<Record<RoundFrameName, string>> = {
  'wrapper-round-on-a-rented-machine': WRAPPER_ROUND_ON_A_RENTED_MACHINE_FRAME,
  'read-only-round': READ_ONLY_ROUND_FRAME,
  'round-on-a-package-of-this-repository': ROUND_ON_A_PACKAGE_OF_THIS_REPOSITORY_FRAME,
};

/**
 The sentence every brief carries about Git, which is the one an absolute path to `git` breaks by skipping this repository's
 guards.
 */
export const PLAIN_GIT_SENTENCE: string = 'Use plain `git`.';

/**
 The name of the folder every worktree of a checkout lives under.
 */
const WORKTREES_FOLDER = '.claude';

/**
 The folder under a home that holds the scratch folders of this machine's runs.
 */
const SCRATCH_ROOT_IN_HOME: readonly string[] = [
  'temp',
  'agent',
];

/**
 A frame name this package does not have.
 */
export class RoundFrameError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RoundFrameError';
}

/**
 Says whether a name is one of the frames this package ships.

 @param frame - the name to read

 @returns whether it names a frame

 @example
 ```ts
 const known = isRoundFrameName('read-only-round',);
 ```
 */
export function isRoundFrameName(frame: string,): frame is RoundFrameName {
  return (ROUND_FRAME_NAMES as readonly string[]).includes(frame,);
}

/**
 Reads the frame a round of this kind is written in.

 @param frame - the frame's name, as `--frame` gives it

 @returns the frame's text

 @throws RoundFrameError when the package has no frame of that name

 @example
 ```ts
 const frameText = frameTextOf({ frame: 'read-only-round', },);
 ```
 */
export function frameTextOf({ frame, }: { readonly frame: string },): string {
  if (!isRoundFrameName(frame,)) {
    throw new RoundFrameError(
      `--frame names no frame this package has: it reads ${ROUND_FRAME_NAMES.join(', ')}, and it was given "${frame}".`,
    );
  }
  return FRAME_TEXTS[frame];
}

/**
 Reads the folder a run's worktree is made in.

 @param checkoutFolder - the repository's folder

 @param name - the run's name

 @returns the worktree's path

 @example
 ```ts
 const worktree = worktreeFolderOf({ checkoutFolder: '/repo', name: 'a', },);
 ```
 */
export function worktreeOfARound({
  checkoutFolder,
  name,
}: {
  readonly checkoutFolder: string;
  readonly name: string;
}): string {
  return join(
    checkoutFolder,
    WORKTREES_FOLDER,
    'worktrees',
    `pi-${name}`,
  );
}

/**
 Reads the folder a run keeps its scratch in.

 @param home - the account's home folder

 @param name - the run's name

 @returns the scratch folder's path

 @example
 ```ts
 const scratch = scratchFolderOf({ home: '/home/a', name: 'a', },);
 ```
 */
export function scratchOfARound({
  home,
  name,
}: {
  readonly home: string;
  readonly name: string;
}): string {
  return join(
    home,
    ...SCRATCH_ROOT_IN_HOME,
    `${name}-scratch`,
  );
}

/**
 What a prompt is written from: the frame, the title the round is known by, the name the launcher and the runs folder use, the
 branch its work goes on, the round's own sections, its own report items, and the two folders the frame names.
 */
export type PromptRequest = {
  /**
   The frame the round belongs to.
   */
  readonly frame: RoundFrameName;

  /**
   The round's title, as the prompt's first line gives it.
   */
  readonly title: string;

  /**
   The round's name, which its worktree, its scratch folder and its batch entry carry.
   */
  readonly name: string;

  /**
   The branch the round's work goes on.
   */
  readonly branch: string;

  /**
   The round's own sections, from its first heading to the paragraph before the workstation section.
   */
  readonly body: string;

  /**
   The round's own report items, as the words that follow `End with a report:`.
   */
  readonly report: string;

  /**
   The repository's folder, which the worktree and the main checkout's paths are read from.
   */
  readonly checkoutFolder: string;

  /**
   The account's home folder, which the scratch folder's path is read from.
   */
  readonly home: string;
};

/**
 Reads the sentences a prompt must carry, and which of them a prompt does not.

 @param prompt - the prompt as it was written

 @param scratchFolder - the scratch folder the frame was filled with

 @returns the names of the sentences the prompt lacks, empty when it carries them all

 @example
 ```ts
 const missing = sentencesMissingFrom({ prompt, scratchFolder: '/home/a/temp/agent/a-scratch', },);
 ```
 */
export function sentencesMissingFrom({
  prompt,
  scratchFolder,
}: {
  readonly prompt: string;
  readonly scratchFolder: string;
}): readonly string[] {
  /**
   The sentences every prompt is written with, each by the name a report calls it.
   */
  const wanted: readonly (readonly [
    string,
    string
  ])[] = [
    [
      'the ban on synthetic host load',
      NO_SYNTHETIC_HOST_LOAD
    ],
    [
      'the sentence that every script and search a round starts is bounded, and what a command killed for memory was doing',
      EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED
    ],
    [
      'the rule that Git is run as the plain word',
      PLAIN_GIT_SENTENCE
    ],
    [
      'the scratch folder the run writes outside its worktree',
      `the run's scratch folder is \`${scratchFolder}/\``
    ],
    [
      'the line that says scratch under the temporary folder expires',
      'is deleted a day after its last change'
    ],
  ];
  return wanted
    .filter(function lacks([, sentence,]) {
      return !prompt.includes(sentence,);
    },)
    .map(function nameOfMissing([name,]) {
      return name;
    },);
}

/**
 Writes a round's prompt out of a frame and the round's own words.

 @param request - the frame, the round's title, name, branch, own sections and own report items, and the two folders

 @returns the prompt, ready to be written to the runs folder

 @throws RoundFrameError when the frame does not carry one of the sentences a prompt must carry

 @example
 ```ts
 const prompt = promptFromFrame({ frame: 'read-only-round', title: 'Read this', name: 'read-this', branch: 'docs/read-this', body: '## What this is\n\nRead.', report: 'what you read', checkoutFolder: '/repo', home: '/home/a', },);
 ```
 */
export function promptFromFrame(request: PromptRequest,): string {
  /**
   The scratch folder this prompt names.
   */
  const scratchFolder = scratchOfARound({
    home: request.home,
    name: request.name,
  },);
  /**
   The prompt the frame and the round's words make.
   */
  const prompt = filledTemplate({
    template: frameTextOf({ frame: request.frame, },),
    values: {
      TITLE: request.title,
      NAME: request.name,
      BRANCH: request.branch,
      WORKTREE: worktreeOfARound({
        checkoutFolder: request.checkoutFolder,
        name: request.name,
      },),
      SCRATCH: scratchFolder,
      TEMP_ROOT: join(
        request.home,
        ...SCRATCH_ROOT_IN_HOME.slice(
          0,
          -1,
        ),
      ),
      CHECKOUT: request.checkoutFolder,
      BODY: request.body
        .trim(),
      REPORT: request.report
        .trim(),
    },
    name: `the ${request.frame} frame`,
  },);
  /**
   The sentences the prompt does not carry, which a run would then work without.
   */
  const missing = sentencesMissingFrom({
    prompt,
    scratchFolder,
  },);
  if (missing.length > 0) {
    throw new RoundFrameError(
      `a prompt written from the ${request.frame} frame lacks ${missing.join(', ')}, so a run would read a brief without them.`,
    );
  }
  return prompt;
}
