/**
 The words one guest's reboot is asked with, and the boot the answer came from, kept apart from the step that sends the
 request and waits for the machine to answer again.

 Why a file of its own: a reboot has to reach the guest's own service manager, which on a rented machine means asking
 through the backend's root words, and the answer has to be a different boot rather than an answer from the boot before
 it. Both are text a control can read without a machine, and neither may take its backend from `guestBackend()` as the
 module loads: `boot.ts` does that, and a control that imported it would need a backend named before it could be read.
 So the backend comes in as an argument
 (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`, "A unit file beside a guest driver needs no
 backend named").

 A whole boot id names the machine it came from, so nothing here prints one: {@link shownBootId} is the whole of it a
 line or a refusal carries.

 @example
 ```ts
 rebootRequestLine({ name: 'cl-guest-a', backend: GUEST_BACKENDS.ovh });
 ```
 */

import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import {
  guestCommandLine,
} from './mvm-guest-command-line.ts';
import { GuestDriverError, } from './mvm-guest-error.ts';

/**
 The kernel file that names the boot the guest answering a command is in, which changes every time a machine starts.
 */
export const bootIdPath = '/proc/sys/kernel/random/boot_id';

/**
 How many characters of a boot id a printed line or a refusal carries: its first eight, which tell two boots apart
 without writing a value that names the machine into a log kept in the repository.
 */
export const shownBootIdCharacters = 8;

/**
 Milliseconds the host gives the guest to answer with its boot id, which is one read of one kernel file.
 */
const bootIdReadMilliseconds = 60_000;

/**
 Milliseconds the host gives the reboot request, which the guest answers as soon as its manager has taken the job.
 */
const rebootRequestMilliseconds = 120_000;

/**
 The command a guest runs to reboot its own machine, which needs its manager's authorization on a machine whose commands
 run as the image's own account.
 */
const rebootScript = 'systemctl reboot';

/**
 The command a guest runs to print the boot it is in.
 */
const bootIdScript = `cat ${bootIdPath}`;

/**
 The characters a boot id's groups are written with, which is the lowercase half of hexadecimal and nothing else.
 */
const bootIdDigits = '0123456789abcdef';

/**
 The character between two groups of a boot id.
 */
const bootIdSeparator = '-';

/**
 The character standing for one hexadecimal place in {@link bootIdMask}.
 */
const bootIdPlace = 'h';

/**
 The characters in a boot id's first group, which is the kernel's own eight.
 */
const bootIdFirstGroupLength = 8;

/**
 The characters in each of the three groups between a boot id's first and last, which is the kernel's own four.
 */
const bootIdMiddleGroupLength = 4;

/**
 The characters in a boot id's last group, which is the kernel's own twelve.
 */
const bootIdLastGroupLength = 12;

/**
 The shape a whole boot id is written in, one character per place: {@link bootIdPlace} where a lowercase hexadecimal
 character stands and {@link bootIdSeparator} where the separators between its groups are.

 Why a mask rather than a pattern: the shape is a length and four fixed separators, so an index scan reads it with no
 backtracking at all, which is what rule `RG2` asks of a text this file reads and why the package's lint refuses a
 regular expression written without such a reason.
 */
const bootIdMask: string = [
  bootIdPlace.repeat(bootIdFirstGroupLength,),
  bootIdPlace.repeat(bootIdMiddleGroupLength,),
  bootIdPlace.repeat(bootIdMiddleGroupLength,),
  bootIdPlace.repeat(bootIdMiddleGroupLength,),
  bootIdPlace.repeat(bootIdLastGroupLength,),
].join(bootIdSeparator,);

/**
 The one word `mvm exec` is handed that asks the guest at `name` to reboot its machine.

 The guest's name is checked first and root is asked for with the backend's own words, as every other step of this
 package asks for it, so a run that reached another machine stops at the check and a rented guest's manager accepts the
 request instead of refusing it for the account's authorization.

 @param name - the guest's `mvm` name

 @param backend - the backend the guest lives on, which decides how root is asked for

 @returns the word to give `mvm exec` after its `--`

 @example
 ```ts
 rebootRequestLine({ name: 'cl-guest-a', backend: GUEST_BACKENDS.ovh });
 ```
 */
export function rebootRequestLine({
  name,
  backend,
}: {
  readonly name: string;
  readonly backend: GuestBackend;
},): string {
  return guestCommandLine({
    name,
    timeoutMilliseconds: rebootRequestMilliseconds,
    script: rebootScript,
    backend,
  },);
}

/**
 The one word `mvm exec` is handed that prints the boot the guest at `name` is in.

 @param name - the guest's `mvm` name

 @param backend - the backend the guest lives on, which decides its hostname check and how root is asked for

 @returns the word to give `mvm exec` after its `--`

 @example
 ```ts
 bootIdReadLine({ name: 'cl-guest-a', backend: GUEST_BACKENDS.ovh });
 ```
 */
export function bootIdReadLine({
  name,
  backend,
}: {
  readonly name: string;
  readonly backend: GuestBackend;
},): string {
  return guestCommandLine({
    name,
    timeoutMilliseconds: bootIdReadMilliseconds,
    script: bootIdScript,
    backend,
  },);
}

/**
 Whether one line of a guest's answer is a whole boot id and nothing else.

 An index scan rather than a pattern: the line is a few dozen characters and the shape is plain, which is what rule
 `RG2` asks of a text this file reads, and the package's lint refuses a regular expression without a reason it does not
 have.

 @param line - one line of a guest's answer, already trimmed

 @returns whether the line holds a whole boot id

 @example
 ```ts
 hasTheBootIdsShape({ line: '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b' }); // true
 ```
 */
function hasTheBootIdsShape({ line, }: { readonly line: string; },): boolean {
  if (line.length !== bootIdMask.length)
    return false;
  for (let place = 0; place < bootIdMask.length; place += 1) {
    /**
     The character the line writes at this place.
     */
    const character: string = line.charAt(place,);
    if (bootIdMask.charAt(place,) === bootIdSeparator) {
      if (character !== bootIdSeparator)
        return false;
      continue;
    }
    if (!bootIdDigits.includes(character,))
      return false;
  }
  return true;
}

/**
 The boot id one answer holds, which is the first line of it the kernel's own shape fits.

 @param answer - everything the command printed on its standard output

 @returns the boot id, whole, which two answers are compared by

 @throws GuestDriverError when the answer holds no line of the kernel's shape

 @example
 ```ts
 bootIdIn({ answer: '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b\n' });
 ```
 */
export function bootIdIn({ answer, }: { readonly answer: string; },): string {
  /**
   The line of the answer that holds a boot id, absent when the answer holds none.
   */
  const found = answer
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function ofTheKernelsShape(line: string,): boolean {
      return hasTheBootIdsShape({ line, },);
    },);
  if (found === undefined) {
    throw new GuestDriverError(
      `the guest's answer holds no boot id: ${JSON.stringify(answer,)}`,
    );
  }
  return found;
}

/**
 The whole of a boot id a line or a refusal carries.

 @param bootId - the boot id, whole, as the kernel wrote it

 @returns its first {@link shownBootIdCharacters} characters

 @example
 ```ts
 shownBootId({ bootId: '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b' }); // '0f1e2d3c'
 ```
 */
export function shownBootId({ bootId, }: { readonly bootId: string; },): string {
  return bootId.slice(
    0,
    shownBootIdCharacters,
  );
}

/**
 Whether the guest that answered again is in a different boot than the one the request was sent in.

 @param before - the guest's boot id before the request

 @param after - the guest's boot id once it answered again

 @returns whether the machine really rebooted

 @example
 ```ts
 bootIdChanged({ before: '0f1e2d3c-…', after: 'a1b2c3d4-…' }); // true
 ```
 */
export function bootIdChanged({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  return before !== after;
}

/**
 The refusal a guest that answers again on the same boot is read as, naming both boots as a log prints them.

 @param name - the guest's `mvm` name

 @param before - the guest's boot id before the request

 @param after - the guest's boot id once it answered again, which is the one before it

 @returns the refusal that ends the step

 @example
 ```ts
 throw sameBootRefusal({ name: 'cl-guest-a', before, after });
 ```
 */
export function sameBootRefusal({
  name,
  before,
  after,
}: {
  readonly name: string;
  readonly before: string;
  readonly after: string;
},): GuestDriverError {
  return new GuestDriverError(
    `guest '${name}' answered on boot ${shownBootId({ bootId: after, },)} after the reboot was asked for in boot ${
      shownBootId({ bootId: before, },)
    }, so the machine did not reboot: every reading after it would read the boot before it`,
  );
}
