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

import type {
  Backend,
  BackendKind,
} from './backend/types.ts';
import { MACHINE_MAY_STILL_STAND_EXIT_STATUS, } from './machine-may-still-stand.ts';
import { providerNeedsOfRunCommit, } from './backend/run-commit/provider-needs-of-run-commit.ts';
import { refuseANeedTheProviderLacks, } from './backend/which-providers-meet-a-need.ts';
import type { MvmArgs, } from './index-parsers.ts';

/**
 Backends whose provider rents machines that can be taken away.
 */
const KINDS_THAT_LOSE_MACHINES = [
  'auto',
  'aws',
  'beam',
  'gcloud',
] as const;

/**
 The parsed arguments of one `run-commit`, narrowed to that command.
 */
type RunCommitArgs = Extract<MvmArgs, { cmd: 'runCommit'; }>;

/**
 Runs one command line on the selected backend and sets the process exit code.

 @param args - parsed command: optional image, machine name, floors and words

 @param backend - selected backend, which must implement `runCommit`

 @param host - host alias the command named, when any

 @param kind - backend kind the command line named

 @throws Error when the selected backend does not implement `runCommit`, names an unsupported image, or asks another backend for a Windows machine

 @example
 ```ts
 await runCommitInAMachine({ args: { cmd: 'runCommit', words: ['true'] }, backend, host: 'x13-win', kind: 'hyper-v' });
 ```
 */
export async function runCommitInAMachine({
  args,
  backend,
  host,
  kind,
}: {
  readonly args: RunCommitArgs;
  readonly backend: Backend;
  readonly host?: string;
  readonly kind: BackendKind;
},): Promise<void> {
  if (args.image !== undefined) {
    if (args.image !== 'windows') {
      throw new Error(`mvm run-commit does not support --image "${args.image}": leave out --image for a Linux machine, or use --image windows on --backend hyper-v`,);
    }
    if (kind !== 'hyper-v') {
      throw new Error(`mvm run-commit --image windows runs only on the hyper-v backend: select one with --backend hyper-v; the ${kind} backend has no Windows run-commit machine`,);
    }
  }
  refuseANeedTheProviderLacks({
    ...(args.image === undefined ? {} : { image: args.image, }),
    needs: await providerNeedsOfRunCommit({
      ...(args.addedNeeds === undefined ? {} : { addedNeeds: args.addedNeeds, }),
      ...(args.needs === undefined ? {} : { needs: args.needs, }),
      root: process.cwd(),
      words: args.words,
    },),
    provider: kind,
  },);
  if (backend.runCommit === undefined) {
    throw new Error(
      'mvm run-commit runs on the aws, beam, gcloud, hyper-v, libvirt, utm and auto backends: select one with --backend aws, --backend beam, --backend gcloud, --backend hyper-v, --backend libvirt, --backend utm, --backend auto or MVM_BACKEND naming one of them',
    );
  }
  if ((args.againWhenTakenAway === true)
    && (!(KINDS_THAT_LOSE_MACHINES as readonly string[]).includes(kind,))) {
    throw new Error(`mvm run-commit --again-when-taken-away is refused on the ${kind} backend: nobody takes away its machines, so the command could never start again elsewhere`,);
  }
  /**
   The command's own exit status and whether its ephemeral machine is confirmed gone.
   */
  const outcome = await backend.runCommit({
    ...(args.addedNeeds === undefined ? {} : { addedNeeds: args.addedNeeds, }),
    ...((args.againWhenTakenAway === true) ? { againWhenTakenAway: true, } : {}),
    ...(args.asNormalUser === undefined ? {} : { asNormalUser: args.asNormalUser, }),
    ...(args.commit === undefined ? {} : { commit: args.commit, }),
    ...(args.image === undefined ? {} : { image: args.image, }),
    ...((args.keepNoDisk === true) ? { keepNoDisk: true, } : {}),
    ...(args.name === undefined ? {} : { name: args.name, }),
    ...((host === undefined) || (host === '') ? {} : { host, }),
    ...(args.location === undefined ? {} : { location: args.location, }),
    ...(args.needs === undefined ? {} : { needs: args.needs, }),
    ...(args.prefix === undefined ? {} : { prefix: args.prefix, }),
    ...((args.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    ...(args.pull === undefined ? {} : { pull: args.pull, }),
    ...(args.push === undefined ? {} : { push: args.push, }),
    ...(args.quietReport === undefined ? {} : { quietReport: args.quietReport, }),
    ...(args.writeMachineName === undefined ? {} : { writeMachineName: args.writeMachineName, }),
    words: args.words,
  },);
  if (outcome.exitCode !== 0)
    process.exitCode = outcome.exitCode;
  else if (!outcome.machineGone)
    process.exitCode = MACHINE_MAY_STILL_STAND_EXIT_STATUS;
}
