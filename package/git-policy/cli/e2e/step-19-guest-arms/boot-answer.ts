/**
 The questions a guest driver asks a guest about the boot it just made: which boot the machine is in, whether a managed
 clone stands in it, and which modules it loaded.

 Why a file of its own: a reboot is proved by the boot id the guest answers with afterwards rather than by the request's
 own status, a reboot ends the command that asked for it, and a reading of the boot after the clone needs to know whether
 a clone was ever made. Each is a question and an answer, all of them the same shape, and `boot.ts` holds the arm's
 phases rather than these.

 @example
 ```ts
 await answerOfTheBoot({ chosen, backend, logDirectory: chosen.logDir });
 ```
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import type {
  GuestBackend,
} from '../../bin/mvm-guest-backend.ts';
import {
  guestCommandLine,
} from '../../bin/mvm-guest-command-line.ts';
import { GuestDriverError, } from '../../bin/mvm-guest-error.ts';
import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import {
  bootIdChanged,
  bootIdIn,
  bootIdReadLine,
  rebootRequestLine,
  sameBootRefusal,
  shownBootId,
} from '../../bin/mvm-guest-reboot-request.ts';
import {
  answerOfHostCommand,
  runStepCommand,
} from '../../bin/mvm-guest-step-command.ts';

import {
  containerDataset,
  openZfsLibrary,
  openZfsPath,
  rebootTimeoutMilliseconds,
  slot,
} from './fixture.ts';

/**
 How often the wait asks which boot the guest is in, in milliseconds: a boot of this guest takes about a minute, and a
 closer poll only spends the agent's own answers.
 */
const pollMilliseconds = 10_000;

/**
 Milliseconds the guest's own command is given to answer one question, which the host's bound is sized from.
 */
const questionMilliseconds = 120_000;

/**
 The word the guest's answer carries when a managed clone stands in it.
 */
const cloneStandsWord = 'step19-clone=stands';

/**
 The word the guest's answer starts its line of loaded modules with.
 */
const modulesWord = 'step19-modules ';

/**
 The word one answer gives instead of a value the guest could not read.
 */
const absentWord = 'none';

/**
 The line a guest runs that answers whether a managed clone stands in it, and which modules it has loaded.

 Why the clone is asked of the kernel's own dataset list rather than remembered by the driver:
  the arm asserts the clone's mount only where the driver names its slot, its own doc calls that "the slot of one managed
 clone while a clone is expected to stand", and the driver's `boot` step reads one boot before any clone is made and one
 after it (`boot_unit_reboot_guest_tests.rs`, `SLOT_VARIABLE`).

 @param modulesOnly - whether only the loaded modules are asked, which the reboot's own reading wants

 @returns the script the guest runs

 @example
 ```ts
 const script = cloneAndModuleLine({ modulesOnly: false });
 ```
 */
function cloneAndModuleLine({ modulesOnly, }: { readonly modulesOnly: boolean; },): string {
  /**
   The line that names the modules this boot loaded, and what the kernel's own index resolves for each name.
   */
  const modulesLine = [
    'echo "',
    modulesWord,
    `zfs-version=$(cat /sys/module/zfs/version 2>/dev/null || echo ${absentWord})`,
    ` zfs-file=$(modinfo --field filename zfs 2>/dev/null || echo ${absentWord})`,
    ` spl-file=$(modinfo --field filename spl 2>/dev/null || echo ${absentWord})`,
    '"',
  ].join('',);
  if (modulesOnly)
    return modulesLine;
  return [
    // The guest's own OpenZFS userspace, which the recipe installs outside the account's `PATH`.
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    `if zfs list -H -o name ${containerDataset}/${slot} > /dev/null 2>&1; then echo ${cloneStandsWord}; else echo step19-clone=none; fi`,
    modulesLine,
  ].join('\n',);
}

/**
 What one guest's answer to {@link cloneAndModuleLine} says.

 @param answer - everything the guest wrote on its standard output

 @returns whether a managed clone stands, and the line that names the loaded modules

 @example
 ```ts
 const said = readCloneAndModuleAnswer({ answer: 'step19-clone=stands\nstep19-modules zfs-version=2.4.4 …\n' });
 ```
 */
function readCloneAndModuleAnswer({ answer, }: { readonly answer: string; },): {
  readonly cloneStands: boolean;
  readonly modules: string;
} {
  /**
   The answer's lines, each read whole.
   */
  const lines: readonly string[] = answer.split('\n',);
  /**
   The line that names the loaded modules, absent when the answer holds none.
   */
  const modules: string = lines
    .findLast(function namesTheModules(line: string,): boolean {
      return line.startsWith(modulesWord,);
    },)
    ?? '';
  return {
    cloneStands: lines.includes(cloneStandsWord,),
    modules,
  };
}

/**
 Run one question in the guest and answer everything it printed.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @param script - the script the guest runs

 @param timeoutMilliseconds - how long the host waits before the call is stopped

 @returns the command's status, both streams and whether its bound stopped it

 @example
 ```ts
 await askedInTheGuest({ chosen, backend, script: 'id', timeoutMilliseconds: 60_000 });
 ```
 */
async function askedInTheGuest({
  chosen,
  backend,
  script,
  timeoutMilliseconds,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly script: string;
  readonly timeoutMilliseconds: number;
},): ReturnType<typeof answerOfHostCommand> {
  return await answerOfHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      guestCommandLine({
        name: chosen.name,
        timeoutMilliseconds,
        script,
        backend,
      },),
    ],
    timeoutMilliseconds,
  },);
}

/**
 Whether a managed clone stands in the guest, which is what the arm's slot variable says a reading must find mounted.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @returns whether the clone's dataset exists in the guest

 @throws GuestDriverError when the guest could not be asked, which no reading may count as "no clone"

 @example
 ```ts
 await aManagedCloneStands({ chosen, backend });
 ```
 */
export async function aManagedCloneStands({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<boolean> {
  /**
   Everything the guest answered.
   */
  const asked = await askedInTheGuest({
    chosen,
    backend,
    script: cloneAndModuleLine({ modulesOnly: false, },),
    timeoutMilliseconds: questionMilliseconds,
  },);
  if (asked.status !== 0) {
    /**
     The last thing the call wrote, which a person reads to see why the guest could not be asked.
     */
    const said = asked.stderr
      .trim();
    throw new GuestDriverError(
      `guest '${chosen.name}' could not be asked whether a managed clone stands (mvm exec exited ${String(asked.status,)}): ${said}`,
    );
  }
  /**
   What the answer said, read once.
   */
  const said = readCloneAndModuleAnswer({ answer: asked.stdout, },);
  return said.cloneStands;
}

/**
 The boot id the guest is in now.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @returns the boot id, whole, which two answers are compared by

 @throws GuestDriverError when the guest did not answer, or answered without a boot id

 @example
 ```ts
 await currentBootId({ chosen, backend });
 ```
 */
async function currentBootId({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<string> {
  /**
   Everything the guest answered.
   */
  const asked = await askedInTheGuest({
    chosen,
    backend,
    script: `cat /proc/sys/kernel/random/boot_id`,
    timeoutMilliseconds: questionMilliseconds,
  },);
  if (asked.status !== 0) {
    /**
     The last thing the call wrote.
     */
    const said = asked.stderr
      .trim();
    throw new GuestDriverError(
      `guest '${chosen.name}' answered no boot id before its reboot (mvm exec exited ${String(asked.status,)}): ${said}`,
    );
  }
  return bootIdIn({ answer: asked.stdout, },);
}

/**
 Ask the guest which boot it is in, and wait once more while it is the boot before the request.

 Why a call of its own:
  a reboot ends the command that asked for it,
 so the wait is a question asked until a different boot is answered,
 and each answer ends before the next one is asked.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @param before - the boot the request was sent in

 @param deadline - when the wait stops asking

 @returns the boot id the guest answered from, which differs from `before`

 @throws GuestDriverError naming both boots when the guest still answers from the boot before the request, or when it
 answered nothing at all inside the deadline

 @example
 ```ts
 await waitForANewBoot({ chosen, backend, before, deadline: Date.now() + 600_000 });
 ```
 */
async function waitForANewBoot({
  chosen,
  backend,
  before,
  deadline,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly before: string;
  readonly deadline: number;
},): Promise<string> {
  /**
   Everything the guest answered.
   */
  const asked = await askedInTheGuest({
    chosen,
    backend,
    script: `cat /proc/sys/kernel/random/boot_id`,
    timeoutMilliseconds: questionMilliseconds,
  },);
  /**
   The boot the guest answered from, which is empty while it answers nothing at all.
   */
  const after: string = asked.status === 0 ? bootIdIn({ answer: asked.stdout, },) : '';
  if ((after !== '') && bootIdChanged({
    before,
    after,
  },))
    return after;
  if (Date.now() > deadline) {
    if (after !== '') {
      throw sameBootRefusal({
        name: chosen.name,
        before,
        after,
      },);
    }
    /**
     The last thing the call wrote.
     */
    const said = asked.stderr
      .trim();
    throw new GuestDriverError(
      `guest '${chosen.name}' did not answer within ${String(rebootTimeoutMilliseconds,)} ms of its reboot: ${said}`,
    );
  }
  await wait(pollMilliseconds,);
  return await waitForANewBoot({
    chosen,
    backend,
    before,
    deadline,
  },);
}

/**
 The line that names the modules the guest's boot loaded, and what the kernel's index resolves for each name.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @returns the guest's own line

 @example
 ```ts
 await theBootsModules({ chosen, backend });
 ```
 */
async function theBootsModules({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<string> {
  /**
   Everything the guest answered.
   */
  const asked = await askedInTheGuest({
    chosen,
    backend,
    script: cloneAndModuleLine({ modulesOnly: true, },),
    timeoutMilliseconds: questionMilliseconds,
  },);
  /**
   What the answer said, read once.
   */
  const said = readCloneAndModuleAnswer({ answer: asked.stdout, },);
  return said.modules;
}

/**
 Ask the guest to reboot, wait until it answers from a different boot, and print the two boot ids and the loaded
 modules.

 The request carries the backend's root words, because a rented machine runs its commands as the image's own account and
 its manager refuses a reboot that account asks for on its own. A reboot ends the command that asked for it, so the
 request is sent for its status rather than for its answer; what proves the machine rebooted is the boot id it answers
 with afterwards, which is a different value. A whole boot id names the machine, so only the first characters of each
 are printed.

 @param chosen - the run's guest and log folder

 @param backend - the backend the guest lives on

 @param logDirectory - the folder the request's own log is written in

 @throws GuestDriverError when the guest answers again on the boot the request was sent in, naming both boots

 @example
 ```ts
 await answerOfTheBoot({ chosen, backend, logDirectory: chosen.logDir });
 ```
 */
export async function answerOfTheBoot({
  chosen,
  backend,
  logDirectory,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly logDirectory: string;
},): Promise<void> {
  /**
   The boot the request is sent in, which the answer after it must differ from.
   */
  const before = await currentBootId({
    chosen,
    backend,
  },);
  /**
   The status the request exited with, which a reboot usually ends rather than answers, so it is not judged here.
   */
  const asked = await runStepCommand({
    logDirectory,
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      rebootRequestLine({
        name: chosen.name,
        backend,
      },),
    ],
    log: 'guest-step19-reboot.log',
    timeoutMilliseconds: rebootTimeoutMilliseconds,
  },);
  /**
   The boot the guest answered from once it was back, which differs from the boot before it.
   */
  const after = await waitForANewBoot({
    chosen,
    backend,
    before,
    deadline: Date.now() + rebootTimeoutMilliseconds,
  },);
  console.log(
    `STEP19-REBOOT asked-exit=${String(asked,)} before=${shownBootId({ bootId: before, },)} after=${shownBootId({ bootId: after, },)}`,
  );
  console.log(`STEP19-REBOOT ${await theBootsModules({
    chosen,
    backend,
  },)}`);
}
