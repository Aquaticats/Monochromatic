/**
 What one rented machine's backend answers when a call asks whether a machine of its name stands.

 A listing is a `mvm` command, and a command has three answers rather than two: it names the machine, it was read and
 names no machine of that name, or it could not be read at all. The record
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md` measured what the missing third
 answer costs: the provider answered 500 to the instance listing, the listing's empty standard output read as "no
 machine of that name", and the call tried to make the machine it already had, ending on the recipe's `already exists`
 guard with no provider named anywhere in its output.

 The listing is asked with {@link answerOfHostCommand}, which hands back the status and both streams, so a failed listing
 is never read as an empty one.

 Unapproved and non-final: the owner declares completion.
 */
import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import { HOST_COMMAND_TIMEOUT_MS, } from './mvm-guest-bounds.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  holdsGuestName,
  namesOfThePrefixInAListing,
} from './mvm-guest-listing.ts';
import { answerOfHostCommand, } from './mvm-guest-step-command.ts';
import type { GateCommandOutcome, } from './native-gate-run.ts';
import { lastLines, } from './native-release-host-control-requirements.ts';

/**
 A listing that was read, and that names a machine of this call's name.
 */
type ListedMachine = {
  /**
   Marks the answer: the machine is listed.
   */
  readonly kind: 'listed';
};

/**
 A listing that was read, and that names no machine of this call's name.
 */
type NotListedMachine = {
  /**
   Marks the answer: no machine of that name is listed.
   */
  readonly kind: 'not-listed';
};

/**
 A listing whose command failed, so which machines stand is something this call does not know.
 */
export type UnreadableListing = {
  /**
   Marks the answer: the listing could not be read.
   */
  readonly kind: 'unreadable';
  /**
   The listing command, spelled as a person would type it.
   */
  readonly command: string;
  /**
   The last lines that command wrote, or a sentence saying it wrote nothing and why.
   */
  readonly said: string;
};

/**
 What one backend's listing says about the machine a call names.
 */
export type MachineListing = ListedMachine | NotListedMachine | UnreadableListing;

/**
 What one command said, for a refusal that has to quote it: its last lines, or why it wrote none.

 A provider's line is what a person needs here, and it arrives on standard error; a command that printed both is quoted
 from standard error alone, because that is where a program says what went wrong.

 @param answer - the command's status, both streams, and whether its bound stopped it

 @returns the last lines it wrote, or a sentence saying it wrote none and why

 @example
 ```ts
 whatTheCommandSaid({ answer });
 ```
 */
function whatTheCommandSaid({ answer, }: { readonly answer: GateCommandOutcome; },): string {
  /**
   The lines it wrote, taken from standard error where it wrote any and from standard output otherwise.
   */
  const complained = answer.stderr;
  /**
   The stream the command complained on, or what it printed where it complained on nothing.
   */
  const spoken = complained.trim() === '' ? answer.stdout : complained;
  /**
   The last lines of that, which are what a refusal repeats.
   */
  const said = lastLines(spoken);
  if (said.length > 0)
    return said.join('\n',);
  if (answer.timedOut)
    return `it was stopped at its ${String(HOST_COMMAND_TIMEOUT_MS,)} ms bound and wrote nothing`;
  if (answer.problem !== undefined)
    return `it never ran: ${answer.problem}`;
  return `it exited ${String(answer.status,)} and wrote nothing`;
}

/**
 The refusal one caller reads when the listing that names its machine could not be read.

 The sentence is one for every caller, because the question and the answer are one: it names the machine the call asked
 about, the listing command as a person would type it, the last lines that command wrote, and the fact that running the
 same call again is safe, since the listing is the only thing that failed. Each caller throws it in the error class that
 caller already throws, so this module never picks one for it.

 @param name - the machine the call names

 @param listing - the answer whose `command` and `said` the sentence quotes

 @returns the sentence a person reads

 @example
 ```ts
 throw new RentedMachineError(refusalOfAListingThatCouldNotBeRead({ name: 'zh-r1', listing }));
 ```
 */
export function refusalOfAListingThatCouldNotBeRead({
  name,
  listing,
}: {
  readonly name: string;
  readonly listing: UnreadableListing;
},): string {
  return `could not read whether '${name}' stands, so this call created nothing: ${listing.command} failed and said:\n${listing.said}\nRun the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.`;
}

/**
 The refusal one destroy reads when the listing of the round's prefix could not be read.

 A destroy asks which machines of the round's prefix stand, and a listing that failed is no answer: the call knows
 neither which machines to end nor what is left, so it says that in its own words rather than in a create's, gives the
 listing's own last lines and the command as a person types it, and tells a person to run the same call again, which is
 safe because a destroy of a machine the listing no longer names ends nothing.

 @param prefix - the round's prefix, read from this call's machine's name

 @param listing - the answer whose `command` and `said` the sentence quotes

 @returns the sentence a person reads

 @example
 ```ts
 throw new RentedMachineError(refusalOfADestroysListingThatCouldNotBeRead({ prefix: 'zh-', listing }));
 ```
 */
export function refusalOfADestroysListingThatCouldNotBeRead({
  prefix,
  listing,
}: {
  readonly prefix: string;
  readonly listing: UnreadableListing;
},): string {
  return `could not read the machines of the round's prefix '${prefix}', so nothing is known about which of them stand: ${listing.command} failed and said:\n${listing.said}\nRun the same call again when that listing answers: it ends every machine of the prefix the listing names and reads the listing again before it says nothing of the prefix is left standing.`;
}

/**
 Whether one machine of this call's name is listed by the backend, or the listing could not be read.

 @param chosen - the machine the call names and its host-side log folder

 @param backend - the backend whose listing answers, which every caller hands the backend it resolved

 @returns the three answers a listing gives, one of which is that it could not be read at all

 @example
 ```ts
 await machineListing({ chosen, backend });
 ```
 */
export async function machineListing({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<MachineListing> {
  /**
   The words that ask the backend which machines it holds, which a refusal names as the command it ran.
   */
  const words = [
    'mvm',
    ...backend.mvmArgumentWords,
    'list',
  ];
  /**
   What the listing printed, and how its command ended: the answer is these two together and not the text alone.
   */
  const answer = await answerOfHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'list',
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    return {
      kind: 'unreadable',
      command: words.join(' ',),
      said: whatTheCommandSaid({ answer, },),
    };
  }
  return holdsGuestName({
    listing: answer.stdout,
    name: chosen.name,
  },) ? { kind: 'listed', } : { kind: 'not-listed', };
}

//region The machines of one round's prefix

/**
 The flag that asks `mvm` for one round's machines: `mvm list --prefix <word>` prints only the machines whose names begin
 that word, which is the round's prefix (`package/mvm/cli/src/cli.ts`, the `list` command).
 */
const PREFIX_WORD = '--prefix';

/**
 A listing that was read, with the machines of one round's prefix it holds.
 */
type PrefixMachinesListed = {
  /**
   Marks the answer: the listing was read.
   */
  readonly kind: 'read';
  /**
   The names the listing holds under this round's prefix, in the order it printed them, each one once.
   */
  readonly names: readonly string[];
};

/**
 What one backend's listing says about the machines of one round's prefix.
 */
export type MachinesOfThePrefixListing = PrefixMachinesListed | UnreadableListing;

/**
 Every machine of one round's prefix a backend lists, or the listing could not be read.

 A prefix-wide destroy ends every machine of the round and a create refuses to stand beside one, so both ask the same
 question: which machines does this round's prefix hold? The listing is asked with the word `mvm` reads for it
 (`mvm --backend ovh list --prefix <the round's prefix>`), and a listing that could not be read is an answer of its own
 and never a listing that names no machine.

 @param prefix - the round's prefix, read from the name the call was given

 @param backend - the backend whose listing answers, which every caller hands the backend it resolved

 @returns the two answers this question has: the names the listing holds, or that it could not be read

 @example
 ```ts
 const listing = await machinesOfThePrefixListed({ prefix: 'jl-', backend });
 ```
 */
export async function machinesOfThePrefixListed({
  prefix,
  backend,
}: {
  readonly prefix: string;
  readonly backend: GuestBackend;
},): Promise<MachinesOfThePrefixListing> {
  /**
   The words that ask the backend which machines of the prefix it holds, which a refusal names as the command it ran.
   */
  const words = [
    'mvm',
    ...backend.mvmArgumentWords,
    'list',
    PREFIX_WORD,
    prefix,
  ];
  /**
   What the listing printed, and how its command ended: the answer is these two together and not the text alone.
   */
  const answer = await answerOfHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'list',
      PREFIX_WORD,
      prefix,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    return {
      kind: 'unreadable',
      command: words.join(' ',),
      said: whatTheCommandSaid({ answer, },),
    };
  }
  return {
    kind: 'read',
    names: namesOfThePrefixInAListing({
      listing: answer.stdout,
      prefix,
    },),
  };
}

//endregion The machines of one round's prefix
