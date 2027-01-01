/**
 The names, tags, limits and environment variables of an AWS machine: what mvm
 calls the things it makes in the account and what it reads about them.

 Every name starts with `mvm-` and every mark is the tag `mvm=true`, because the
 permissions the sign-in carries (`permissions/permission-set-inline-policy.json`)
 refuse anything else.

 @module
 */

import { parseToolCommand, } from '../../libvirt-tools.ts';
import { GCLOUD_ONE_COMMAND_DELETE_AFTER, } from '../one-command-delete-after.ts';
import {
  DEFAULT_LINUX_DISK_GIB,
  diskGiBArgument,
  NO_NUMBER,
} from '../size-request.ts';

//region Names in the account

/**
 Role a machine runs under, which lets Session Manager reach it, and the
 instance profile of the same name that carries it.
 */
export const AWS_MACHINE_ROLE = 'mvm-machine';

/**
 Inline policy of {@link AWS_MACHINE_ROLE}.
 */
export const AWS_MACHINE_POLICY = 'mvm-session-manager';

/**
 Role Amazon's scheduler runs under when it deletes a machine at its set time.
 */
export const AWS_SCHEDULER_ROLE = 'mvm-scheduler';

/**
 Inline policy of {@link AWS_SCHEDULER_ROLE}.
 */
export const AWS_SCHEDULER_POLICY = 'mvm-end-machines';

/**
 Managed policy, made by hand in the account, that bounds what any role mvm
 makes can do.
 */
export const AWS_BOUNDARY_POLICY = 'mvm-role-boundary';

/**
 Group of network rules of a region, which lets no connection in.
 */
export const AWS_SECURITY_GROUP = 'mvm-no-inbound';

/**
 Tag that marks what mvm made.
 */
export const AWS_MARK_TAG = 'mvm';

/**
 Value of {@link AWS_MARK_TAG}.
 */
export const AWS_MARK_VALUE = 'true';

/**
 Tag holding the time a machine is ended at, as an ISO 8601 instant.
 */
export const AWS_ENDS_AT_TAG = 'mvm-ends-at';

/**
 Tag holding a word of one create, by which a machine is found when Amazon's
 answer to the request was lost.
 */
export const AWS_REQUEST_TAG = 'mvm-request';

/**
 Tag holding the account a `run-commit` machine's command ran as.
 */
export const AWS_COMMAND_USER_TAG = 'mvm-command-user';

//endregion Names in the account

//region The machine

/**
 Account a command runs as in the machine, the default of Ubuntu's images.
 */
export const AWS_GUEST_ACCOUNT = 'ubuntu';

/**
 Canonical's publisher id at Amazon, which Ubuntu's own images carry
 (https://documentation.ubuntu.com/aws/en/latest/aws-how-to/instances/find-ubuntu-images/,
 and the answer of `ec2 describe-images --owners` read on 2026-12-25).
 */
export const AWS_UBUNTU_PUBLISHER = '099720109477';

/**
 Base image the Ubuntu AMI pattern names: Ubuntu 26.04 LTS amd64, read from
 Canonical's AWS documentation on 2026-12-31.
 */
export const AWS_UBUNTU_IMAGE_BASE: string = 'ubuntu-resolute-26.04-amd64';

/**
 Names of the Ubuntu 26.04 images, the release a Google Cloud machine boots, as
 `ec2 describe-images` answers them.
 */
export const AWS_UBUNTU_IMAGE_NAMES: string = `ubuntu/images/hvm-ssd-gp3/${AWS_UBUNTU_IMAGE_BASE}-server-*`;

/**
 Size of a machine's disk, the same as a Google Cloud machine's.
 */
export const AWS_DISK_GIB: number = DEFAULT_LINUX_DISK_GIB;

/**
 Disk size one AWS create asks Amazon for, in gibibytes.

 @param diskGiB - disk size the caller asked, or `undefined` when it asked none

 @returns the disk size asked, or {@link AWS_DISK_GIB} when none or less was asked

 @example
 ```ts
 awsDiskGiB(undefined); // 50
 awsDiskGiB(100); // 100
 ```
 */
export function awsDiskGiB(diskGiB?: number,): number {
  /**
   Disk size the value carried, or the sentinel for none.
   */
  const requested = diskGiBArgument(diskGiB,);
  return (requested === NO_NUMBER)
    ? AWS_DISK_GIB
    : Math.max(
      requested,
      AWS_DISK_GIB,
    );
}

/**
 After how long a machine is ended when the create names no time: the end a
 Google Cloud machine made for one command gets. EC2 has no such setting of its
 own, so mvm sets it twice, inside the machine and at Amazon's scheduler.
 */
export const AWS_DEFAULT_DELETE_AFTER: string = GCLOUD_ONE_COMMAND_DELETE_AFTER;

/**
 Longest a machine's name may be after `mvm-`: lowercase letters, digits and
 hyphens, at most 51 characters, because Amazon EventBridge Scheduler limits a
 schedule name to 64 characters and `mvm-`, a hyphen and eight characters of
 the machine's id take thirteen
 (`https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html`,
 read on 2026-12-25).
 */
export const AWS_MAX_NAME_LENGTH = 51;

/**
 Longest one `exec`, `push` or `pull` may take before mvm stops it: the time a
 machine has when its create names none, so that no command mvm cuts off could
 still have finished.
 */
export const AWS_EXEC_TIMEOUT_MS = 86_400_000;

//endregion The machine

//region Environment

/**
 Environment variable moving the folder that holds this backend's SSH keypair,
 known hosts and records of the machines it made.
 */
export const AWS_DATA_DIR_ENV = 'MVM_AWS_DATA_DIR';

/**
 Environment variable naming the command that runs `ssh`, as a JSON array.
 */
export const AWS_SSH_COMMAND_ENV = 'MVM_AWS_SSH_COMMAND';

/**
 Environment variable naming the command that runs `scp`, as a JSON array.
 */
export const AWS_SCP_COMMAND_ENV = 'MVM_AWS_SCP_COMMAND';

/**
 Environment variable naming the command that runs Amazon's Session Manager
 plugin, as a JSON array. The `aws` command finds the plugin on PATH by its own
 name, so this only changes what mvm looks for before it rents.
 */
export const AWS_SESSION_PLUGIN_ENV = 'MVM_AWS_SESSION_PLUGIN';

/**
 Environment variable naming the pause between two tries of something Amazon
 does not have ready yet, in milliseconds.
 */
export const AWS_RETRY_MS_ENV = 'MVM_AWS_RETRY_MS';

/**
 Environment variable naming how long a create waits for its new machine to
 answer, in milliseconds.
 */
export const AWS_REACH_DEADLINE_MS_ENV = 'MVM_AWS_REACH_DEADLINE_MS';

/**
 Pause between two tries when {@link AWS_RETRY_MS_ENV} names none. One try is a
 start of the `aws` command, which took 5 to 12 s on 2026-12-25 on the loaded
 computer this was written on.
 */
const DEFAULT_RETRY_MS = 10_000;

/**
 Wait for a new machine when {@link AWS_REACH_DEADLINE_MS_ENV} names none.
 */
const DEFAULT_REACH_DEADLINE_MS = 600_000;

/**
 A number of milliseconds from the environment.

 @param variable - variable read

 @param fallback - value when it is unset or blank

 @returns the number

 @throws Error when it is set and no whole number of milliseconds
 */
function millisecondsFrom({
  fallback,
  variable,
}: {
  readonly fallback: number;
  readonly variable: string;
},): number {
  /**
   Text of the variable.
   */
  const text = (process.env[variable] ?? '').trim();
  if (text === '')
    return fallback;
  /**
   The number it holds.
   */
  const value = Number(text,);
  if ((!Number.isInteger(value,)) || (value < 0))
    throw new Error(`${variable} holds no whole number of milliseconds: "${text}"`,);
  return value;
}

/**
 The pause between two tries.

 @returns milliseconds

 @example
 ```ts
 awsRetryMs(); // 10_000
 ```
 */
export function awsRetryMs(): number {
  return millisecondsFrom({
    fallback: DEFAULT_RETRY_MS,
    variable: AWS_RETRY_MS_ENV,
  },);
}

/**
 How long a create waits for its new machine to answer.

 @returns milliseconds

 @example
 ```ts
 awsReachDeadlineMs(); // 600_000
 ```
 */
export function awsReachDeadlineMs(): number {
  return millisecondsFrom({
    fallback: DEFAULT_REACH_DEADLINE_MS,
    variable: AWS_REACH_DEADLINE_MS_ENV,
  },);
}

/**
 The command a variable names, or one bare word.

 @param example - word run when the variable is unset

 @param variable - variable holding a JSON array of words

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is no JSON array of non-empty strings

 @example
 ```ts
 awsToolCommand({ example: 'ssh', variable: AWS_SSH_COMMAND_ENV }); // ['ssh']
 ```
 */
export function awsToolCommand({
  example,
  variable,
}: {
  readonly example: string;
  readonly variable: string;
},): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[variable] ?? '';
  if (value === '')
    return [example,];
  return parseToolCommand({
    example: JSON.stringify([example,],),
    value,
    variable,
  },);
}

//endregion Environment
