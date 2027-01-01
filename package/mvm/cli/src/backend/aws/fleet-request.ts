/**
 Asking Amazon for one machine: a launch template that describes it, and one
 `CreateFleet` request of the type `instant`, which answers with the machine it
 made or with why it made none.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  AwsCallError,
  AwsUncertainError,
} from './failure.ts';
import { noteAwsFleetRefusals, } from './forget-aws-kept-offers.ts';
import {
  fleetOutcomeOf,
  requiredText,
  type AwsFleetOutcome,
} from './machine-answers.ts';
import {
  AWS_COMMAND_USER_TAG,
  AWS_DISK_GIB,
  AWS_ENDS_AT_TAG,
  AWS_MACHINE_ROLE,
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_REQUEST_TAG,
} from './machine-settings.ts';
import {
  at,
  listAt,
} from './records.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import {
  tellWriteAws,
  writeAws,
} from './write-aws.ts';
import { readAws, } from './read-aws.ts';
import type { AwsMarket, } from './sizes-candidates.ts';

/**
 One tag as Amazon takes it.
 */
type Tag = {
  readonly Key: string;
  readonly Value: string;
};

/**
 What one machine is described by.
 */
export type AwsMachineDescription = {
  readonly commandUser?: string;
  readonly name: string;
  /**
   Root volume size in gibibytes, or the backend default when omitted.
   */
  readonly diskSizeGb?: number;
  /**
   Whether the launch template enables nested virtualization, so the guest has
   `/dev/kvm`.
   */
  readonly nestedVirtualization?: boolean;
  readonly region: string;
  readonly imageId: string;
  readonly securityGroupId: string;
  readonly userData: string;
  readonly endsAt: string;
  /**
   Word of this create, which also tells its template from another create's.
   */
  readonly requestWord: string;
};

/**
 Builds the launch template data of one machine: its image, its network with a
 public address and no port open inward, its role, its disk, and that a shutdown
 from inside terminates it.

 @param diskSizeGb - root volume size in gibibytes, or the backend default when omitted

 @param endsAt - when the machine ends

 @param imageId - image the machine boots

 @param name - machine name without the mvm- prefix

 @param nestedVirtualization - whether to enable nested virtualization

 @param requestWord - word of this create

 @param securityGroupId - group of network rules with no port open inward

 @param userData - cloud-init text

 @returns the launch template data body

 @example
 ```ts
 const data = awsLaunchTemplateData({ endsAt, imageId, name, requestWord, securityGroupId, userData });
 ```
 */
export function awsLaunchTemplateData({
  commandUser,
  diskSizeGb = AWS_DISK_GIB,
  endsAt,
  imageId,
  name,
  nestedVirtualization = false,
  requestWord,
  securityGroupId,
  userData,
}: AwsMachineDescription,): Readonly<Record<string, unknown>> {
  /**
   Tags that mark a thing as mvm's and name it.
   */
  const marks: readonly Tag[] = [
    {
      Key: 'Name',
      Value: `${VM_PREFIX}${name}`,
    },
    {
      Key: AWS_MARK_TAG,
      Value: AWS_MARK_VALUE,
    },
  ];
  /**
   Tags of the machine itself.
   */
  const machineTags: readonly Tag[] = [
    ...marks,
    ...((commandUser === undefined) ? [] : [{
      Key: AWS_COMMAND_USER_TAG,
      Value: commandUser,
    },]),
    {
      Key: AWS_ENDS_AT_TAG,
      Value: endsAt,
    },
    {
      Key: AWS_REQUEST_TAG,
      Value: requestWord,
    },
  ];
  return {
    BlockDeviceMappings: [{
      DeviceName: '/dev/sda1',
      Ebs: {
        DeleteOnTermination: true,
        VolumeSize: diskSizeGb,
        VolumeType: 'gp3',
      },
    },],
    ...((nestedVirtualization) ? { CpuOptions: { NestedVirtualization: 'enabled', }, } : {}),
    IamInstanceProfile: { Name: AWS_MACHINE_ROLE, },
    ImageId: imageId,
    InstanceInitiatedShutdownBehavior: 'terminate',
    MetadataOptions: { HttpTokens: 'required', },
    NetworkInterfaces: [{
      AssociatePublicIpAddress: true,
      DeleteOnTermination: true,
      DeviceIndex: 0,
      Groups: [securityGroupId,],
    },],
    TagSpecifications: [
      {
        ResourceType: 'instance',
        Tags: machineTags,
      },
      {
        ResourceType: 'volume',
        Tags: marks,
      },
    ],
    UserData: Buffer.from(
      userData,
      'utf8',
    )
      .toString('base64',),
  };
}

/**
 Makes the launch template of one machine through Amazon's own command.

 @param description - image, network, role, disk and end of the one machine

 @returns the template's id

 @example
 ```ts
 const templateId = await createLaunchTemplate(description);
 ```
 */
export async function createLaunchTemplate(
  description: AwsMachineDescription,
): Promise<string> {
  /**
   Region the machine stands in.
   */
  const { region, } = description;
  /**
   Tags that mark a thing as mvm's and name it.
   */
  const marks: readonly Tag[] = [
    {
      Key: 'Name',
      Value: `${VM_PREFIX}${description.name}`,
    },
    {
      Key: AWS_MARK_TAG,
      Value: AWS_MARK_VALUE,
    },
  ];
  return requiredText({
    path: [
      'LaunchTemplate',
      'LaunchTemplateId',
    ],
    value: await writeAws({
      args: [
        'ec2',
        'create-launch-template',
        '--launch-template-name',
        `${VM_PREFIX}${description.name}-${description.requestWord}`,
        '--tag-specifications',
        JSON.stringify([{
          ResourceType: 'launch-template',
          Tags: marks,
        },],),
        '--launch-template-data',
        JSON.stringify(awsLaunchTemplateData(description,),),
      ],
      region,
    },),
    what: 'ec2 create-launch-template',
  },);
}

/**
 Removes one launch template.

 @param region - its region

 @param templateId - its id

 @example
 ```ts
 await deleteLaunchTemplate({ region: 'us-east-1', templateId: 'lt-0' });
 ```
 */
export async function deleteLaunchTemplate({
  region,
  templateId,
}: {
  readonly region: string;
  readonly templateId: string;
},): Promise<void> {
  await tellWriteAws({
    args: [
      'ec2',
      'delete-launch-template',
      '--launch-template-id',
      templateId,
    ],
    region,
  },);
}

/**
 Launch templates mvm made in a region, by name and id.

 @param region - region asked

 @returns each template's name and id

 @example
 ```ts
 const templates = await awsLaunchTemplates('us-east-1');
 ```
 */
export async function awsLaunchTemplates(region: string,): Promise<readonly {
  readonly name: string;
  readonly id: string;
}[]> {
  /**
   What Amazon answered.
   */
  const answer = await readAws({
    args: [
      'ec2',
      'describe-launch-templates',
      '--filters',
      `Name=tag:${AWS_MARK_TAG},Values=${AWS_MARK_VALUE}`,
    ],
    region,
  },);
  return listAt({
    key: 'LaunchTemplates',
    value: answer,
    what: 'ec2 describe-launch-templates',
  },)
    .flatMap(function entry(template,) {
      /**
       Id of this template, or empty text when absent.
       */
      const rawId = at({
        path: ['LaunchTemplateId',],
        value: template,
      },);
      /**
       Name of this template, or empty text when absent.
       */
      const rawName = at({
        path: ['LaunchTemplateName',],
        value: template,
      },);
      /**
       Pair of this entry, when it carries both fields.
       */
      const id = ((typeof rawId) === 'string') ? rawId : '';
      /**
       Name text of this entry, when it carries one.
       */
      const name = ((typeof rawName) === 'string') ? rawName : '';
      return ((id === '') || (name === '')) ? [] : [{
        id,
        name,
      },];
    },);
}

/**
 Asks Amazon for one fleet request and drops the kept answers a refusal
 contradicts, whether the answer carried the refusals or the call failed whole.

 @param instanceTypes - types Amazon may choose among

 @param market - spot or on demand

 @param region - region asked

 @param templateId - launch template

 @returns what Amazon answered

 @throws {@link AwsCallError} when Amazon refuses the whole call, or its
 answer is not read

 */
async function askedFleetOutcome({
  instanceTypes,
  market,
  region,
  templateId,
}: {
  readonly instanceTypes: readonly string[];
  readonly market: AwsMarket;
  readonly region: string;
  readonly templateId: string;
},): Promise<AwsFleetOutcome> {
  try {
    /**
     What Amazon answered for the whole call.
     */
    const outcome = fleetOutcomeOf(await writeAws({
      args: [
        'ec2',
        'create-fleet',
        '--type',
        'instant',
        '--target-capacity-specification',
        JSON.stringify({
          DefaultTargetCapacityType: market,
          TotalTargetCapacity: 1,
        },),
        ...((market === 'spot')
          ? [
            '--spot-options',
            JSON.stringify({ AllocationStrategy: 'price-capacity-optimized', },),
          ]
          : [
            '--on-demand-options',
            JSON.stringify({ AllocationStrategy: 'lowest-price', },),
          ]),
        '--launch-template-configs',
        JSON.stringify([{
          LaunchTemplateSpecification: {
            LaunchTemplateId: templateId,
            Version: '1',
          },
          Overrides: instanceTypes.map(function override(type,) {
            return { InstanceType: type, };
          },),
        },],),
      ],
      region,
    },),);
    await noteAwsFleetRefusals({
      refusals: outcome.refusals,
      region,
    },);
    return outcome;
  }
  catch (error: unknown) {
    if ((error instanceof AwsCallError) && (!(error instanceof AwsUncertainError))) {
      /**
       Amazon's code, when it refused the whole call.
       */
      const code = amazonCodeOf(error.message,);
      if (code !== '') {
        await noteAwsFleetRefusals({
          refusals: [{
            code,
            message: error.message,
          },],
          region,
        },);
      }
    }
    throw error;
  }
}

/**
 Asks for one machine of one of these types, rented this way.

 Spot asks the pool least likely to be taken back among the cheap ones
 (`price-capacity-optimized`); on demand asks the cheapest type.

 @param instanceTypes - types Amazon may choose among

 @param market - spot or on demand

 @param region - region asked

 @param templateId - launch template

 @returns the machine made, or why none was

 @throws {@link AwsCallError} when Amazon refuses the whole request, or its
 answer is not read, in which case whether a machine was made is not known

 @example
 ```ts
 const outcome = await createFleetOfOne({ instanceTypes: ['m7i.xlarge'], market: 'spot', region: 'us-east-1', templateId: 'lt-0' });
 ```
 */
export async function createFleetOfOne({
  instanceTypes,
  market,
  region,
  templateId,
}: {
  readonly instanceTypes: readonly string[];
  readonly market: AwsMarket;
  readonly region: string;
  readonly templateId: string;
},): Promise<AwsFleetOutcome> {
  /**
   What Amazon answered, or the refusal it threw, whose codes drop what they
   contradict.
   */
  return await askedFleetOutcome({
    instanceTypes,
    market,
    region,
    templateId,
  },);
}
