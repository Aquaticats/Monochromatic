/**
 Podman's own answer to which containers the account has: the JSON listing it prints for `podman ps --all --format json`, read into
 the id, names, labels and state this package's guard decides with.

 The field names and shape are copied from a real capture, the removed file `depot-toml-reconciliation-2026-10-17.evidence.json`
 (`podmanOperations`, the `ps --all --filter label=... --format json` entries): a JSON array whose objects hold `Id`, `Names`,
 `Labels` and `State`. An answer that is not that array is refused by the guard rather than guessed at.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';
import type { CommandOutput, } from './run-command.ts';

//region Constants

/**
 How many characters of podman's own failed answer a refusal quotes, which is enough to say why it failed.
 */
const ANSWER_CHARACTERS = 300;

//endregion Constants

//region Types

/**
 One container as podman's JSON listing describes it.
 */
export type ListedContainer = {
  /**
   The container's id.
   */
  readonly id: string;

  /**
   Every name the container carries.
   */
  readonly names: readonly string[];

  /**
   Every label on the container.
   */
  readonly labels: Readonly<Record<string, string>>;

  /**
   The container's state as podman prints it, or empty text when the listing has none.
   */
  readonly state: string;
};

/**
 Why a podman answer cannot be read: its reason, or that it answered.
 */
export type WhyAPodmanAnswerFailed =
  | {
    /**
     What went wrong with the answer.
     */
    readonly why: string;
  }
    | {
    /**
     The answer is a successful listing.
     */
      readonly answered: true;
    };

//endregion Types

//region Reading the listing

/**
 Reads one container out of podman's JSON listing.

 @param value - one entry of the parsed listing

 @param index - its position, which a malformed answer names

 @returns the container

 @throws Error when the entry lacks the id, names or labels this guard reads
 */
function listedContainerOf({
  value,
  index,
}: {
  readonly value: unknown;
  readonly index: number;
},): ListedContainer {
  if (!isRecord(value,)) {
    throw new Error(`container entry ${String(index,)}, was not an object`,);
  }
  /**
   The id podman printed for this entry.
   */
  const id = ((typeof value.Id) === 'string') ? value.Id : '';
  if (id === '') {
    throw new Error(`container entry ${String(index,)}, carried no Id`,);
  }
  /**
   The names podman printed for this entry.
   */
  const namesValue = value.Names;
  if ((!Array.isArray(namesValue,)) || (!namesValue.every(function isText(name,) {
    return ((typeof name) === 'string');
  },))) {
    throw new Error(`container \`${id}\` carried no Names list`,);
  }
  /**
   The raw labels, which podman writes as an object or leaves absent.
   */
  const rawLabels = value.Labels;
  if ((rawLabels !== undefined) && (rawLabels !== null)
    && (!isRecord(rawLabels,))) {
    throw new Error(`container \`${id}\` carried a Labels field that was not an object`,);
  }
  /**
   The labels this guard read from that object.
   */
  const labels: Record<string, string> = {};
  if (isRecord(rawLabels,)) {
    for (const [
      key,
      label,
    ] of Object.entries(rawLabels,)) {
      if ((typeof label) === 'string') {
        labels[key] = label;
      }
    }
  }
  return {
    id,
    names: namesValue.map(String,),
    labels,
    state: ((typeof value.State) === 'string') ? value.State : '',
  };
}

/**
 Parses podman's list answer as JSON, keeping the parse error as the cause of a refusal to read it.

 @param stdout - what podman printed

 @returns the parsed answer

 @throws Error when the text is not JSON
 */
function parsedJsonOf({ stdout, }: { readonly stdout: string },): unknown {
  try {
    return JSON.parse(stdout,);
  }
  catch (error) {
    throw new Error(
      `podman's list was not JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Reads podman's JSON listing of containers.

 @param answer - what podman printed and the status it ended with

 @returns every container the listing named

 @throws Error when podman's answer is not the JSON array this guard reads

 @example
 ```ts
 const containers = containersOfPodmanList({ answer: { status: 0, stdout: '[]', stderr: '' } });
 ```
 */
export function containersOfPodmanList({ answer, }: { readonly answer: CommandOutput },): readonly ListedContainer[] {
  /**
   The parsed answer.
   */
  const parsed = parsedJsonOf({ stdout: answer.stdout, },);
  if (!Array.isArray(parsed,)) {
    throw new Error('podman\'s list was not a JSON array of containers',);
  }
  return parsed.map(function readOne(
    value,
    index,
  ) {
    return listedContainerOf({
      value,
      index,
    },);
  },);
}

/**
 Says why a podman answer cannot be read, or nothing when it can.

 @param answer - what podman printed and the status it ended with

 @returns the reason, or that the answer is a successful listing

 @example
 ```ts
 const failed = whyAPodmanAnswerFailed({ answer: { status: 0, stdout: '[]', stderr: '' } });
 ```
 */
export function whyAPodmanAnswerFailed({ answer, }: { readonly answer: CommandOutput },): WhyAPodmanAnswerFailed {
  if (answer.killedByItsOwnBound === true) {
    return { why: 'podman did not answer within its bound', };
  }
  if (answer.problem !== undefined) {
    return { why: answer.problem, };
  }
  if (answer.signal !== undefined) {
    return { why: `podman ended on signal ${answer.signal}`, };
  }
  if (answer.status === 0) {
    return { answered: true, };
  }
  /**
   What podman said about its own failure, cut to one line of reason.
   */
  const said = `${answer.stdout}${answer.stderr}`.trim()
    .slice(
    0,
    ANSWER_CHARACTERS,
    );
  return {
    why: (said === '') ? `podman exited ${String(answer.status,)}` : `podman exited ${String(answer.status,)}: ${said}`,
  };
}

//endregion Reading the listing
