/**
 What `mvm run-commit` does with the arguments it parsed: hands the command line
 to the selected backend (Beam, Google Cloud, libvirt or the virtual provider,
 which orders the cheapest offer of the kind the job needs after this
 workstation while admitted), which streams the command's output, and ends the
 process with the command's own exit status.

 When the command succeeded and the destroy did not confirm the ephemeral machine
 gone, the status is the run's own, because the machine may still stand and bill.

 @module
 */

import type { Backend, } from './backend/types.ts';
import { MACHINE_MAY_STILL_STAND_EXIT_STATUS, } from './machine-may-still-stand.ts';
import type { MvmArgs, } from './index-parsers.ts';

/**
 The parsed arguments of one `run-commit`, narrowed to that command.
 */
type RunCommitArgs = Extract<MvmArgs, { cmd: 'runCommit'; }>;

/**
 Runs one command line on the selected backend and sets the process exit code.

 @param args - parsed command: optional machine name, floors and words

 @param backend - selected backend, which must implement `runCommit`

 @param host - host alias the command named, when any

 @throws Error when the selected backend does not implement `runCommit`

 @example
 ```ts
 await runCommitInAMachine({ args: { cmd: 'runCommit', words: ['true'] }, backend, host: 'x13-win' });
 ```
 */
export async function runCommitInAMachine({
  args,
  backend,
  host,
}: {
  readonly args: RunCommitArgs;
  readonly backend: Backend;
  readonly host?: string;
},): Promise<void> {
  if (backend.runCommit === undefined) {
    throw new Error(
      'mvm run-commit runs on the aws, beam, gcloud, hyper-v, libvirt, utm and auto backends: select one with --backend aws, --backend beam, --backend gcloud, --backend hyper-v, --backend libvirt, --backend utm, --backend auto or MVM_BACKEND naming one of them',
    );
  }
  /**
   The command's own exit status and whether its ephemeral machine is confirmed gone.
   */
  const outcome = await backend.runCommit({
    ...(args.name === undefined ? {} : { name: args.name, }),
    ...((host === undefined) || (host === '') ? {} : { host, }),
    ...(args.location === undefined ? {} : { location: args.location, }),
    ...(args.needs === undefined ? {} : { needs: args.needs, }),
    ...(args.prefix === undefined ? {} : { prefix: args.prefix, }),
    ...((args.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...(args.pull === undefined ? {} : { pull: args.pull, }),
    ...(args.quietReport === undefined ? {} : { quietReport: args.quietReport, }),
    words: args.words,
  },);
  if (outcome.exitCode !== 0)
    process.exitCode = outcome.exitCode;
  else if (!outcome.machineGone)
    process.exitCode = MACHINE_MAY_STILL_STAND_EXIT_STATUS;
}
