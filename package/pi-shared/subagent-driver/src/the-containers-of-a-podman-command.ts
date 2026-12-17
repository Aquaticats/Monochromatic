/**
 Which containers one guarded `podman` command would reach: the questions its selectors need, the states its `--all` covers, the
 names and ids it gives, and the protected description of each container another run owns.

 @module
 */

import { runNameOf, } from './a-container-name-of-a-run.ts';
import { CONTAINER_LABEL_OF_A_RUN, } from './containers-of-a-run-that-ended.ts';
import type { ListedContainer, } from './podman-lists-its-containers.ts';
import type { ProtectedContainer, } from './refusal-of-a-podman-command-that-reaches-the-containers-of-others.ts';
import type {
  PodmanLifecycleCommand,
  ReadingOfAPodmanCommand,
} from './reading-the-words-of-a-podman-command.ts';

//region Constants

/**
 The words that ask podman for every container of the account, stopped or running, as the JSON list the guard reads.
 */
const EVERY_CONTAINER_LIST_WORDS: readonly string[] = [
  'ps',
  '--all',
  '--format',
  'json',
];

/**
 The states podman's own `ps` filter table names, which tell whether a command's `--all` reaches a container.
 */
const KNOWN_CONTAINER_STATES: ReadonlySet<string> = new Set([
  'created',
  'exited',
  'initialized',
  'paused',
  'removing',
  'running',
  'stopped',
  'stopping',
  'unknown',
]);

//endregion Constants

//region Types

/**
 Which selection of containers one question to podman asks for.
 */
export type PodmanListQueryKey = 'all' | 'filtered' | 'latest';

/**
 One question to podman: which containers its `podman ps` answer should describe.
 */
export type PodmanListQuery = {
  /**
   Which selection this query answers.
   */
  readonly key: PodmanListQueryKey;

  /**
   The words after the account podman path.
   */
  readonly words: readonly string[];
};

//endregion Types

//region The questions one command needs

/**
 Builds the questions to podman that tell which containers a command would reach.

 @param reading - the command's reading

 @param names - the names and ids the command gives, with those `--cidfile` files supplied

 @returns the questions, in the order they are asked

 @example
 ```ts
 const queries = queriesOfAPodmanCommand({ reading: { reaches: 'lifecycle', command: 'stop', all: true, latest: false, running: false, filters: [], names: [], cidfiles: [], depend: false, ignoreMissingCidfile: false }, names: [] });
 ```
 */
export function queriesOfAPodmanCommand({
  reading,
  names,
}: {
  readonly reading: ReadingOfAPodmanCommand;
  readonly names: readonly string[];
},): readonly PodmanListQuery[] {
  if (reading.reaches === 'every-container') {
    return [
      {
        key: 'all',
        words: EVERY_CONTAINER_LIST_WORDS,
      },
    ];
  }
  if (reading.reaches !== 'lifecycle') {
    return [];
  }
  /**
   The questions this command needs, one for each selector it carries.
   */
  const queries: PodmanListQuery[] = [];
  if (reading.all || reading.running
    || (names.length > 0)) {
    queries.push({
      key: 'all',
      words: EVERY_CONTAINER_LIST_WORDS,
    },);
  }
  if (reading.filters
    .length
    > 0) {
    queries.push({
      key: 'filtered',
      words: [
        ...EVERY_CONTAINER_LIST_WORDS,
        ...reading.filters
          .flatMap(function filterWord(filter,) {
            return [
              '--filter',
              filter,
            ];
          },),
      ],
    },);
  }
  if (reading.latest) {
    queries.push({
      key: 'latest',
      words: [
        'ps',
        '--latest',
        '--format',
        'json',
      ],
    },);
  }
  return queries;
}

//endregion The questions one command needs

//region Deciding which containers a command reaches

/**
 Says whether a container with this state is reached by one command's `--all` or `--running` selector.

 @param command - the lifecycle command

 @param state - the container's state from podman's listing

 @param onlyRunning - whether the command asked for `--running` rather than `--all`

 @returns whether the command would act on a container in that state

 @example
 ```ts
 const reached = stateIsReachedByAll({ command: 'stop', state: 'running', onlyRunning: false });
 ```
 */
function stateIsReachedByAll({
  command,
  state,
  onlyRunning,
}: {
  readonly command: PodmanLifecycleCommand;
  readonly state: string;
  readonly onlyRunning: boolean;
},): boolean {
  if (!KNOWN_CONTAINER_STATES.has(state,)) {
    return true;
  }
  if (command === 'rm') {
    return true;
  }
  if (command === 'restart') {
    return onlyRunning ? (state === 'running') : true;
  }
  if (command === 'kill') {
    return (state === 'running') || (state === 'paused');
  }
  return state === 'running';
}

/**
 Finds the containers one name or id names, as podman would resolve it: by exact name first, then by id prefix.

 @param word - the container name or id prefix the command gave

 @param containers - every container podman listed

 @returns the containers that word names, which is none when no name or id matches

 @example
 ```ts
 const matched = containersNamedBy({ word: 'a-container', containers: [] });
 ```
 */
function containersNamedBy({
  word,
  containers,
}: {
  readonly word: string;
  readonly containers: readonly ListedContainer[];
},): readonly ListedContainer[] {
  if (word === '') {
    return [];
  }
  /**
   The word without the leading slash podman sometimes writes names with.
   */
  const bare = word.startsWith('/',) ? word.slice(1,) : word;
  /**
   The containers whose exact name is that word.
   */
  const byName = containers.filter(function hasName(container,) {
    return container.names
      .some(function sameName(name,) {
        return (name === word) || (name === bare);
      },);
  },);
  if (byName.length > 0) {
    return byName;
  }
  /**
   The word as podman compares id prefixes, in lowercase.
   */
  const lowered = word.toLowerCase();
  return containers.filter(function idStarts(container,) {
    return container.id
      .toLowerCase()
      .startsWith(lowered,);
  },);
}

/**
 Builds the protected description of one listed container.

 @param container - the container another run owns

 @returns its id, its name and the run its label names when one does

 @example
 ```ts
 const described = protectedContainerOf({ container: { id: 'a', names: ['a'], labels: {}, state: 'running' } });
 ```
 */
export function protectedContainerOf({ container, }: { readonly container: ListedContainer },): ProtectedContainer {
  /**
   The value of this repository's label on the container, when it carries a non-empty one.
   */
  const labelValue = container.labels[CONTAINER_LABEL_OF_A_RUN];
  /**
   Whether that label names a run.
   */
  const namesARun = (labelValue !== undefined) && (labelValue !== '');
  return {
    id: container.id,
    name: container.names[0] ?? container.id,
    ...(namesARun
      ? {
        labelValue,
        runName: runNameOf({ ownUnit: labelValue, },),
      }
      : {}),
  };
}

/**
 Lists the containers one command would reach that do not carry this run's label, one per id.

 @param reading - the command's reading

 @param names - the names and ids the command gives

 @param listedByQuery - what every question to podman answered

 @param ownUnit - this run's unit, which its containers' label carries

 @returns the containers another run owns that the command would reach

 @example
 ```ts
 const foreign = foreignContainersReached({ reading: { reaches: 'lifecycle', command: 'stop', all: true, latest: false, running: false, filters: [], names: [], cidfiles: [], depend: false, ignoreMissingCidfile: false }, names: [], listedByQuery: new Map([['all', []]]), ownUnit: 'pi-mine.service' });
 ```
 */
export function foreignContainersReached({
  reading,
  names,
  listedByQuery,
  ownUnit,
}: {
  readonly reading: ReadingOfAPodmanCommand;
  readonly names: readonly string[];
  readonly listedByQuery: ReadonlyMap<PodmanListQueryKey, readonly ListedContainer[]>;
  readonly ownUnit: string;
},): readonly ListedContainer[] {
  if (reading.reaches !== 'lifecycle') {
    return uniqueForeign({
      reached: listedByQuery.get('all',) ?? [],
      ownUnit,
    },);
  }
  /**
   Every container podman listed for the whole account, when this command asked for them.
   */
  const all = listedByQuery.get('all',) ?? [];
  /**
   The containers the command would reach, before duplicates are removed.
   */
  const reached = [
    ...(reading.all
      ? [all.filter(function reachedByAll(container,) {
        return stateIsReachedByAll({
          command: reading.command,
          state: container.state,
          onlyRunning: false,
        },);
      },)]
      : []),
    ...(reading.running
      ? [all.filter(function reachedByRunning(container,) {
        return stateIsReachedByAll({
          command: reading.command,
          state: container.state,
          onlyRunning: true,
        },);
      },)]
      : []),
    ...((listedByQuery.get('filtered') === undefined) ? [] : [listedByQuery.get('filtered',) ?? []]),
    ...((listedByQuery.get('latest') === undefined) ? [] : [listedByQuery.get('latest',) ?? []]),
    ...names.map(function reachedByName(word,) {
      return containersNamedBy({
        word,
        containers: all,
      },);
    },),
  ].flat();
  return uniqueForeign({
    reached,
    ownUnit,
  },);
}

/**
 Keeps one entry per container id and only those that do not carry this run's label.

 @param reached - the containers the command would reach, possibly with one named twice

 @param ownUnit - this run's unit, which its containers' label carries

 @returns each reachable container of another run once

 @example
 ```ts
 const foreign = uniqueForeign({ reached: [], ownUnit: 'pi-mine.service' });
 ```
 */
function uniqueForeign({
  reached,
  ownUnit,
}: {
  readonly reached: readonly ListedContainer[];
  readonly ownUnit: string;
},): readonly ListedContainer[] {
  return [...new Map(reached.map(function byId(container,) {
    return [
      container.id,
      container,
    ] as const;
  },),).values(),].filter(function notOwn(container,) {
    return container.labels[CONTAINER_LABEL_OF_A_RUN] !== ownUnit;
  },);
}

//endregion Deciding which containers a command reaches
