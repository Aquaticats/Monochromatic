/**
 Asks podman which containers one guarded command would reach and says whether any of them belongs to another run.

 The listing is podman's own `ps --format json` answer, read by `podman-lists-its-containers.ts`. The guard reads names, ids,
 labels and state from that answer, decides whether a selected container lacks this run's label, and refuses the command when one
 does or when podman's answer cannot be read.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  containersOfPodmanList,
  type ListedContainer,
  whyAPodmanAnswerFailed,
} from './podman-lists-its-containers.ts';
import {
  refusalOfACommandPodmanCouldNotAnswer,
  refusalOfACommandThatReachesOthers,
} from './refusal-of-a-podman-command-that-reaches-the-containers-of-others.ts';
import type { CommandOutput, } from './run-command.ts';
import { readTheWordsOfAPodmanCommand, } from './reading-the-words-of-a-podman-command.ts';
import {
  foreignContainersReached,
  protectedContainerOf,
  queriesOfAPodmanCommand,
  type PodmanListQuery,
  type PodmanListQueryKey,
} from './the-containers-of-a-podman-command.ts';

/**
 The code the operating system gives a path that is not there, which a missing `--cidfile` with `--ignore` is.
 */
const MISSING_PATH_CODE = 'ENOENT';

//region Types

/**
 What one guard decision came to: the refusal, or that the command may go on.
 */
export type PodmanGuardDecision =
  | {
    /**
     The sentence the run is answered with.
     */
    readonly refusal: string;
  }
    | {
    /**
     The command reaches only this run's containers or none, so it may go on.
     */
      readonly allowed: true;
    };

/**
 What asking podman one question came to: its answer, or why asking failed.
 */
type AskedAPodmanQuery =
  | {
    /**
     What podman answered.
     */
    readonly answer: CommandOutput;
  }
    | {
    /**
     Why asking podman failed.
     */
      readonly why: string;
    };

//endregion Types

//region Reading the ids a command's cidfiles name

/**
 Reads the container ids in a command's `--cidfile` files.

 @param cidfiles - the files the command gave

 @param ignoreMissingCidfile - whether a missing file is ignored, as `--ignore` says

 @param words - the command's words, which a refusal quotes

 @returns the ids read, or the refusal when one cannot be read

 @example
 ```ts
 const ids = await idsFromCidfiles({ cidfiles: [], ignoreMissingCidfile: false, words: ['rm'] });
 ```
 */
async function idsFromCidfiles({
  cidfiles,
  ignoreMissingCidfile,
  words,
}: {
  readonly cidfiles: readonly string[];
  readonly ignoreMissingCidfile: boolean;
  readonly words: readonly string[];
},): Promise<{ readonly ids: readonly string[] } | { readonly refusal: string }> {
  /**
   The ids collected from every file.
   */
  const ids: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each --cidfile is read before the next, and a failed read names its own path; see
     doc/lint/sequential-awaits.md. */
  for (const path of cidfiles) {
    try {
      /**
       What the file holds, trimmed.
       */
      const id = (await readFile(
        path,
        'utf8',
      )).trim();
      if (id !== '') {
        ids.push(id,);
      }
    }
    catch (error) {
      if (ignoreMissingCidfile && (errorCodeOf(error,) === MISSING_PATH_CODE)) {
        continue;
      }
      return {
        refusal: refusalOfACommandPodmanCouldNotAnswer({
          words,
          why: `guard could not read --cidfile \`${path}\`: ${caughtValueText(error,)}`,
        },),
      };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return { ids, };
}

/**
 Asks podman one question, keeping a failure of asking as its reason.

 @param ask - the function that asks podman

 @param query - the question to ask

 @returns what podman answered, or why asking failed

 @example
 ```ts
 const asked = await answerOfQuery({ ask, query: { key: 'all', words: ['ps'] } });
 ```
 */
async function answerOfQuery({
  ask,
  query,
}: {
  readonly ask: (query: PodmanListQuery) => Promise<CommandOutput>;
  readonly query: PodmanListQuery;
},): Promise<AskedAPodmanQuery> {
  try {
    return { answer: await ask(query,), };
  }
  catch (error) {
    return { why: `asking podman failed: ${caughtValueText(error,)}`, };
  }
}

//endregion Reading the ids a command's cidfiles name

//region Deciding whether a command may go on

/**
 Decides whether one `podman` command reaches a container another run owns.

 @param words - the words the run gave `podman`, after its own name

 @param ownUnit - this run's unit, which its containers' label carries

 @param ask - asks podman one listing question and answers what it printed

 @returns the refusal, or that the command may go on

 @example
 ```ts
 const decided = await refusalOfAPodmanCommandThatReachesOthers({ words: ['stop', 'other'], ownUnit: 'pi-mine.service', ask });
 ```
 */
export async function refusalOfAPodmanCommandThatReachesOthers({
  words,
  ownUnit,
  ask,
}: {
  readonly words: readonly string[];
  readonly ownUnit: string;
  readonly ask: (query: PodmanListQuery) => Promise<CommandOutput>;
},): Promise<PodmanGuardDecision> {
  /**
   What the command's words say it would reach.
   */
  const reading = readTheWordsOfAPodmanCommand({ words, },);
  if (reading.reaches === 'nothing-to-guard') {
    return { allowed: true, };
  }
  if ((reading.reaches === 'lifecycle') && (reading.unknownOption !== undefined)) {
    return {
      refusal: refusalOfACommandPodmanCouldNotAnswer({
        words,
        why: `this guard does not know the option \`${reading.unknownOption}\`, so it cannot tell which containers podman would reach`,
      },),
    };
  }
  if ((reading.reaches === 'lifecycle') && reading.depend) {
    return {
      refusal: refusalOfACommandPodmanCouldNotAnswer({
        words,
        why: '`--depend` removes containers that depend on a selected one, and a container listing does not say which containers depend on which',
      },),
    };
  }
  /**
   The names and ids the command gives, with the ids its `--cidfile` files name.
   */
  const names = (reading.reaches === 'lifecycle') ? [...reading.names,] : [];
  if ((reading.reaches === 'lifecycle') && (reading.cidfiles
    .length
    > 0)) {
    /**
     What its `--cidfile` files held, or the refusal when one could not be read.
     */
    const fromFiles = await idsFromCidfiles({
      cidfiles: reading.cidfiles,
      ignoreMissingCidfile: reading.ignoreMissingCidfile,
      words,
    },);
    if ('refusal' in fromFiles) {
      return { refusal: fromFiles.refusal, };
    }
    names.push(...fromFiles.ids,);
  }
  /**
   The questions that tell which containers this command would reach.
   */
  const queries = queriesOfAPodmanCommand({
    reading,
    names,
  },);
  if (queries.length === 0) {
    return { allowed: true, };
  }
  /**
   The containers each question answered with.
   */
  const listedByQuery = new Map<PodmanListQueryKey, readonly ListedContainer[]>();
  /* oxlint-disable eslint/no-await-in-loop -- one listing is read before the next so podman's database is not asked by two
     listings at once; see doc/lint/sequential-awaits.md. */
  for (const query of queries) {
    /**
     What podman answered this question.
     */
    const asked = await answerOfQuery({
      ask,
      query,
    },);
    if ('why' in asked) {
      return {
        refusal: refusalOfACommandPodmanCouldNotAnswer({
          words,
          why: asked.why,
        },),
      };
    }
    /**
     Why the answer cannot be read, or that it is a successful listing.
     */
    const failed = whyAPodmanAnswerFailed({ answer: asked.answer, },);
    if ('why' in failed) {
      return {
        refusal: refusalOfACommandPodmanCouldNotAnswer({
          words,
          why: failed.why,
        },),
      };
    }
    try {
      listedByQuery.set(
        query.key,
        containersOfPodmanList({ answer: asked.answer, },),
      );
    }
    catch (error) {
      return {
        refusal: refusalOfACommandPodmanCouldNotAnswer({
          words,
          why: caughtValueText(error,),
        },),
      };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The containers the command would reach that this run's label does not cover.
   */
  const foreign = foreignContainersReached({
    reading,
    names,
    listedByQuery,
    ownUnit,
  },);
  if (foreign.length === 0) {
    return { allowed: true, };
  }
  return {
    refusal: refusalOfACommandThatReachesOthers({
      words,
      ownUnit,
      protectedContainers: foreign.map(function describeOne(container,) {
        return protectedContainerOf({ container, },);
      },),
    },),
  };
}

//endregion Deciding whether a command may go on
