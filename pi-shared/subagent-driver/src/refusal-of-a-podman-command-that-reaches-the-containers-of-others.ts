/**
 What this run's `podman` guard answers when a command would reach a container another run owns, or when podman cannot say which
 containers a command would reach.

 The refusal names the protected container and, when its label names one, the run it belongs to, and it gives the three ways out
 the troubleshooting page names for a check that needs a container: a machine at Beam, the main checkout at the landing, or the
 sentence in the report that the check did not run
 (`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).

 @module
 */

import { CONTAINER_LABEL_OF_A_RUN, } from './containers-of-a-run-that-ended.ts';
import { runNameOf, } from './a-container-name-of-a-run.ts';

//region Constants

/**
 The status this guard ends a refused `podman` command with: sysexits' `EX_CONFIG`, which no podman exit code uses (podman's own
 errors end 125, 126 or 127 and its container command's status is the container's) and which is not the system-manager guard's 77.
 */
export const PODMAN_GUARD_REFUSAL_EXIT_STATUS = 78;

/**
 Where a reader finds why a container of another run is protected and what to do instead.
 */
const WHERE_THE_PAGE_IS = 'doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md';

/**
 The sentence that says where a refusal comes from, so it does not read as a podman failure.
 */
const THE_REFUSAL_COMES_FROM_THE_GUARD =
  'This refusal comes from this run\'s own podman guard, not from podman, so it answers the same way every time: write the command another way rather than trying it again.';

//endregion Constants

//region Types

/**
 One container this guard protects: its name or id, and the run its label names when one does.
 */
export type ProtectedContainer = {
  /**
   The container's id, full as podman printed it.
   */
  readonly id: string;

  /**
   The container's first name, or its id when podman gave it no name.
   */
  readonly name: string;

  /**
   The value of this repository's run label on the container, when it carries one.
   */
  readonly labelValue?: string;

  /**
   The run name that label's unit names, when the label names a unit of a run.
   */
  readonly runName?: string;
};

//endregion Types

//region Writing one refusal

/**
 Writes a word the way a reader can tell where it begins and ends, without building any shell line.

 @param word - one word of the call as the run wrote it

 @returns the word, quoted when it holds white space or quotes or is empty

 @example
 ```ts
 const written = writtenWordOf('a b');
 ```
 */
function writtenWordOf(word: string,): string {
  if (word === '') {
    return JSON.stringify(word,);
  }
  for (let index = 0; index < word.length; index += 1) {
    /**
     The character at this position.
     */
    const character = word.charAt(index,);
    if ((character === ' ') || (character === '\t')
      || (character === '\n')
      || (character === '\r')
      || (character === '"')
      || (character === "'")) {
      return JSON.stringify(word,);
    }
  }
  return word;
}

/**
 Writes one call the way the run gave it.

 @param words - the words after `podman`

 @returns the call as one line

 @example
 ```ts
 const written = callToPodmanAsWritten(['stop', 'a-container']);
 ```
 */
function callToPodmanAsWritten({ words, }: { readonly words: readonly string[] },): string {
  return [
    'podman',
    ...words.map(writtenWordOf,),
  ].join(' ',);
}

/**
 Says what to do instead, in the words of the troubleshooting page this guard names.

 @returns the page's three ways out, and the page's path

 @example
 ```ts
 const instead = whatToDoInstead();
 ```
 */
function whatToDoInstead(): string {
  return `Where a check needs a container and Podman does not see the worktree, do one of these: run it on a machine at Beam, which has a Podman of its own (\`package/mvm/cli/README.md\`, \`run-commit\`); leave it to whoever lands the branch, who runs it in the main checkout, which Podman sees; or say in the report that the check did not run, and not that it failed. See \`${WHERE_THE_PAGE_IS}\`.`;
}

/**
 Describes one protected container and the run it belongs to when its label names one.

 @param container - the container to describe

 @returns the sentence about that container

 @example
 ```ts
 const sentence = protectedContainerTextOf({ id: 'abc', name: 'other', labelValue: 'pi-other.service', runName: 'other' });
 ```
 */
function protectedContainerTextOf({ container, }: { readonly container: ProtectedContainer },): string {
  /**
   The container as a reader names it.
   */
  const named = (container.name === container.id)
    ? `container \`${container.id}\``
    : `container \`${container.name}\` (id \`${container.id}\`)`;
  if (container.labelValue === undefined) {
    return `${named}, which carries no \`${CONTAINER_LABEL_OF_A_RUN}\` label, so the run it belongs to is unknown,`;
  }
  /**
   The run name the label's unit gives, when it gives one.
   */
  const run = container.runName ?? runNameOf({ ownUnit: container.labelValue, },);
  return `${named}, which belongs to run \`${run}\` (label \`${CONTAINER_LABEL_OF_A_RUN}=${container.labelValue}\`),`;
}

/**
 Builds the refusal for a command whose containers include one another run owns.

 @param words - the words after `podman`

 @param ownUnit - this run's unit

 @param protectedContainers - the containers of other runs the command would reach

 @returns the refusal sentence

 @example
 ```ts
 const refusal = refusalOfACommandThatReachesOthers({ words: ['stop', 'other'], ownUnit: 'pi-mine.service', protectedContainers: [{ id: 'abc', name: 'other', labelValue: 'pi-other.service', runName: 'other' }] });
 ```
 */
export function refusalOfACommandThatReachesOthers({
  words,
  ownUnit,
  protectedContainers,
}: {
  readonly words: readonly string[];
  readonly ownUnit: string;
  readonly protectedContainers: readonly ProtectedContainer[];
},): string {
  /**
   The run this guard speaks for.
   */
  const ownRun = runNameOf({ ownUnit, },);
  /**
   Every protected container, each named with its run where that is known.
   */
  const protectedText = protectedContainers.map(function describeOne(container,) {
    return protectedContainerTextOf({ container, },);
  },)
    .join(' and ',);
  /**
   Whether the call is one of the commands that act on the account's containers as a whole or one that names what to stop.
   */
  const actsOnTheAccount = (words[0] === 'system') || ((words[0] === 'container') && (words[1] === 'prune'))
    || ((words[0] === 'pod') && (words[1] === 'prune'));
  return [
    `\`${callToPodmanAsWritten({ words, },)}\` is refused, and nothing was sent to podman: ${actsOnTheAccount ? 'the account holds' : 'it would reach'} ${protectedText} which is not this run \`${ownRun}\` (unit \`${ownUnit}\`, label \`${CONTAINER_LABEL_OF_A_RUN}=${ownUnit}\`).`,
    'This run may only run these commands on containers that carry its own label, because the list of containers belongs to the whole account and other runs work in theirs.',
    whatToDoInstead(),
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

/**
 Builds the refusal for a command when podman could not say which containers it would reach.

 @param words - the words after `podman`

 @param why - what podman or this guard could not tell, in plain words

 @returns the refusal sentence

 @example
 ```ts
 const refusal = refusalOfACommandPodmanCouldNotAnswer({ words: ['stop', 'a'], why: 'podman exited 125' });
 ```
 */
export function refusalOfACommandPodmanCouldNotAnswer({
  words,
  why,
}: {
  readonly words: readonly string[];
  readonly why: string;
},): string {
  return [
    `\`${callToPodmanAsWritten({ words, },)}\` is refused, and nothing was sent to podman: podman could not say which containers this command would reach (${why}).`,
    whatToDoInstead(),
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

//endregion Writing one refusal
