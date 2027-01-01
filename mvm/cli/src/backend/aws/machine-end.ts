/**
 The end of an AWS machine, held twice because EC2 has no setting that deletes a
 machine after a time: a timer inside it that shuts it down, which the launch
 template makes a termination, and a one-time schedule at Amazon's scheduler
 that terminates it even when its system hangs. The schedule deletes itself once
 it has run.

 @module
 */

import {
  OPEN_KVM_RULE,
  OPEN_KVM_RULE_PATH,
} from '../kvm-device-open-to-every-account.ts';
import { AwsCallError, } from './failure.ts';
import {
  AWS_SCHEDULER_ROLE,
} from './machine-settings.ts';
import { textsOfList, } from './machine-answers.ts';
import { isRefusedWith, } from './aws-call-refusals.ts';
import {
  tellWriteAws,
  writeAws,
} from './write-aws.ts';
import { readAws, } from './read-aws.ts';
import { VM_PREFIX, } from '../../config.ts';

//region Duration

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Seconds in one hour.
 */
const SECONDS_PER_HOUR = 3_600;

/**
 Seconds in one day.
 */
const SECONDS_PER_DAY = 86_400;

/**
 Seconds one unit of a duration holds, largest first, which is the order a
 duration writes them in.
 */
const UNIT_SECONDS: readonly (readonly [
  string,
  number,
])[] = [
  [
    'd',
    SECONDS_PER_DAY,
  ],
  [
    'h',
    SECONDS_PER_HOUR,
  ],
  [
    'm',
    SECONDS_PER_MINUTE,
  ],
  [
    's',
    1,
  ],
];

/**
 Seconds in a duration written as Google Cloud's `--max-run-duration` takes it,
 such as `30m` or `1d2h3m4s`, so that one word means the same on both backends.

 @param text - duration

 @returns seconds, more than zero

 @throws Error when it is not such a duration

 @example
 ```ts
 durationSeconds('1d2h'); // 93_600
 ```
 */
export function durationSeconds(text: string,): number {
  /**
   Text without surrounding space.
   */
  const trimmed = text.trim();
  /**
   What the reading holds: the seconds so far, the digits not yet counted and
   the first unit still allowed.
   */
  const read: {
    seconds: number;
    digits: string;
    nextUnit: number;
    valid: boolean;
  } = {
    digits: '',
    nextUnit: 0,
    seconds: 0,
    valid: trimmed !== '',
  };
  for (const c of trimmed) {
    if ((c >= '0') && (c <= '9')) {
      read.digits += c;
      continue;
    }
    /**
     Which unit the character names, among those still allowed.
     */
    const unit = UNIT_SECONDS.findIndex(function isUnit(
      [name,],
      index,
    ) {
      return (name === c) && (index >= read.nextUnit);
    },);
    if ((unit === (-1)) || (read.digits === '')) {
      read.valid = false;
      break;
    }
    read.seconds += Number(read.digits,) * (UNIT_SECONDS[unit]?.[1] ?? 0);
    read.digits = '';
    read.nextUnit = unit + 1;
  }
  if ((!read.valid) || (read.digits !== '')
    || (!(read.seconds > 0))) {
    throw new Error(
      `--delete-after takes a duration such as 30m or 1d2h3m4s, units from days down to seconds, and was given "${text}"`,
    );
  }
  return read.seconds;
}

//endregion Duration

//region Inside the machine

/**
 An instant as systemd and the scheduler take it, in UTC without fraction.

 @param instant - ISO 8601 instant ending in Z

 @returns `YYYY-MM-DDTHH:MM:SS`
 */
function toSeconds(instant: string,): string {
  return instant.slice(
    0,
    'YYYY-MM-DDTHH:MM:SS'.length,
  );
}

/**
 The cloud-init text a machine starts with: the key this computer reaches it
 with, and the timer that shuts it down, by the time since it started and by the
 clock, whichever comes first.

 @param afterSeconds - seconds from start to end

 @param endsAt - instant of the end, ISO 8601 in UTC

 @param openKvm - whether every account of the guest may open `/dev/kvm`

 @param publicKey - public key line

 @returns the text

 @example
 ```ts
 awsUserData({ afterSeconds: 60, endsAt: '2026-12-25T00:01:00.000Z', publicKey: 'ssh-ed25519 AAAA mvm' });
 ```
 */
export function awsUserData({
  afterSeconds,
  endsAt,
  openKvm = false,
  publicKey,
}: {
  readonly afterSeconds: number;
  readonly endsAt: string;
  readonly openKvm?: boolean;
  readonly publicKey: string;
},): string {
  return [
    '#cloud-config',
    'ssh_authorized_keys:',
    // A JSON string is a YAML string.
    `  - ${JSON.stringify(publicKey,)}`,
    ...((openKvm)
      ? [
        'bootcmd:',
        '  - |',
        `    echo '${OPEN_KVM_RULE}' > ${OPEN_KVM_RULE_PATH}`,
        '    udevadm control --reload',
        '    udevadm trigger --name-match=kvm || true',
      ]
      : []),
    'write_files:',
    '  - path: /etc/systemd/system/mvm-end.service',
    '    content: |',
    '      [Unit]',
    '      Description=mvm ends this machine',
    '      [Service]',
    '      Type=oneshot',
    '      ExecStart=/usr/bin/systemctl poweroff',
    '  - path: /etc/systemd/system/mvm-end.timer',
    '    content: |',
    '      [Unit]',
    '      Description=mvm ends this machine at its set time',
    '      [Timer]',
    `      OnBootSec=${String(afterSeconds,)}`,
    `      OnCalendar=${toSeconds(endsAt,)
      .replace(
      'T',
      ' ',
    )} UTC`,
    '      AccuracySec=1s',
    '      [Install]',
    '      WantedBy=timers.target',
    'runcmd:',
    '  - [systemctl, daemon-reload]',
    '  - [systemctl, enable, --now, mvm-end.timer]',
    '',
  ].join('\n',);
}

//endregion Inside the machine

//region At Amazon's scheduler

/**
 Characters of a machine's id that end its schedule's name.
 */
const ID_WORD_LENGTH = 8;

/**
 Start of the names of the schedules of one machine name.

 @param name - machine name

 @returns the words
 */
function scheduleStem(name: string,): string {
  return `${VM_PREFIX}${name}-`;
}

/**
 Name of the schedule that deletes one machine.

 @param instanceId - Amazon's id of the machine

 @param name - machine name

 @returns the schedule's name

 @example
 ```ts
 scheduleNameOf({ instanceId: 'i-0123456789abcdef0', name: 'dev' }); // 'mvm-dev-9abcdef0'
 ```
 */
export function scheduleNameOf({
  instanceId,
  name,
}: {
  readonly instanceId: string;
  readonly name: string;
},): string {
  return `${scheduleStem(name,)}${instanceId.slice(-ID_WORD_LENGTH,)}`;
}

/**
 The machine name a schedule's name was made for, or empty text for a name of
 another shape.

 @param schedule - schedule name

 @returns the machine name

 @example
 ```ts
 machineOfSchedule('mvm-dev-9abcdef0'); // 'dev'
 ```
 */
export function machineOfSchedule(schedule: string,): string {
  return schedule.startsWith(VM_PREFIX,)
    ? schedule.slice(
      VM_PREFIX.length,
      -(ID_WORD_LENGTH + 1),
    )
    : '';
}

/**
 Sets the time Amazon's scheduler terminates a machine at.

 @param endsAt - instant, ISO 8601 in UTC

 @param instanceId - the machine

 @param name - its name

 @param region - its region

 @param roleArn - role the scheduler takes, never printed

 @returns the schedule's name

 @throws {@link AwsCallError} when Amazon refuses

 @example
 ```ts
 await createEndSchedule({ endsAt, instanceId, name: 'dev', region: 'us-east-1', roleArn });
 ```
 */
export async function createEndSchedule({
  endsAt,
  instanceId,
  name,
  region,
  roleArn,
}: {
  readonly endsAt: string;
  readonly instanceId: string;
  readonly name: string;
  readonly region: string;
  readonly roleArn: string;
},): Promise<string> {
  /**
   Name of the schedule.
   */
  const schedule = scheduleNameOf({
    instanceId,
    name,
  },);
  if (!roleArn.endsWith(`/${AWS_SCHEDULER_ROLE}`,))
    throw new AwsCallError(`the ARN of ${AWS_SCHEDULER_ROLE} could not be told from the instance profile's: run mvm --backend aws leftovers to see the roles, remove the standing roles in the AWS console, and create again`,);
  await writeAws({
    args: [
      'scheduler',
      'create-schedule',
      '--name',
      schedule,
      '--schedule-expression',
      `at(${toSeconds(endsAt,)})`,
      '--schedule-expression-timezone',
      'UTC',
      '--flexible-time-window',
      JSON.stringify({ Mode: 'OFF', },),
      '--action-after-completion',
      'DELETE',
      '--target',
      JSON.stringify({
        Arn: 'arn:aws:scheduler:::aws-sdk:ec2:terminateInstances',
        Input: JSON.stringify({ InstanceIds: [instanceId,], },),
        RoleArn: roleArn,
      },),
    ],
    region,
  },);
  return schedule;
}

/**
 Removes one schedule. One that already ran has removed itself, which is as
 asked.

 @param region - its region

 @param schedule - its name

 @returns whether it stood

 @example
 ```ts
 await deleteEndSchedule({ region: 'us-east-1', schedule: 'mvm-dev-9abcdef0' });
 ```
 */
export async function deleteEndSchedule({
  region,
  schedule,
}: {
  readonly region: string;
  readonly schedule: string;
},): Promise<boolean> {
  try {
    await tellWriteAws({
      args: [
        'scheduler',
        'delete-schedule',
        '--name',
        schedule,
      ],
      region,
    },);
    return true;
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'ResourceNotFoundException',
      error,
    },))
      throw error;
    return false;
  }
}

/**
 Names of the schedules mvm made in a region.

 @param region - region asked

 @returns the names

 @example
 ```ts
 const schedules = await awsSchedules('us-east-1');
 ```
 */
export async function awsSchedules(region: string,): Promise<readonly string[]> {
  return textsOfList({
    field: 'Name',
    key: 'Schedules',
    value: await readAws({
      args: [
        'scheduler',
        'list-schedules',
        '--name-prefix',
        VM_PREFIX,
      ],
      region,
    },),
    what: 'scheduler list-schedules',
  },);
}

//endregion At Amazon's scheduler
