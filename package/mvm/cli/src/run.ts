import { ephemeralRun, } from './backend/ephemeral-run.ts';
import { clone, } from './clone.ts';
import { create, } from './create.ts';
import { destroy, } from './destroy.ts';
import { exec, } from './exec.ts';
import type { NetworkMode, } from './network-mode.ts';
import type { ScreenMode, } from './screen-mode.ts';
import type { RunOutcome, } from './backend/types.ts';

/**
 Creates an ephemeral libvirt VM, executes a command inside it, and destroys
 the VM. When `from` is provided, the VM is cloned from that source; otherwise
 a fresh VM is created from the base image.
 
 Delegates to the backend-neutral {@link ephemeralRun}, supplying the libvirt
 create/clone/destroy/exec operations, so teardown on interruption is handled
 in one shared place.
 
 @param words - words the caller gave, which become the line the guest's shell reads
 
 @param from - source VM to clone from (creates fresh VM when undefined)

 @param image - image a fresh VM is made from, or omitted for the default

 @param screen - whether a fresh VM gets a video card, or omitted for its family's default
 
 @param memoryGiB - least memory a fresh VM must have, in gibibytes
 
 @param network - Whether the guest gets a network device: `user` for QEMU user-mode
 networking, or `none` for a guest with no network device at all
 
 @param vcpus - fewest virtual CPUs a fresh VM must have
 
 @returns captured stdout, stderr, and exit code from the command, with the line naming the size of the machine it ran in
 
 @throws Error when VM creation, command execution, or cleanup fails
 
 @example
 ```ts
 const result = await run({ words: ['uname -a'] });
 // Creates a fresh VM, runs the command, destroys it
 
 const cloned = await run({ words: ['cat /etc/hostname'], from: 'dev-01' });
 // Clones from dev-01, runs the command, destroys the clone

 const offline = await run({ words: ['curl --max-time 5 https://example.com'], network: 'none' });
 // Runs in a guest with no network device, so the command cannot reach anything
 ```
 */
export function run(
  {
    from,
    image,
    measure,
    memoryGiB,
    network,
    screen,
    vcpus,
    words,
  }: {
    readonly from?: string;
    readonly image?: string;
    readonly measure?: boolean;
    readonly memoryGiB?: number;
    readonly network?: NetworkMode;
    readonly screen?: ScreenMode;
    readonly vcpus?: number;
    readonly words: readonly string[];
  },
): Promise<RunOutcome> {
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((image === undefined) ? {} : { image, }),
    ...((measure === undefined) ? {} : { measure, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...(network === undefined ? {} : { network, }),
    ...((screen === undefined) ? {} : { screen, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone,
      create,
      destroy,
      exec,
      kind: 'libvirt',
    },
  },);
}
