/**
 Changes to Amazon through the direct HTTPS path when it serves the call, and
 through the `aws` command only when the request provably never left.

 A change that may have reached Amazon is never sent a second time to make a
 second machine, image or schedule: an operation Amazon gives a `ClientToken`
 keeps one token across every attempt, one whose repeat is harmless says why,
 and one without either asks what stands after an uncertain answer. A timeout,
 cut connection or unreadable answer is never sent to the `aws` program.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, isUnknownArray, } from '@monochromatic-dev/type-guard-core/ts';

import { AWS_COMMAND_ENV, } from './config.ts';
import {
  createAwsDefaultVpc,
  createAwsFleet,
  createAwsImage,
  createAwsLaunchTemplate,
  createAwsSecurityGroup,
  deleteAwsLaunchTemplate,
  deleteAwsSnapshot,
  deregisterAwsImage,
  terminateAwsInstances,
  type Ec2TagSpecification,
} from './aws-direct-ec2-writes.ts';
import {
  createAwsSchedule,
  deleteAwsSchedule,
} from './aws-direct-scheduler.ts';
import {
  AwsCallError,
  AwsSignInError,
  AwsUncertainError,
} from './failure.ts';
import { maskAwsText, } from './masking.ts';
import {
  NO_OPTION_WORDS,
  onlyOptions,
  wordsAfterOption,
  type AwsRead,
} from './read-aws-options.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';

/**
 What one change of a service operation is asked with.
 */
export type AwsWrite = AwsRead;

/**
 What the direct path can do with one change.
 */
type DirectWrite =
  | { readonly kind: 'not-known'; }
    | { readonly kind: 'not-understood'; }
    | {
      readonly kind: 'run';
      readonly run: () => Promise<unknown>;
    };

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Arguments

/**
 Sentinel meaning a parsed argument is not understood.
 */
const NOT_UNDERSTOOD: unique symbol = Symbol('argument not understood');

/**
 One required word after an option.

 @param args - words after the operation

 @param option - option name

 @returns the word, or the sentinel
 */
function oneWord({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): string | typeof NOT_UNDERSTOOD {
  /**
   Words after the option.
   */
  const words = wordsAfterOption({
    args,
    option,
  },);
  if ((words === NO_OPTION_WORDS) || (words.length !== 1))
    return NOT_UNDERSTOOD;
  return words[0] ?? NOT_UNDERSTOOD;
}

/**
 A JSON option value parsed.

 @param args - words after the operation

 @param option - option name

 @returns the parsed value, or the sentinel
 */
function jsonOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): unknown {
  /**
   Word after the option.
   */
  const word = oneWord({
    args,
    option,
  },);
  if (word === NOT_UNDERSTOOD)
    return NOT_UNDERSTOOD;
  try {
    return JSON.parse(word,);
  }
  catch (error: unknown) {
    void error;
    return NOT_UNDERSTOOD;
  }
}

/**
 Tag specifications parsed from one JSON option.

 @param args - words after the operation

 @param option - option name

 @returns the specifications, or the sentinel
 */
function tagSpecificationsOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): readonly Ec2TagSpecification[] | typeof NOT_UNDERSTOOD {
  /**
   Parsed value.
   */
  const parsed = jsonOption({
    args,
    option,
  },);
  if ((parsed === NOT_UNDERSTOOD) || (!isUnknownArray(parsed,)))
    return NOT_UNDERSTOOD;
  /**
   Specifications collected.
   */
  const specifications: Ec2TagSpecification[] = [];
  for (const entry of parsed) {
    if ((!isRecord(entry,)) || ((typeof entry.ResourceType) !== 'string'))
      return NOT_UNDERSTOOD;
    /**
     Tags of this specification.
     */
    const tags: { readonly Key: string; readonly Value: string }[] = [];
    for (const tag of isUnknownArray(entry.Tags,) ? entry.Tags : []) {
      if ((!isRecord(tag,)) || ((typeof tag.Key) !== 'string') || ((typeof tag.Value) !== 'string'))
        return NOT_UNDERSTOOD;
      tags.push({
        Key: tag.Key,
        Value: tag.Value,
      },);
    }
    specifications.push({
      ResourceType: entry.ResourceType,
      Tags: tags,
    },);
  }
  return specifications;
}

/**
 The one word of a required option or the sentinel.

 @param args - words after the operation

 @param option - option name

 @returns the word or sentinel
 */
function requiredWord(
  args: readonly string[],
  option: string,
): string | typeof NOT_UNDERSTOOD {
  return oneWord({
    args,
    option,
  },);
}

//endregion Arguments

//region Translation

/**
 The direct change of one EC2 operation, or why there is none.

 @param args - words after `ec2`

 @param region - region asked

 @param signal - abort signal that ends the change

 @returns the change, or that it is not translated
 */
function ec2WriteOf({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): DirectWrite {
  /**
   Operation word and its arguments.
   */
  const [
    operation,
    ...rest
  ] = args;
  /**
   Bounds every change carries.
   */
  const bounds = {
    region,
    ...((signal === undefined) ? {} : { signal, }),
  };
  if (operation === 'create-default-vpc') {
    if (rest.length > 0)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsDefaultVpc(bounds,);
      },
    };
  }
  if (operation === 'create-security-group') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--group-name',
        },
        {
          max: 1,
          min: 1,
          name: '--description',
        },
        {
          max: 1,
          min: 1,
          name: '--vpc-id',
        },
        {
          max: 1,
          min: 1,
          name: '--tag-specifications',
        },
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Parsed arguments.
     */
    const groupName = requiredWord(
      rest,
      '--group-name',
    );
    const description = requiredWord(
      rest,
      '--description',
    );
    const vpcId = requiredWord(
      rest,
      '--vpc-id',
    );
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
    if ((groupName === NOT_UNDERSTOOD) || (description === NOT_UNDERSTOOD)
      || (vpcId === NOT_UNDERSTOOD) || (tags === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsSecurityGroup({
          ...bounds,
          description,
          groupName,
          tags,
          vpcId,
        },);
      },
    };
  }
  if (operation === 'create-launch-template') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--launch-template-name',
        },
        {
          max: 1,
          min: 1,
          name: '--tag-specifications',
        },
        {
          max: 1,
          min: 1,
          name: '--launch-template-data',
        },
      ],
    },))
      return { kind: 'not-understood', };
    const name = requiredWord(
      rest,
      '--launch-template-name',
    );
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
    const data = jsonOption({
      args: rest,
      option: '--launch-template-data',
    },);
    if ((name === NOT_UNDERSTOOD) || (tags === NOT_UNDERSTOOD)
      || (data === NOT_UNDERSTOOD) || (!isRecord(data,)))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsLaunchTemplate({
          ...bounds,
          launchTemplateData: data,
          launchTemplateName: name,
          tags,
        },);
      },
    };
  }
  if (operation === 'delete-launch-template') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--launch-template-id',
      },],
    },))
      return { kind: 'not-understood', };
    const templateId = requiredWord(
      rest,
      '--launch-template-id',
    );
    if (templateId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deleteAwsLaunchTemplate({
          ...bounds,
          launchTemplateId: templateId,
        },);
      },
    };
  }
  if (operation === 'create-fleet') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--type',
        },
        {
          max: 1,
          min: 1,
          name: '--target-capacity-specification',
        },
        {
          max: 1,
          min: 0,
          name: '--spot-options',
        },
        {
          max: 1,
          min: 0,
          name: '--on-demand-options',
        },
        {
          max: 1,
          min: 1,
          name: '--launch-template-configs',
        },
      ],
    },))
      return { kind: 'not-understood', };
    const type = requiredWord(
      rest,
      '--type',
    );
    const capacity = jsonOption({
      args: rest,
      option: '--target-capacity-specification',
    },);
    const configs = jsonOption({
      args: rest,
      option: '--launch-template-configs',
    },);
    if ((type !== 'instant') || (capacity === NOT_UNDERSTOOD)
      || (!isRecord(capacity,)) || ((typeof capacity.DefaultTargetCapacityType) !== 'string')
      || (configs === NOT_UNDERSTOOD) || (!isUnknownArray(configs,)))
      return { kind: 'not-understood', };
    /**
     The one launch template configuration.
     */
    const [config] = configs;
    if (!isRecord(config,) || (!isRecord(config.LaunchTemplateSpecification,))
      || ((typeof config.LaunchTemplateSpecification.LaunchTemplateId) !== 'string')
      || (!isUnknownArray(config.Overrides,)))
      return { kind: 'not-understood', };
    /**
     Instance types of the request.
     */
    const instanceTypes: string[] = [];
    for (const override of config.Overrides) {
      if ((!isRecord(override,)) || ((typeof override.InstanceType) !== 'string'))
        return { kind: 'not-understood', };
      instanceTypes.push(override.InstanceType,);
    }
    const market = capacity.DefaultTargetCapacityType;
    const templateId = config.LaunchTemplateSpecification.LaunchTemplateId;
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsFleet({
          ...bounds,
          instanceTypes,
          market,
          templateId,
        },);
      },
    };
  }
  if (operation === 'terminate-instances') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: Number.POSITIVE_INFINITY,
        min: 1,
        name: '--instance-ids',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Instance ids asked.
     */
    const ids = wordsAfterOption({
      args: rest,
      option: '--instance-ids',
    },);
    if ((ids === NO_OPTION_WORDS) || (ids.length === 0))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await terminateAwsInstances({
          ...bounds,
          ids,
        },);
      },
    };
  }
  if (operation === 'create-image') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--instance-id',
        },
        {
          max: 1,
          min: 1,
          name: '--name',
        },
        {
          max: 1,
          min: 1,
          name: '--description',
        },
        {
          max: 0,
          min: 0,
          name: '--no-reboot',
        },
        {
          max: 1,
          min: 1,
          name: '--tag-specifications',
        },
      ],
    },))
      return { kind: 'not-understood', };
    const instanceId = requiredWord(
      rest,
      '--instance-id',
    );
    const imageName = requiredWord(
      rest,
      '--name',
    );
    const description = requiredWord(
      rest,
      '--description',
    );
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
    if ((instanceId === NOT_UNDERSTOOD) || (imageName === NOT_UNDERSTOOD)
      || (description === NOT_UNDERSTOOD) || (tags === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsImage({
          ...bounds,
          description,
          imageName,
          instanceId,
          tags,
        },);
      },
    };
  }
  if (operation === 'deregister-image') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--image-id',
      },],
    },))
      return { kind: 'not-understood', };
    const imageId = requiredWord(
      rest,
      '--image-id',
    );
    if (imageId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deregisterAwsImage({
          ...bounds,
          imageId,
        },);
      },
    };
  }
  if (operation === 'delete-snapshot') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--snapshot-id',
      },],
    },))
      return { kind: 'not-understood', };
    const snapshotId = requiredWord(
      rest,
      '--snapshot-id',
    );
    if (snapshotId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deleteAwsSnapshot({
          ...bounds,
          snapshotId,
        },);
      },
    };
  }
  return { kind: 'not-known', };
}

/**
 The direct change of one scheduler operation, or why there is none.

 @param args - words after `scheduler`

 @param region - region asked

 @param signal - abort signal that ends the change

 @returns the change, or that it is not translated
 */
function schedulerWriteOf({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): DirectWrite {
  /**
   Operation word and its arguments.
   */
  const [
    operation,
    ...rest
  ] = args;
  if (operation === 'create-schedule') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--name',
        },
        {
          max: 1,
          min: 1,
          name: '--schedule-expression',
        },
        {
          max: 1,
          min: 1,
          name: '--schedule-expression-timezone',
        },
        {
          max: 1,
          min: 1,
          name: '--flexible-time-window',
        },
        {
          max: 1,
          min: 1,
          name: '--action-after-completion',
        },
        {
          max: 1,
          min: 1,
          name: '--target',
        },
      ],
    },))
      return { kind: 'not-understood', };
    const name = requiredWord(
      rest,
      '--name',
    );
    const expression = requiredWord(
      rest,
      '--schedule-expression',
    );
    const timezone = requiredWord(
      rest,
      '--schedule-expression-timezone',
    );
    const window = jsonOption({
      args: rest,
      option: '--flexible-time-window',
    },);
    const action = requiredWord(
      rest,
      '--action-after-completion',
    );
    const target = jsonOption({
      args: rest,
      option: '--target',
    },);
    if ((name === NOT_UNDERSTOOD) || (expression === NOT_UNDERSTOOD)
      || (timezone === NOT_UNDERSTOOD) || (window === NOT_UNDERSTOOD)
      || (action === NOT_UNDERSTOOD) || (target === NOT_UNDERSTOOD)
      || (!isRecord(target,)))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsSchedule({
          actionAfterCompletion: action,
          flexibleTimeWindow: window,
          name,
          region,
          scheduleExpression: expression,
          scheduleExpressionTimezone: timezone,
          ...((signal === undefined) ? {} : { signal, }),
          target,
        },);
      },
    };
  }
  if (operation === 'delete-schedule') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--name',
      },],
    },))
      return { kind: 'not-understood', };
    const name = requiredWord(
      rest,
      '--name',
    );
    if (name === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        await deleteAwsSchedule({
          name,
          region,
          ...((signal === undefined) ? {} : { signal, }),
        },);
        return {};
      },
    };
  }
  return { kind: 'not-known', };
}

/**
 Picks the direct change of one write call.

 @param write - service, operation, options and region

 @returns the change, or that it is not translated
 */
function directWriteOf(write: AwsWrite,): DirectWrite {
  /**
   Service and operation words.
   */
  const [
    service,
    operation,
    ...rest
  ] = write.args;
  if ((service === undefined) || (operation === undefined))
    return { kind: 'not-known', };
  /**
   Words after service and operation.
   */
  const operationArgs = [
    operation,
    ...rest,
  ];
  if (service === 'ec2') {
    return ec2WriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
  }
  if (service === 'scheduler') {
    return schedulerWriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
  }
  return { kind: 'not-known', };
}

//endregion Translation

//region Doing

/**
 Whether a refusal or an ended sign-in is Amazon's answer itself.

 @param error - what the direct path threw

 @returns whether it is thrown unchanged
 */
function isTheAnswer(error: unknown,): boolean {
  if (error instanceof AwsSignInError)
    return true;
  if (error instanceof AwsUncertainError)
    return true;
  return (error instanceof AwsCallError)
    && (amazonCodeOf(error.message,) !== '');
}

/**
 The words of a fallback line.

 @param error - what the direct path threw

 @returns safe text naming the failure
 */
function fallbackReason(error: unknown,): string {
  if (error instanceof AwsCallError)
    return maskAwsText(error.message,);
  return maskAwsText(caughtValueText(error,),);
}

/**
 Sends one change, either over HTTPS when the direct path serves it or through
 the `aws` command only when the request provably never left.

 @param write - service, operation, options and region

 @returns the CLI-shaped answer, or nothing for a call whose answer is unread

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses or the change stays uncertain

 @example
 ```ts
 await writeAws({ args: ['ec2', 'terminate-instances', '--instance-ids', 'i-0'], region: 'us-east-1' });
 ```
 */
export async function writeAws(write: AwsWrite,): Promise<unknown> {
  return await performWrite({
    expectAnswer: true,
    write,
  },);
}

/**
 Sends one change whose answer mvm does not read, with the same rules as
 {@link writeAws}.

 @param write - service, operation, options and region

 @example
 ```ts
 await tellWriteAws({ args: ['ec2', 'delete-launch-template', '--launch-template-id', 'lt-0'], region: 'us-east-1' });
 ```
 */
export async function tellWriteAws(write: AwsWrite,): Promise<void> {
  await performWrite({
    expectAnswer: false,
    write,
  },);
}

/**
 Performs one change and chooses the path.

 @param expectAnswer - whether the caller reads an answer

 @param write - the change

 @returns the answer or nothing
 */
async function performWrite({
  expectAnswer,
  write,
}: {
  readonly expectAnswer: boolean;
  readonly write: AwsWrite;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `${write.args.slice(
    0,
    2,
  )
    .join(' ',)} in ${write.region}`;
  /**
   The fallback through the `aws` command.
   *
   * @returns its answer or nothing
   */
  async function throughProgram(): Promise<unknown> {
    return await (expectAnswer
      ? runAws(write,)
      : tellAws(write,)
        .then(function nothing() {
          return undefined;
        },));
  }
  if (((process.env[AWS_COMMAND_ENV] ?? '') !== '')) {
    l.debug(`aws ${what}: ${AWS_COMMAND_ENV} names the command, so it runs this change`,);
    return await throughProgram();
  }
  /**
   What the direct path does with this change.
   */
  const direct = directWriteOf(write,);
  if (direct.kind === 'not-known') {
    l.debug(`aws ${what}: the direct Amazon path does not know this change, so aws runs it`,);
    return await throughProgram();
  }
  if (direct.kind === 'not-understood') {
    l.warn(`the Amazon change ${what} cannot go over HTTPS (the direct Amazon path does not understand these arguments), so aws runs it`,);
    return await throughProgram();
  }
  try {
    l.debug(`aws ${what}: changing over HTTPS`,);
    return await direct.run();
  }
  catch (error: unknown) {
    if (isTheAnswer(error,))
      throw error;
    l.warn(`the Amazon change ${what} cannot go over HTTPS (${fallbackReason(error,)}), so aws runs it`,);
    return await throughProgram();
  }
}

//endregion Doing
