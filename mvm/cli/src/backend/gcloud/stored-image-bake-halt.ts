/**
 Waiting until the guest of one dev-tools bake machine has halted.

 The bake's image needs a boot disk nothing writes to, and the machine needs the
 end Compute Engine gave it at its create. Stopping the machine gives the first
 and takes the second: "if you or Compute Engine stop or suspend the VM, then
 Compute Engine releases the VM's compute resources back to the zone and clears
 the termination timestamp"
 (`https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime`, read
 2026-12-23). A guest told to halt runs the same shutdown as one told to power
 off: `systemd-shutdown` "will try to unmount all remaining file systems (or at
 least remount them read-only)" (`man systemd-halt.service`, systemd 262). It
 then halts its processors without asking to be powered off, so the machine
 stays `RUNNING` and keeps its end. A report of that on Compute Engine:
 `https://stackoverflow.com/questions/58117449` (read 2026-12-23).

 The machine's state says nothing about the guest, so the kernel's last line on
 the serial console is what is waited for.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  DELETE_TIMEOUT_MS,
  LIST_TIMEOUT_MS,
} from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { maskGcloudText, } from './masking.ts';
import { gcloudSshReadyPollMs, } from './run-commit-ssh-ready.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import { throwIfAborted, } from './stored-image-bake-failure.ts';

//region Constants

/**
 Text the Linux kernel prints when it has halted: `pr_emerg("System halted\\n")`
 in `kernel_halt`, under the `reboot: ` prefix of `kernel/reboot.c`.
 `systemd-shutdown` has remounted the file systems read-only before it asks the
 kernel to halt.
 */
const GUEST_HALTED_CONSOLE_TEXT: string = 'reboot: System halted';

//endregion Constants

//region Waiting

/**
 Reads the bake machine's first serial port until the kernel says it halted.

 @param fullName - full bake machine name

 @param pollMs - delay between reads

 @param project - project the commands run in

 @param rl - logger the wait reports through

 @param signal - abort signal that stops the wait

 @param timeoutMs - longest the guest may take to halt, the bound a stop of the machine has

 @param zone - zone the bake machine stands in

 @throws Error when the console has not said so by the deadline, or the bake is interrupted

 @example
 ```ts
 await waitForBakeMachineHalt({ fullName, project, rl, zone });
 ```
 */
export async function waitForBakeMachineHalt({
  fullName,
  pollMs = gcloudSshReadyPollMs(),
  project,
  rl,
  signal,
  timeoutMs = DELETE_TIMEOUT_MS,
  zone,
}: {
  readonly fullName: string;
  readonly pollMs?: number;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly timeoutMs?: number;
  readonly zone: string;
},): Promise<void> {
  rl.info(`waiting for the bake machine ${fullName} to halt before making its image`,);
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    /**
     What reading the serial console answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded console read at a time
    const answer = await runGcloud({
      args: [
        'compute',
        'instances',
        'get-serial-port-output',
        fullName,
        '--port=1',
        `--zone=${zone}`,
        ...project.projectArgs,
      ],
      deadlineMs: LIST_TIMEOUT_MS,
      formatJson: false,
      ...((signal === undefined) ? {} : { signal, }),
    },);
    throwIfAborted({
      ...((signal === undefined) ? {} : { signal }),
      step: 'waiting for the bake machine to halt',
    },);
    /**
     Whether the console could be read.
     */
    const read = (!answer.timedOut) && (answer.status === 0);
    /**
     What the console holds, or empty text when it could not be read.
     */
    const consoleText = read ? answer.stdout : '';
    if (consoleText.includes(GUEST_HALTED_CONSOLE_TEXT,))
      return;
    if (Date.now() >= deadline) {
      /**
       Why the last read did not end the wait; never the console's own text.
       */
      const last = read
        ? 'the console was read and did not say so'
        : `reading the console failed: ${
          maskGcloudText({
            project: project.id,
            text: answer.stderr
              .trim(),
          },)
        }`;
      throw new Error(
        `the bake machine ${fullName} did not report on its serial console that it had halted within ${
          String(timeoutMs,)
        }ms, so its disk may still be written to and no image was made; ${last}`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between console reads
    await wait(pollMs,);
  }
}

//endregion Waiting
