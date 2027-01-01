/**
 Reading what the `aws` command prints about machines and what stands for them.

 The field names are those AWS CLI 2.37.9 printed on 2026-12-25 for the reads
 that need nothing to exist (images, networks, machines, launch templates,
 schedules); those of a machine, a fleet and an instance profile that does exist
 are from the response shapes the same CLI declares.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { AwsCallError, } from './failure.ts';
import {
  AWS_COMMAND_USER_TAG,
  AWS_ENDS_AT_TAG,
  AWS_REQUEST_TAG,
} from './machine-settings.ts';
import {
  at,
  listAt,
} from './records.ts';

//region Fields

/**
 A field that should be text.

 @param path - field names, outermost first

 @param value - parsed value

 @returns the text, or empty text
 */
function textAt({
  path,
  value,
}: {
  readonly path: readonly string[];
  readonly value: unknown;
},): string {
  /**
   What stands at the path.
   */
  const found = at({
    path,
    value,
  },);
  return ((typeof found) === 'string') ? found : '';
}

/**
 The value of one tag of a thing.

 @param key - tag's key

 @param value - parsed record holding `Tags`

 @returns the value, or empty text
 */
function tagOf({
  key,
  value,
}: {
  readonly key: string;
  readonly value: unknown;
},): string {
  /**
   The record's tags.
   */
  const rawTags: unknown = at({
    path: ['Tags',],
    value,
  },);
  /**
   The tags as a list, empty when there are none.
   */
  const tags: readonly unknown[] = Array.isArray(rawTags,) ? rawTags : [];
  /**
   The tag of this key.
   */
  const tag = tags.find(function sameKey(candidate: unknown,) {
    return isRecord(candidate,) && (candidate.Key === key);
  },);
  return textAt({
    path: ['Value',],
    value: tag,
  },);
}

/**
 The first field of each entry of a list that holds it as text.

 @param field - field of each entry

 @param key - list's field

 @param value - parsed answer

 @param what - the call, for the refusal

 @returns the texts

 @example
 ```ts
 textsOfList({ field: 'GroupId', key: 'SecurityGroups', value: answer, what: 'ec2 describe-security-groups' });
 ```
 */
export function textsOfList({
  field,
  key,
  value,
  what,
}: {
  readonly field: string;
  readonly key: string;
  readonly value: unknown;
  readonly what: string;
},): readonly string[] {
  return listAt({
    key,
    value,
    what,
  },)
    .flatMap(function textOfEntry(entry,) {
      /**
       The field of this entry.
       */
      const text = textAt({
        path: [field,],
        value: entry,
      },);
      return (text === '') ? [] : [text,];
    },);
}

//endregion Fields

//region Machines

/**
 One machine as Amazon reports it.

 @example
 ```ts
 const machine: AwsInstance = { id: 'i-0', name: 'dev', region: 'us-east-1', requestWord: '', spot: true, state: 'running', type: 'm7i.xlarge', zone: 'us-east-1a' };
 ```
 */
export type AwsInstance = {
  readonly id: string;
  /**
   Name without the mvm- prefix.
   */
  readonly name: string;
  readonly region: string;
  readonly state: string;
  /**
   Amazon's reason code for the machine's state change, when it gave one.
   */
  readonly stateReason?: string;
  readonly type: string;
  readonly zone: string;
  readonly spot: boolean;
  /**
   Word of the create that made it, or empty text.
   */
  readonly requestWord: string;
  readonly vcpus?: number;
  /**
   When mvm set it to end, or absent.
   */
  readonly endsAt?: string;
  /**
   Account a `run-commit` machine's command ran as, when one made it.
   */
  readonly commandUser?: string;
};

/**
 The machines an `ec2 describe-instances` answer lists.

 @param answer - parsed answer

 @param region - region asked

 @returns the machines

 @throws {@link AwsCallError} when the answer holds no reservations list

 @example
 ```ts
 instancesOf({ answer: { Reservations: [] }, region: 'us-east-1' }); // []
 ```
 */
export function instancesOf({
  answer,
  region,
}: {
  readonly answer: unknown;
  readonly region: string;
},): readonly AwsInstance[] {
  return listAt({
    key: 'Reservations',
    value: answer,
    what: 'ec2 describe-instances',
  },)
    .flatMap(function machinesOfReservation(reservation,) {
      return listAt({
        key: 'Instances',
        value: reservation,
        what: 'ec2 describe-instances',
      },)
        .flatMap(function machineOf(record,): readonly AwsInstance[] {
          /**
           Amazon's id of the machine.
           */
          const id = textAt({
            path: ['InstanceId',],
            value: record,
          },);
          /**
           The name mvm tagged it with.
           */
          const fullName = tagOf({
            key: 'Name',
            value: record,
          },);
          if ((id === '') || (!fullName.startsWith(VM_PREFIX,)))
            return [];
          /**
           Cores of the machine.
           */
          const cores = at({
            path: [
              'CpuOptions',
              'CoreCount',
            ],
            value: record,
          },);
          /**
           Threads of each core.
           */
          const threads = at({
            path: [
              'CpuOptions',
              'ThreadsPerCore',
            ],
            value: record,
          },);
          /**
           The end mvm tagged it with.
           */
          const endsAt = tagOf({
            key: AWS_ENDS_AT_TAG,
            value: record,
          },);
          /**
           Amazon's reason code for the state change, empty when absent.
           */
          const stateReason = textAt({
            path: [
              'StateReason',
              'Code',
            ],
            value: record,
          },);
          /**
           Account a `run-commit` command ran as, empty when not tagged.
           */
          const commandUser = tagOf({
            key: AWS_COMMAND_USER_TAG,
            value: record,
          },);
          return [{
            ...((commandUser === '') ? {} : { commandUser, }),
            ...((endsAt === '') ? {} : { endsAt, }),
            id,
            name: fullName.slice(VM_PREFIX.length,),
            region,
            requestWord: tagOf({
              key: AWS_REQUEST_TAG,
              value: record,
            },),
            spot: textAt({
              path: ['InstanceLifecycle',],
              value: record,
            },) === 'spot',
            state: textAt({
              path: [
                'State',
                'Name',
              ],
              value: record,
            },),
            ...((stateReason === '') ? {} : { stateReason, }),
            type: textAt({
              path: ['InstanceType',],
              value: record,
            },),
            ...((((typeof cores) === 'number') && ((typeof threads) === 'number'))
              ? { vcpus: cores * threads, }
              : {}),
            zone: textAt({
              path: [
                'Placement',
                'AvailabilityZone',
              ],
              value: record,
            },),
          },];
        },);
    },);
}

//endregion Machines

//region Fleet

/**
 One thing an instant fleet could not do, in Amazon's code and words.
 */
export type AwsFleetRefusal = {
  readonly code: string;
  readonly message: string;
};

/**
 What one `ec2 create-fleet` of one machine answered.
 */
export type AwsFleetOutcome = {
  /**
   Id of the machine made, or empty text when none was.
   */
  readonly instanceId: string;
  /**
   Its type, or empty text.
   */
  readonly instanceType: string;
  readonly refusals: readonly AwsFleetRefusal[];
};

/**
 What an `ec2 create-fleet` answer of type `instant` says it made and refused.

 @param answer - parsed answer

 @returns the machine made, if one was, and every refusal

 @throws {@link AwsCallError} when the answer holds neither list

 @example
 ```ts
 fleetOutcomeOf({ Errors: [], Instances: [{ InstanceIds: ['i-0'], InstanceType: 'm7i.xlarge' }] });
 ```
 */
export function fleetOutcomeOf(answer: unknown,): AwsFleetOutcome {
  /**
   Machines made, grouped by what they were made from.
   */
  const made = listAt({
    key: 'Instances',
    value: answer,
    what: 'ec2 create-fleet',
  },);
  /**
   The group of the one machine asked for.
   */
  const group = made.find(function holdsAnId(entry,) {
    /**
     Ids of this group.
     */
    const ids = at({
      path: ['InstanceIds',],
      value: entry,
    },);
    return Array.isArray(ids,) && (ids.length > 0);
  },);
  /**
   Ids of that group.
   */
  const ids = at({
    path: ['InstanceIds',],
    value: group,
  },);
  /**
   Its first id.
   */
  const first: unknown = Array.isArray(ids,) ? ids[0] : undefined;
  /**
   Refusals, which an answer with a machine may carry too.
   */
  const errors = at({
    path: ['Errors',],
    value: answer,
  },);
  return {
    instanceId: ((typeof first) === 'string') ? first : '',
    instanceType: textAt({
      path: ['InstanceType',],
      value: group,
    },),
    refusals: (Array.isArray(errors,) ? errors : [])
      .map(function refusalOf(entry: unknown,): AwsFleetRefusal {
        return {
          code: textAt({
            path: ['ErrorCode',],
            value: entry,
          },),
          message: textAt({
            path: ['ErrorMessage',],
            value: entry,
          },),
        };
      },),
  };
}

//endregion Fleet

//region Standing things

/**
 The newest of the images an `ec2 describe-images` answer lists.

 @param answer - parsed answer

 @returns its id, or empty text when the answer lists none

 @throws {@link AwsCallError} when the answer holds no list of images

 @example
 ```ts
 newestImageOf({ Images: [] }); // ''
 ```
 */
export function newestImageOf(answer: unknown,): string {
  /**
   The newest image seen.
   */
  const newest = listAt({
    key: 'Images',
    value: answer,
    what: 'ec2 describe-images',
  },)
    .reduce<{
      readonly id: string;
      readonly created: string;
    }>(
    function newer(
      held,
      image,
    ) {
        /**
         When this image was made, as ISO 8601 text, which orders as text.
         */
      const created = textAt({
        path: ['CreationDate',],
        value: image,
      },);
      return (created > held.created)
        ? {
          created,
          id: textAt({
            path: ['ImageId',],
            value: image,
          },),
        }
        : held;
    },
    {
      created: '',
      id: '',
    },
    );
  return newest.id;
}

/**
 A required text field of an answer.

 @param path - field names

 @param value - parsed answer

 @param what - the call, for the refusal

 @returns the text

 @throws {@link AwsCallError} when the answer does not carry it

 @example
 ```ts
 requiredText({ path: ['GroupId'], value: { GroupId: 'sg-0' }, what: 'ec2 create-security-group' });
 ```
 */
export function requiredText({
  path,
  value,
  what,
}: {
  readonly path: readonly string[];
  readonly value: unknown;
  readonly what: string;
},): string {
  /**
   The text at the path.
   */
  const text = textAt({
    path,
    value,
  },);
  if (text === '')
    throw new AwsCallError(`aws ${what} answered no ${path.join('.',)}`,);
  return text;
}

//endregion Standing things
