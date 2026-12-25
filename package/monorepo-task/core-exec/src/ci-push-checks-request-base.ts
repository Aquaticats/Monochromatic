/**
 The commit a pull request or a merge group is compared with, and the history the comparison needs.

 For a merge group GitHub names it in the event payload, the file `GITHUB_EVENT_PATH` points at, as
 `merge_group.base_sha`. For a pull request the commit under test is GitHub's test merge, and the base is that merge's
 first parent: `pull_request.base.sha` names where the base stood when the event happened, which the merge can be past, so
 comparing with it takes in commits the request did not make. The merge is told by its second parent being
 `pull_request.head.sha`; a commit under test that is no such merge is compared with `pull_request.base.sha`.

 The checkout holds neither the base's history nor the parents of the commit under test: `actions/checkout` takes one
 commit. So this module fetches the base by its identifier, then deepens the commit under test back to the base's own date
 less a day. That makes the merge base readable, both for the plan and for the forbidden-strings scan, which compares a
 request with `origin/main...HEAD`: on a one-commit checkout that comparison ends "no merge base".

 With no base, or one that cannot be fetched, every check reads the whole tree and the run's log says why.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  commitOf,
  committedAtOf,
  isShallowRepository,
} from './ci-push-checks-git.ts';
import { HISTORY_MARGIN_MILLISECONDS, } from './ci-push-checks-history.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

//region The words a base is read with

/**
 The remote both the workflow's fetch and this module's fetches read.
 */
const REMOTE = 'origin';

/**
 A full commit identifier of either hash Git writes, which is the only text ever handed to `git fetch`.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one anchored class repeated a fixed number of times, with no backtracking.
const COMMIT_IDENTIFIER = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/u;

/**
 How many characters of a commit the log line names.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 How many parents GitHub's test merge of a pull request has: the base, then the request's head.
 */
const TEST_MERGE_PARENT_COUNT = 2;

//endregion The words a base is read with

//region Naming the base

/**
 Whether a parsed value is an object whose fields can be read.

 @param value - a parsed value of the payload

 @returns whether it is an object

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 One field of a parsed value.

 @param value - a parsed value of the payload

 @param name - the field's name

 @returns the field, or an empty string when the value holds none

 @example
 ```ts
 fieldOf({ value: { sha: 'a' }, name: 'sha' }); // 'a'
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return isRecord(value,) ? value[name] ?? '' : '';
}

/**
 What one event payload names: the base, and for a pull request the head that was merged into it.

 @param eventPath - the file the runner wrote the payload to, or an empty string when the runner names none

 @returns the named base and head, each an empty string when the payload names none

 @throws {@link SyntaxError} when the file is no JSON, and the file system's own error when it cannot be read

 @example
 ```ts
 await eventCommitsOf('/github/workflow/event.json');
 ```
 */
async function eventCommitsOf(eventPath: string,): Promise<{
  readonly base: string;
  readonly proposed: string;
}> {
  if (eventPath === '') return {
    base: '',
    proposed: '',
  };
  /**
   The payload, of which only the commits of a request are read.
   */
  const payload: unknown = JSON.parse(await readFile(
    eventPath,
    'utf8',
  ),);
  /**
   What the payload says about a pull request.
   */
  const pullRequest = fieldOf({
    value: payload,
    name: 'pull_request',
  },);
  /**
   The base a pull request's payload names.
   */
  const ofPullRequest = fieldOf({
    value: fieldOf({
      value: pullRequest,
      name: 'base',
    },),
    name: 'sha',
  },);
  /**
   The base of whichever request the payload describes.
   */
  const base = ofPullRequest === ''
    ? fieldOf({
      value: fieldOf({
        value: payload,
        name: 'merge_group',
      },),
      name: 'base_sha',
    },)
    : ofPullRequest;
  /**
   The head of a pull request's own branch.
   */
  const proposed = fieldOf({
    value: fieldOf({
      value: pullRequest,
      name: 'head',
    },),
    name: 'sha',
  },);
  return {
    base: (typeof base) === 'string' ? base : '',
    proposed: (typeof proposed) === 'string' ? proposed : '',
  };
}

/**
 The first parent of the commit under test, when that commit merges a pull request's head into it.

 The commit object is read as it is written, which names the parents also where a shallow checkout cuts them off.

 @param runner - the program every read goes through

 @param head - the commit this run validates

 @param proposed - the pull request's own head, or an empty string for a run that names none

 @returns the parent the head was merged into, or an empty string when the commit under test is no such merge

 @example
 ```ts
 await mergedIntoOf({ runner, head, proposed });
 ```
 */
async function mergedIntoOf({
  runner,
  head,
  proposed,
}: {
  readonly runner: ProgramRunner;
  readonly head: string;
  readonly proposed: string;
},): Promise<string> {
  if (proposed === '') return '';
  /**
   The commit object, whose header lines end at the first empty line.
   */
  const written = await runner({
    program: 'git',
    args: [
      'cat-file',
      'commit',
      head,
    ],
  },);
  if (written.code !== 0) return '';
  /**
   The header alone, without the message.
   */
  const [header = '',] = written.stdout
    .split('\n\n',);
  /**
   The word that starts a parent line.
   */
  const lead = 'parent ';
  /**
   The parents the header names, in order.
   */
  const parents = header.split('\n',)
    .filter(function namesParent(line: string,): boolean {
      return line.startsWith(lead,);
    },)
    .map(function parentOf(line: string,): string {
      return line.slice(lead.length,);
    },);
  /**
   The base GitHub merged the head into, and the head it merged, which a test merge names in that order.
   */
  const [mergedInto, mergedHead,] = parents;
  return (parents.length === TEST_MERGE_PARENT_COUNT) && (mergedHead === proposed) ? mergedInto ?? '' : '';
}

//endregion Naming the base

/**
 Makes the checkout hold one commit, fetching it by its identifier when it does not.

 @param runner - the program every read goes through

 @param commit - the commit to hold

 @returns an empty string once the checkout holds it, and otherwise what Git refused with

 @example
 ```ts
 await holdCommit({ runner, commit: base });
 ```
 */
async function holdCommit({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): Promise<string> {
  if ((await commitOf({
    runner,
    revision: commit,
  },)).present) return '';
  /**
   What Git answered for the fetch of that one commit, without its history when the checkout is shallow.
   */
  const fetched = await runner({
    program: 'git',
    args: [
      'fetch',
      '--no-tags',
      ...await isShallowRepository({ runner },) ? ['--depth=1',] : [],
      REMOTE,
      commit,
    ],
  },);
  if (fetched.code !== 0) return fetched.stderr
    .trim();
  /**
   Whether the fetch brought the commit.
   */
  const held = await commitOf({
    runner,
    revision: commit,
  },);
  return held.present ? '' : 'the fetch ended well and the commit is still absent';
}

/**
 Deepens the commit under test back to the base's own date, so its parents and the merge base can be read.

 @param runner - the program every read goes through

 @param head - the commit this run validates

 @param base - the commit it is compared with, which the checkout holds

 @returns an empty string when the history needed no deepening or got it, and otherwise what went wrong

 @example
 ```ts
 await deepenToBase({ runner, head, base });
 ```
 */
async function deepenToBase({
  runner,
  head,
  base,
}: {
  readonly runner: ProgramRunner;
  readonly head: string;
  readonly base: string;
},): Promise<string> {
  if (!await isShallowRepository({ runner },)) return '';
  /**
   The base's own committer date, which is how far back the history of the commit under test has to reach.
   */
  const committedAt = await committedAtOf({
    runner,
    commit: base,
  },);
  if (!committedAt.present) return 'the base has no date this checkout can read';
  /**
   What Git answered for the deepening.
   */
  const deepened = await runner({
    program: 'git',
    args: [
      'fetch',
      '--no-tags',
      `--shallow-since=${new Date(committedAt.value
        .getTime()
        - HISTORY_MARGIN_MILLISECONDS,)
        .toISOString()}`,
      REMOTE,
      head,
    ],
  },);
  return deepened.code === 0 ? '' : deepened.stderr
    .trim();
}

/**
 The line the run's log carries for one refusal, on one line, because the plan's outputs are one line each.

 @param words - what to say, which may hold Git's own several lines

 @returns the words on one line

 @example
 ```ts
 oneLine('fatal: a\nfatal: b'); // 'fatal: a fatal: b'
 ```
 */
function oneLine(words: string,): string {
  return words.replaceAll(
    '\n',
    ' ',
  );
}

/**
 What is said when the request has nothing to be compared with.

 @param why - why there is no base

 @returns no base, and the line for the log

 @example
 ```ts
 noBase('the event names no comparison base');
 ```
 */
function noBase(why: string,): {
  readonly commit: string;
  readonly detail: string;
} {
  return {
    commit: '',
    detail: oneLine(`${why}, so every check reads the whole tree`,),
  };
}

/**
 The base a pull request or a merge group is compared with, held by the checkout with the history the comparison needs.

 @param runner - the program every read goes through

 @param head - the commit this run validates

 @param named - a base named for a replay or a test, or an empty string to read the event payload

 @param eventPath - the file the runner wrote the event payload to

 @returns the base, or an empty string for none, and the line the run's log carries

 @example
 ```ts
 await requestBaseOf({ runner, head, named: '', eventPath: '/github/workflow/event.json' });
 ```
 */
export async function requestBaseOf({
  runner,
  head,
  named,
  eventPath,
}: {
  readonly runner: ProgramRunner;
  readonly head: string;
  readonly named: string;
  readonly eventPath: string;
},): Promise<{
  readonly commit: string;
  readonly detail: string;
}> {
  try {
    /**
     What the event names, which a named base replaces.
     */
    const event = named === ''
      ? await eventCommitsOf(eventPath,)
      : {
        base: named,
        proposed: '',
      };
    /**
     The commit the pull request was merged into, when the commit under test is that merge.
     */
    const mergedInto = await mergedIntoOf({
      runner,
      head,
      proposed: event.proposed,
    },);
    /**
     The base the request is compared with.
     */
    const base = mergedInto === '' ? event.base : mergedInto;
    if (base === '') return noBase('the event names no comparison base',);
    if (!COMMIT_IDENTIFIER.test(base,)) return noBase(`the named base ${JSON.stringify(base,)} is no commit identifier`,);
    /**
     The base in the short form the log line names it in.
     */
    const short = base.slice(
      0,
      SHORT_COMMIT_LENGTH,
    );
    /**
     Why the checkout does not hold the base, when it does not.
     */
    const refusal = await holdCommit({
      runner,
      commit: base,
    },);
    if (refusal !== '') return noBase(`the base ${short} could not be fetched: ${refusal}`,);
    /**
     Why the history of the commit under test could not be deepened, when it could not. The tree comparison still holds
     without it, and a step that needs the merge base fails and says so.
     */
    const shallow = await deepenToBase({
      runner,
      head,
      base,
    },);
    return {
      commit: base,
      detail: shallow === ''
        ? `compared with the base ${short}`
        : oneLine(`compared with the base ${short}; the history back to it could not be fetched: ${shallow}`,),
    };
  }
  catch (error) {
    return noBase(`the comparison base could not be read: ${String(error,)}`,);
  }
}
