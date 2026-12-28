/**
 What the stand-in `aws` command answers about machines and what stands for
 them, kept as one file a thing in the case's state directory, so that calls
 running at once do not overwrite each other.

 The lines of a refusal are those AWS CLI 2.37.9 prints, and `NoSuchEntity` of
 `iam get-instance-profile` and `get-role-policy`, and the empty answers of the
 reads, are what Amazon answered on 2026-12-25. The shapes of a machine, a
 fleet, an instance profile and a role that exist, and every code a case makes
 Amazon refuse with, are from Amazon's documentation and the response shapes the
 CLI declares: no run here has seen them. Every value is made up.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

import { heldUntilReleased, } from '../../fixture.stand-in-hold.ts';
import type { MachineWorld, } from './fixture.aws-world.ts';

/**
 Made up, joined so that no file holds a number in an account's shape.
 */
export const STAND_IN_ACCOUNT: string = [
  '1234',
  '56789012',
].join('',);

/**
 Exit status the command gives a refusal of Amazon's.
 */
const REFUSED_STATUS = 254;

/**
 What one call answers: JSON to print, nothing, or a failure.
 */
export type StandInAnswer = {
  readonly json?: unknown;
  /**
   Words printed as they are, for an answer that is cut off.
   */
  readonly text?: string;
  readonly failure?: {
    readonly message: string;
    readonly status: number;
  };
};

/**
 One call about machines.
 */
export type MachineCall = {
  readonly argv: readonly string[];
  readonly operation: string;
  readonly region: string;
  readonly stateDirectory: string;
  readonly world: MachineWorld;
};

/**
 One machine the stand-in made.
 */
export type StandInMachine = {
  readonly id: string;
  readonly region: string;
  readonly type: string;
  readonly market: string;
  readonly state: string;
  readonly stateReason?: string;
  readonly spotStatus?: string;
  readonly tags: readonly {
    readonly Key: string;
    readonly Value: string;
  }[];
};

/**
 A refusal in the words the command prints.

 @param code - Amazon's code

 @param operation - Amazon's operation name

 @param words - Amazon's words

 @returns the answer
 */
function refusal({
  code,
  operation,
  words,
}: {
  readonly code: string;
  readonly operation: string;
  readonly words: string;
},): StandInAnswer {
  return {
    failure: {
      message: `An error occurred (${code}) when calling the ${operation} operation: ${words}`,
      status: REFUSED_STATUS,
    },
  };
}

/**
 The word after an option.

 @param argv - words of the call

 @param option - option

 @returns the word, or empty text
 */
function wordAfter({
  argv,
  option,
}: {
  readonly argv: readonly string[];
  readonly option: string;
},): string {
  /**
   Where the option stands.
   */
  const index = argv.indexOf(option,);
  return (index === (-1)) ? '' : argv[index + 1] ?? '';
}

/**
 The words after an option up to the next option.

 @param argv - words of the call

 @param option - option

 @returns the words
 */
function wordsAfter({
  argv,
  option,
}: {
  readonly argv: readonly string[];
  readonly option: string;
},): readonly string[] {
  /**
   Where the option stands.
   */
  const index = argv.indexOf(option,);
  if (index === (-1))
    return [];
  /**
   Words after it.
   */
  const rest = argv.slice(index + 1,);
  /**
   Where the next option stands.
   */
  const next = rest.findIndex(function isOption(word,) {
    return word.startsWith('--',);
  },);
  return (next === (-1)) ? rest : rest.slice(
    0,
    next,
  );
}

/**
 Marks that no file of the state stood at the path.
 */
const NOT_STORED: unique symbol = Symbol('stand-in state file absent');

/**
 Reads a file of the state.

 @param path - file

 @returns its parsed JSON, or {@link NOT_STORED} when there is none
 */
async function stored(path: string,): Promise<{ readonly value: unknown; } | typeof NOT_STORED> {
  try {
    /**
     Parsed text.
     */
    const value: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    return { value, };
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return NOT_STORED;
    throw error;
  }
}

/**
 Tags read from a value, ignoring entries of no tag's shape.

 @param value - parsed value

 @returns the tags
 */
function tagsFrom(value: unknown,): readonly {
  readonly Key: string;
  readonly Value: string
}[] {
  if (!isUnknownArray(value,))
    return [];
  return value.flatMap(function tagOf(tag,) {
    return isRecord(tag,) && ((typeof tag.Key) === 'string')
      && ((typeof tag.Value) === 'string')
      ? [{
        Key: tag.Key,
        Value: tag.Value,
      },]
      : [];
  },);
}

/**
 Roles read from an instance profile record, ignoring entries of no name's shape.

 @param value - parsed profile

 @returns the role names
 */
function rolesFrom(value: unknown,): readonly string[] {
  if ((!isRecord(value,)) || (!isUnknownArray(value.roles,)))
    return [];
  /**
   Roles the profile carries.
   */
  const { roles, } = value;
  return roles.filter(function isName(name,): name is string {
    return (typeof name) === 'string';
  },);
}

/**
 One machine read from the state, refusing a value that is not one.

 @param value - parsed value

 @returns the machine

 @throws Error when the value does not have a machine's shape
 */
function machineFrom(value: unknown,): StandInMachine {
  if ((!isRecord(value,))
    || ((typeof value.id) !== 'string')
    || ((typeof value.market) !== 'string')
    || ((typeof value.region) !== 'string')
    || ((typeof value.state) !== 'string')
    || ((typeof value.type) !== 'string')) {
    throw new Error('the stand-in holds a machine of no machine\'s shape',);
  }
  return {
    id: value.id,
    market: value.market,
    region: value.region,
    state: value.state,
    ...((typeof value.stateReason) === 'string' ? { stateReason: value.stateReason, } : {}),
    ...((typeof value.spotStatus) === 'string' ? { spotStatus: value.spotStatus, } : {}),
    tags: tagsFrom(value.tags,),
    type: value.type,
  };
}

/**
 Writes a file of the state.

 @param path - file

 @param value - what it holds
 */
async function keep({
  path,
  value,
}: {
  readonly path: string;
  readonly value: unknown;
},): Promise<void> {
  await mkdir(
    join(
      path,
      '..',
    ),
    { recursive: true, },
  );
  await writeFile(
    path,
    JSON.stringify(value,),
  );
}

/**
 Names of the files of a folder of the state.

 @param folder - folder

 @returns the names, sorted

 @example
 ```ts
 const names = await filesIn(stateDirectory);
 ```
 */
export async function filesIn(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Sets the state of every machine the stand-in holds, as Amazon ending or taking
 back a machine does.

 @param state - new state

 @param stateDirectory - case's state

 @example
 ```ts
 await setStandInMachinesState({ state: 'shutting-down', stateDirectory: state });
 ```
 */
export async function setStandInMachinesState({
  state,
  stateDirectory,
  ...reasons
}: {
  readonly state: string;
  readonly stateDirectory: string;
  readonly spotStatus?: string;
  readonly stateReason?: string;
},): Promise<void> {
  await Promise.all((await standInMachines(stateDirectory,)).map(function change(machine,) {
    return keep({
      path: join(
        stateDirectory,
        'machines',
        machine.id,
      ),
      value: {
        ...machine,
        ...reasons,
        state,
      },
    },);
  },),);
}

/**
 Every machine the stand-in holds.

 @param stateDirectory - case's state

 @returns the machines, terminated ones too

 @example
 ```ts
 const machines = await standInMachines(state);
 ```
 */
export async function standInMachines(stateDirectory: string,): Promise<readonly StandInMachine[]> {
  /**
   Folder of the machines.
   */
  const folder = join(
    stateDirectory,
    'machines',
  );
  return await Promise.all((await filesIn(folder,)).map(async function read(file,) {
    /**
     File read.
     */
    const held = await stored(join(
      folder,
      file,
    ),);
    if (held === NOT_STORED)
      throw new Error(`the stand-in holds no machine at ${file}`,);
    return machineFrom(held.value,);
  },),);
}

/**
 How many times a call was counted before, counting this one.

 @param stateDirectory - case's state

 @param what - what is counted

 @returns the number of this time, from one
 */
async function count({
  stateDirectory,
  what,
}: {
  readonly stateDirectory: string;
  readonly what: string;
},): Promise<number> {
  /**
   Folder of the marks.
   */
  const folder = join(
    stateDirectory,
    'counted',
    what,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  for (let time = 1; ; time += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- the first free number is taken
      await writeFile(
        join(
          folder,
          String(time,),
        ),
        '',
        { flag: 'wx', },
      );
      return time;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'EEXIST')))
        throw error;
    }
  }
}

/**
 Whether a machine passes one filter word of `describe-instances`.

 @param filter - `Name=…,Values=…`

 @param machine - machine

 @returns whether it passes
 */
function passes({
  filter,
  machine,
}: {
  readonly filter: string;
  readonly machine: StandInMachine;
},): boolean {
  /**
   The filter's name and its values.
   */
  const [
    name = '',
    values = '',
  ] = filter.slice('Name='.length,)
    .split(',Values=',);
  /**
   Values accepted.
   */
  const accepted = values.split(',',);
  if (name === 'instance-state-name')
    return accepted.includes(machine.state,);
  if (name === 'instance-id')
    return accepted.includes(machine.id,);
  if (name.startsWith('tag:',)) {
    return machine.tags
      .some(function carries(tag,) {
        return (tag.Key === name.slice('tag:'.length,)) && accepted.includes(tag.Value,);
      },);
  }
  return false;
}

/**
 Makes the machine a fleet request asks for, or refuses as the case says.

 @param argv - words of the call

 @param region - region asked

 @param stateDirectory - case's state

 @param world - what the case says of machines

 @returns the answer
 */
async function createFleet({
  argv,
  region,
  stateDirectory,
  world,
}: MachineCall,): Promise<StandInAnswer> {
  /**
   How the machine would be rented.
   */
  const capacity: unknown = JSON.parse(wordAfter({
    argv,
    option: '--target-capacity-specification',
  },),);
  /**
   Spot or on demand.
   */
  const market = isRecord(capacity,) ? String(capacity.DefaultTargetCapacityType,) : '';
  if ((await count({
    stateDirectory,
    what: 'fleet',
  },)) <= (world.profileUnknownTimes ?? 0)) {
    return refusal({
      code: 'InvalidParameterValue',
      operation: 'CreateFleet',
      words: 'Value (mvm-machine) for parameter iamInstanceProfile.name is invalid. Invalid IAM Instance Profile name',
    },);
  }
  /**
   Code this region and market refuse with, when they do.
   */
  const code = world.fleet
    ?.[`${region} ${market}`];
  if (code !== undefined) {
    return {
      json: {
        Errors: [{
          ErrorCode: code,
          ErrorMessage: `the stand-in refuses with ${code}`,
          Lifecycle: market,
        },],
        FleetId: 'fleet-0',
        Instances: [],
      },
    };
  }
  /**
   What the request names.
   */
  const configs: unknown = JSON.parse(wordAfter({
    argv,
    option: '--launch-template-configs',
  },),);
  /**
   The one configuration.
   */
  const [config] = isUnknownArray(configs,) ? configs : [];
  /**
   Template the configuration names.
   */
  const templateId = isRecord(config,) && isRecord(config.LaunchTemplateSpecification,)
    && ((typeof config.LaunchTemplateSpecification
      .LaunchTemplateId) === 'string')
    ? config.LaunchTemplateSpecification
      .LaunchTemplateId
    : '';
  /**
   File of the template.
   */
  const templateFile = await stored(join(
    stateDirectory,
    'templates',
    region,
    templateId,
  ),);
  /**
   Data of the template.
   */
  const templateData = (templateFile === NOT_STORED) ? {} : (isRecord(templateFile.value,) && isRecord(templateFile.value
    .data,))
    ? templateFile.value
      .data
    : {};
  /**
   Tags of the machine in that template.
   */
  const tagSpecifications = isUnknownArray(templateData.TagSpecifications,)
    ? templateData.TagSpecifications
    : [];
  /**
   Machine's tags.
   */
  const machineTags = tagSpecifications.flatMap(function tagsOf(entry,) {
    return isRecord(entry,) && (entry.ResourceType === 'instance')
      ? tagsFrom(entry.Tags,)
      : [];
  },);
  /**
   Instance types the configuration names.
   */
  const overrides = isRecord(config,) && isUnknownArray(config.Overrides,)
    ? config.Overrides
    : [];
  /**
   First instance type named.
   */
  const instanceType = isRecord(overrides[0],) && ((typeof overrides[0]
    .InstanceType) === 'string')
    ? overrides[0]
      .InstanceType
    : '';
  /**
   Number of this machine.
   */
  const number = await count({
    stateDirectory,
    what: 'machines',
  },);
  /**
   The machine made.
   */
  const machine: StandInMachine = {
    id: `i-0000000000000${String(number,)
      .padStart(
      4,
      '0',
    )}`,
    market,
    region,
    state: 'running',
    tags: machineTags,
    type: instanceType,
  };
  await keep({
    path: join(
      stateDirectory,
      'machines',
      machine.id,
    ),
    value: machine,
  },);
  return {
    json: {
      Errors: [],
      FleetId: 'fleet-0',
      Instances: [{
        InstanceIds: [machine.id,],
        InstanceType: machine.type,
        Lifecycle: market,
      },],
    },
  };
}

/**
 Sets the state of machines.

 @param ids - their ids

 @param state - new state

 @param stateDirectory - case's state
 */
async function setState({
  ids,
  state,
  stateDirectory,
}: {
  readonly ids: readonly string[];
  readonly state: string;
  readonly stateDirectory: string;
},): Promise<void> {
  await Promise.all((await standInMachines(stateDirectory,))
    .filter(function named(machine,) {
      return ids.includes(machine.id,);
    },)
    .map(function change(machine,) {
      return keep({
        path: join(
          stateDirectory,
          'machines',
          machine.id,
        ),
        value: {
          ...machine,
          state,
        },
      },);
    },),);
}

/**
 Answers one call about IAM.

 @param argv - words of the call

 @param operation - the operation

 @param stateDirectory - case's state

 @param world - what the case says of machines

 @returns the answer
 */
async function answerIam({
  argv,
  operation,
  stateDirectory,
  world,
}: MachineCall,): Promise<StandInAnswer> {
  /**
   Role or profile named.
   */
  const role = wordAfter({
    argv,
    option: '--role-name',
  },);
  /**
   Profile named.
   */
  const profile = wordAfter({
    argv,
    option: '--instance-profile-name',
  },);
  /**
   File of the role, of its policy and of the profile.
   */
  const files = {
    policy: join(
      stateDirectory,
      'policies',
      role,
    ),
    profile: join(
      stateDirectory,
      'profiles',
      profile,
    ),
    role: join(
      stateDirectory,
      'roles',
      role,
    ),
  };
  /**
   ARN of the profile.
   */
  const profileArn = `arn:aws:iam::${STAND_IN_ACCOUNT}:instance-profile/${profile}`;
  if (operation === 'iam create-role') {
    if (world.noBoundary === true) {
      return refusal({
        code: 'NoSuchEntity',
        operation: 'CreateRole',
        words: `Scope ARN: ${wordAfter({
          argv,
          option: '--permissions-boundary',
        },)} does not exist or is not attachable.`,
      },);
    }
    await keep({
      path: files.role,
      value: {
        boundary: wordAfter({
          argv,
          option: '--permissions-boundary',
        },),
      },
    },);
    return { json: {}, };
  }
  if (operation === 'iam put-role-policy') {
    await keep({
      path: files.policy,
      value: {},
    },);
    return {};
  }
  if (operation === 'iam create-instance-profile') {
    await keep({
      path: files.profile,
      value: { roles: [], },
    },);
    return { json: {}, };
  }
  if (operation === 'iam add-role-to-instance-profile') {
    await keep({
      path: files.profile,
      value: { roles: [role,], },
    },);
    return {};
  }
  if (operation === 'iam get-instance-profile') {
    /**
     The profile held.
     */
    const held = await stored(files.profile,);
    if (held === NOT_STORED) {
      return refusal({
        code: 'NoSuchEntity',
        operation: 'GetInstanceProfile',
        words: `Instance Profile ${profile} cannot be found.`,
      },);
    }
    /**
     Roles the profile carries.
     */
    const roles = rolesFrom(held.value,);
    return {
      json: {
        InstanceProfile: {
          Arn: profileArn,
          Roles: roles.map(function named(name,) {
            return { RoleName: name, };
          },),
        },
      },
    };
  }
  /**
   Whether the thing asked about is held.
   */
  const held = await stored((operation === 'iam get-role') ? files.role : files.policy,);
  return (held === NOT_STORED)
    ? refusal({
      code: 'NoSuchEntity',
      operation: (operation === 'iam get-role') ? 'GetRole' : 'GetRolePolicy',
      words: `The role with name ${role} cannot be found.`,
    },)
    : { json: {}, };
}

/**
 One image record the stand-in holds in a region.
 */
export type StandInImage = {
  readonly imageId: string;
  readonly name: string;
  readonly state: string;
  readonly tags: readonly {
    readonly Key: string;
    readonly Value: string
  }[];
  readonly snapshotIds: readonly string[];
};

/**
 Writes one image record into the stand-in's state for a region.

 @param region - region the image stands in

 @param stateDirectory - case's state

 @param image - image record

 @example
 ```ts
 await putStandInAwsImage({ image: { imageId: 'ami-fresh', name: 'mvm-devtools-fresh', snapshotIds: ['snap-fresh'], state: 'available', tags: [] }, region: 'us-east-1', stateDirectory: state });
 ```
 */
export async function putStandInAwsImage({
  image,
  region,
  stateDirectory,
}: {
  readonly image: StandInImage;
  readonly region: string;
  readonly stateDirectory: string;
},): Promise<void> {
  // An image names snapshots that stand already, as at Amazon: whoever sees the image finds its snapshots.
  await Promise.all(image.snapshotIds
    .map(function snapshot(snapshotId,) {
      return keep({
        path: join(
          stateDirectory,
          'snapshots',
          region,
          snapshotId,
        ),
        value: {
          SnapshotId: snapshotId,
          Tags: image.tags,
        },
      },);
    },),);
  await keep({
    path: join(
      stateDirectory,
      'images',
      region,
      image.imageId,
    ),
    value: {
      BlockDeviceMappings: image.snapshotIds
        .map(function mapping(snapshotId,) {
          return {
            DeviceName: '/dev/sda1',
            Ebs: {
              SnapshotId: snapshotId,
              VolumeSize: 50,
            },
          };
        },),
      CreationDate: '2026-12-25T12:00:00.000Z',
      ImageId: image.imageId,
      Name: image.name,
      State: image.state,
      Tags: image.tags,
    },
  },);
}

/**
 The text one field of an AWS-shaped record holds, empty when it is not text.

 @param value - field value

 @returns the text, or empty text
 */
function textFieldOf(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 Every image record the stand-in holds in a region.

 @param stateDirectory - case's state

 @param region - region asked

 @returns the AWS-shaped records
 */
async function standInImagesIn({
  region,
  stateDirectory,
}: {
  readonly region: string;
  readonly stateDirectory: string;
},): Promise<readonly Record<string, unknown>[]> {
  /**
   Folder of the region's images.
   */
  const folder = join(
    stateDirectory,
    'images',
    region,
  );
  return (await Promise.all((await filesIn(folder,)).map(async function read(file,) {
    /**
     File read.
     */
    const held = await stored(join(
      folder,
      file,
    ),);
    return (held === NOT_STORED) ? {} : (isRecord(held.value,) ? held.value : {});
  },),)).filter(function notEmpty(record,) {
    return Object.keys(record,)
      .length
      > 0;
  },);
}

/**
 Whether one image record passes a `describe-images` filter.

 @param filter - `Name=...,Values=...`

 @param record - AWS-shaped image record

 @returns whether it passes
 */
function imagePasses({
  filter,
  record,
}: {
  readonly filter: string;
  readonly record: Readonly<Record<string, unknown>>;
},): boolean {
  /**
   Filter name and values.
   */
  const [name = '', values = '',] = filter.slice('Name='.length,)
    .split(',Values=',);
  /**
   Values accepted.
   */
  const accepted = values.split(',',);
  if (name === 'state')
    return accepted.includes(textFieldOf(record.State,),);
  if (name === 'name')
    return accepted.some(function pattern(p,) {
      /**
       Prefix before a trailing `*`.
       */
      const stem = p.endsWith('*',) ? p.slice(
        0,
        -1
      ) : p;
      return textFieldOf(record.Name,)
        .startsWith(stem,);
    },);
  if (name === 'image-id')
    return accepted.includes(textFieldOf(record.ImageId,),);
  if (name.startsWith('tag:')) {
    /**
     Tag key asked about.
     */
    const key = name.slice('tag:'.length,);
    return tagsFrom(record.Tags,)
      .some(function carries(tag,) {
        return (tag.Key === key) && accepted.includes(tag.Value,);
      },);
  }
  return false;
}

/**
 Answers one call about machines, their regions' standing things and schedules.

 @param call - the call

 @returns the answer
 */
async function answerThings(call: MachineCall,): Promise<StandInAnswer> {
  /**
   Parts of the call.
   */
  const {
    argv,
    operation,
    region,
    stateDirectory,
    world,
  } = call;
  /**
   Folder of the region's launch templates.
   */
  const templates = join(
    stateDirectory,
    'templates',
    region,
  );
  /**
   Folder of the region's schedules.
   */
  const schedules = join(
    stateDirectory,
    'schedules',
    region,
  );
  /**
   File saying the region has a group of network rules.
   */
  const group = join(
    stateDirectory,
    'groups',
    region,
  );
  /**
   File saying a default network was made in the region.
   */
  const network = join(
    stateDirectory,
    'networks',
    region,
  );
  if (operation === 'sts get-caller-identity') {
    return {
      json: {
        Account: STAND_IN_ACCOUNT,
        Arn: `arn:aws:sts::${STAND_IN_ACCOUNT}:assumed-role/AWSReservedSSO_mvm/someone@example.com`,
        UserId: 'AROAEXAMPLEEXAMPLE:someone@example.com',
      },
    };
  }
  if (operation.startsWith('iam ',))
    return await answerIam(call,);
  if (operation === 'ec2 describe-instances') {
    /**
     Remaining calls that fail after the guest connection broke.
     */
    const failingFile = join(
      stateDirectory,
      'amazon-describe-fails',
    );
    /**
     Stored count of remaining failing calls.
     */
    const remaining = await stored(failingFile,);
    /**
     Whether this call is one of the remaining failing ones.
     */
    const isFailing = (remaining !== NOT_STORED)
      && ((typeof remaining.value) === 'number')
      && (remaining.value > 0);
    if (isFailing) {
      await (remaining.value === 1
        ? rm(failingFile,)
        : keep({
          path: failingFile,
          value: remaining.value - 1,
        },));
      return {
        failure: {
          message: 'An error occurred (RequestError) when calling the DescribeInstances operation: Amazon did not answer',
          status: REFUSED_STATUS,
        },
      };
    }
    /**
     Filter words.
     */
    const filters = wordsAfter({
      argv,
      option: '--filters',
    },);
    /**
     Machines of the region that pass every filter.
     */
    const listed = (await standInMachines(stateDirectory,)).filter(function wanted(machine,) {
      return (machine.region === region)
        && filters.every(function passed(filter,) {
          return passes({
            filter,
            machine,
          },);
        },);
    },);
    return {
      json: {
        Reservations: listed.map(function reservation(machine,) {
          return {
            Instances: [{
              CpuOptions: {
                CoreCount: 2,
                ThreadsPerCore: 2,
              },
              InstanceId: machine.id,
              ...((machine.market === 'spot') ? { InstanceLifecycle: 'spot', } : {}),
              InstanceType: machine.type,
              Placement: { AvailabilityZone: `${region}a`, },
              State: { Name: machine.state, },
              ...(machine.stateReason === undefined ? {} : { StateReason: { Code: machine.stateReason, }, }),
              Tags: machine.tags,
            },],
          };
        },),
      },
    };
  }
  if (operation === 'ec2 describe-spot-instance-requests') {
    /**
     Filter words.
     */
    const filters = wordsAfter({
      argv,
      option: '--filters',
    },);
    /**
     Machines of the region matching every filter.
     */
    const listed = (await standInMachines(stateDirectory,)).filter(function wanted(machine,) {
      return (machine.region === region)
        && filters.every(function passed(filter,) {
          return passes({
            filter,
            machine,
          },);
        },);
    },);
    return {
      json: {
        SpotInstanceRequests: listed.map(function request(machine,) {
          return {
            InstanceId: machine.id,
            Status: machine.spotStatus === undefined
              ? {}
              : {
                Code: machine.spotStatus,
                Message: 'the stand-in records this status',
                UpdateTime: '2026-12-28T09:14:23Z',
              },
          };
        },),
      },
    };
  }
  if (operation === 'ec2 describe-security-groups') {
    return {
      json: {
        SecurityGroups: (await stored(group,) === NOT_STORED)
          ? []
          : [{
            GroupId: `sg-${region}`,
            VpcId: `vpc-${region}`,
          },],
      },
    };
  }
  if (operation === 'ec2 describe-vpcs') {
    return {
      json: {
        Vpcs: ((world.noDefaultNetwork === true) && (await stored(network,) === NOT_STORED))
          ? []
          : [{
            IsDefault: true,
            VpcId: `vpc-${region}`,
          },],
      },
    };
  }
  if (operation === 'ec2 create-default-vpc') {
    await keep({
      path: network,
      value: {},
    },);
    return { json: { Vpc: { VpcId: `vpc-${region}`, }, }, };
  }
  if (operation === 'ec2 create-security-group') {
    await keep({
      path: group,
      value: {},
    },);
    return { json: { GroupId: `sg-${region}`, }, };
  }
  if (operation === 'ec2 describe-images') {
    /**
     Filters the call asked with.
     */
    const filters = wordsAfter({
      argv,
      option: '--filters',
    },);
    /**
     Image ids the call names.
     */
    const imageIds = wordsAfter({
      argv,
      option: '--image-ids',
    },);
    if (imageIds.length > 0) {
      if (world.imageWaitHeld === true)
        await heldUntilReleased(stateDirectory,);
      /**
       Records asked for by id.
       */
      const found = (await standInImagesIn({
        region,
        stateDirectory,
      },)).filter(function byId(record: Readonly<Record<string, unknown>>,) {
        return imageIds.includes(textFieldOf(record.ImageId,),);
      },);
      if (found.length === 0) {
        return refusal({
          code: 'InvalidAMIID.NotFound',
          operation: 'DescribeImages',
          words: `The image id '[${imageIds.join(', ',)}]' does not exist`,
        },);
      }
      return { json: { Images: found, }, };
    }
    if (filters.some(function isTagFilter(filter,) {
      return filter.startsWith('Name=tag:',);
    },)) {
      /**
       Images of the region that pass every filter.
       */
      const listed = (await standInImagesIn({
        region,
        stateDirectory,
      },)).filter(function wanted(record: Readonly<Record<string, unknown>>,) {
        return filters.every(function passed(filter,) {
          return imagePasses({
            filter,
            record,
          },);
        },);
      },);
      return { json: { Images: listed, }, };
    }
    return {
      json: {
        Images: [
          {
            CreationDate: '2026-12-18T12:54:06.000Z',
            ImageId: 'ami-newest',
          },
          {
            CreationDate: '2026-12-11T10:51:21.000Z',
            ImageId: 'ami-older',
          },
        ],
      },
    };
  }
  if (operation === 'ec2 create-image') {
    /**
     Source machine of the image.
     */
    const instanceId = wordAfter({
      argv,
      option: '--instance-id',
    },);
    /**
     Name of the new image.
     */
    const name = wordAfter({
      argv,
      option: '--name',
    },);
    /**
     Tags given for image and snapshot.
     */
    const tagSpecifications: unknown = JSON.parse(wordAfter({
      argv,
      option: '--tag-specifications',
    },) || '[]',);
    /**
     Image tags of the create call.
     */
    let imageTags: readonly {
      readonly Key: string;
      readonly Value: string
    }[] = [];
    if (isUnknownArray(tagSpecifications,)) {
      for (const entry of tagSpecifications) {
        if (isRecord(entry,) && (entry.ResourceType === 'image')) {
          imageTags = tagsFrom(entry.Tags,);
          break;
        }
      }
    }
    /**
     Number of this image.
     */
    const number = await count({
      stateDirectory,
      what: 'images',
    },);
    /**
     Amazon id of the new image.
     */
    const imageId = `ami-000000000000${String(number,)
      .padStart(
        4,
        '0',
      )}`;
    /**
     Amazon id of its snapshot.
     */
    const snapshotId = `snap-00000000000${String(number,)
      .padStart(
        4,
        '0',
      )}`;
    await putStandInAwsImage({
      image: {
        imageId,
        name,
        snapshotIds: [snapshotId,],
        state: 'available',
        tags: imageTags,
      },
      region,
      stateDirectory,
    },);
    if (instanceId === 'i-missing')
      return refusal({
        code: 'InvalidInstanceID.NotFound',
        operation: 'CreateImage',
        words: `The instance ID '${instanceId}' does not exist`,
      },);
    return { json: { ImageId: imageId, }, };
  }
  if (operation === 'ec2 deregister-image') {
    /**
     Image id named.
     */
    const imageId = wordAfter({
      argv,
      option: '--image-id',
    },);
    /**
     File of the image.
     */
    const file = join(
      stateDirectory,
      'images',
      region,
      imageId,
    );
    if (await stored(file,) === NOT_STORED) {
      return refusal({
        code: 'InvalidAMIID.NotFound',
        operation: 'DeregisterImage',
        words: `The image id '[${imageId}]' does not exist`,
      },);
    }
    await rm(file,);
    return { json: {}, };
  }
  if (operation === 'ec2 delete-snapshot') {
    /**
     Snapshot id named.
     */
    const snapshotId = wordAfter({
      argv,
      option: '--snapshot-id',
    },);
    /**
     File of the snapshot.
     */
    const file = join(
      stateDirectory,
      'snapshots',
      region,
      snapshotId,
    );
    if (await stored(file,) === NOT_STORED) {
      return refusal({
        code: 'InvalidSnapshot.NotFound',
        operation: 'DeleteSnapshot',
        words: `The snapshot '${snapshotId}' does not exist`,
      },);
    }
    await rm(file,);
    return { json: {}, };
  }
  if (operation === 'ec2 create-launch-template') {
    /**
     Id of the template.
     */
    const id = `lt-${String(await count({
      stateDirectory,
      what: 'templates',
    },),)}`;
    await keep({
      path: join(
        templates,
        id,
      ),
      value: {
        data: JSON.parse(wordAfter({
          argv,
          option: '--launch-template-data',
        },),) as unknown,
        name: wordAfter({
          argv,
          option: '--launch-template-name',
        },),
      },
    },);
    return { json: { LaunchTemplate: { LaunchTemplateId: id, }, }, };
  }
  if (operation === 'ec2 delete-launch-template') {
    await rm(join(
      templates,
      wordAfter({
        argv,
        option: '--launch-template-id',
      },),
    ),);
    return { json: {}, };
  }
  if (operation === 'ec2 describe-launch-templates') {
    return {
      json: {
        LaunchTemplates: await Promise.all((await filesIn(templates,)).map(async function entry(id,) {
          return {
            LaunchTemplateId: id,
            LaunchTemplateName: await (async function nameOf(): Promise<string> {
              /**
               Template file read.
               */
              const held = await stored(join(
                templates,
                id,
              ),);
              return (held !== NOT_STORED) && isRecord(held.value,)
                && ((typeof held.value
                  .name) === 'string')
                ? held.value
                  .name
                : '';
            })(),
          };
        },),),
      },
    };
  }
  if (operation === 'ec2 create-fleet')
    return await createFleet(call,);
  if (operation === 'ec2 terminate-instances') {
    await setState({
      ids: wordsAfter({
        argv,
        option: '--instance-ids',
      },),
      state: 'shutting-down',
      stateDirectory,
    },);
    return { json: { TerminatingInstances: [], }, };
  }
  if (operation === 'ec2 wait') {
    if (world.neverTerminates === true) {
      return {
        failure: {
          message: 'Waiter InstanceTerminated failed: Max attempts exceeded',
          status: 255,
        },
      };
    }
    await setState({
      ids: wordsAfter({
        argv,
        option: '--instance-ids',
      },),
      state: 'terminated',
      stateDirectory,
    },);
    return {};
  }
  if (operation === 'scheduler create-schedule') {
    await keep({
      path: join(
        schedules,
        wordAfter({
          argv,
          option: '--name',
        },),
      ),
      value: {
        expression: wordAfter({
          argv,
          option: '--schedule-expression',
        },),
        target: JSON.parse(wordAfter({
          argv,
          option: '--target',
        },),) as unknown,
      },
    },);
    return { json: { ScheduleArn: `arn:aws:scheduler:${region}:${STAND_IN_ACCOUNT}:schedule/default/x`, }, };
  }
  if (operation === 'scheduler delete-schedule') {
    /**
     File of the schedule.
     */
    const file = join(
      schedules,
      wordAfter({
        argv,
        option: '--name',
      },),
    );
    if (await stored(file,) === NOT_STORED) {
      return refusal({
        code: 'ResourceNotFoundException',
        operation: 'DeleteSchedule',
        words: 'Schedule does not exist.',
      },);
    }
    await rm(file,);
    return {};
  }
  if (operation === 'scheduler list-schedules') {
    return {
      json: {
        Schedules: (await filesIn(schedules,)).map(function named(Name,) {
          return { Name, };
        },),
      },
    };
  }
  return refusal({
    code: 'StandInDoesNotAnswer',
    operation,
    words: 'the stand-in does not answer this',
  },);
}

/**
 Answers one call about machines, after what the case says goes wrong with it.

 A case may make an operation fail (`fails`), keep its answer back until the
 case lets it go (`held`), or act and then lose the answer (`loses`).

 @param call - the call

 @returns the answer

 @example
 ```ts
 const answered = await answerMachineCall({ argv, operation, region, stateDirectory, world });
 ```
 */
export async function answerMachineCall(call: MachineCall,): Promise<StandInAnswer> {
  /**
   Parts of the call.
   */
  const {
    operation,
    stateDirectory,
    world,
  } = call;
  /**
   What the case says goes wrong with this operation.
   */
  const failing = world.fails
    ?.[operation];
  if ((failing !== undefined) && ((await count({
    stateDirectory,
    what: `failed ${operation}`,
  },)) <= (failing.times ?? Number.POSITIVE_INFINITY))) {
    return {
      failure: {
        message: failing.message,
        status: failing.status ?? REFUSED_STATUS,
      },
    };
  }
  /**
   What the operation answers when it goes through.
   */
  const answered = await answerThings(call,);
  if (world.held === operation)
    await heldUntilReleased(stateDirectory,);
  return (world.loses === operation) ? { text: '{"cut off', } : answered;
}
