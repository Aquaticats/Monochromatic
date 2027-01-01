/**
 A local HTTP server standing in for Amazon's EC2 Query, Service Quotas and
 Price List roots, and an `aws` executable on the sandbox's path that counts
 every program started and answers the credential call.

 Every value comes from the case's world (`fixture.aws-world.ts`) or is made up;
 no account is asked anything. The XML and JSON shapes are those the direct
 readers' installed model and recorded answers use
 (`fixture.aws-direct-answers.ts`).

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex, no-restricted-syntax/no-nullish-union, eslint/prefer-named-capture-group, eslint/require-unicode-regexp, eslint/prefer-destructuring, eslint/init-declarations, typescript/no-base-to-string, typescript/no-unsafe-type-assertion, typescript/no-unsafe-assignment, typescript/no-unsafe-member-access, test-import/require-eventual-artifact -- the local Amazon stand-in parses fixed query keys and error lines, mirrors the EC2 answer model table and serves test-only XML/JSON */


import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { createHash, } from 'node:crypto';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import { join, } from 'node:path';

import {
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

import ec2AnswerShapes from './ec2-answer-shapes.json' with { type: 'json' };
import iamAnswerShapes from './iam-answer-shapes.json' with { type: 'json' };
import stsAnswerShapes from './sts-answer-shapes.json' with { type: 'json' };
import {
  MADE_UP_ACCESS_KEY,
  MADE_UP_SECRET_KEY,
  MADE_UP_SESSION_TOKEN,
} from './fixture.aws-direct-answers.ts';
import {
  answerMachineCall,
} from './fixture.aws-machines-stand-in.ts';
import type {
  AwsWorld,
  WorldRegion,
  WorldType,
} from './fixture.aws-world.ts';
import {
  writeExecutable,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Types

/**
 One request the local server received.
 */
export type DirectServerRequest = {
  readonly action: string;
  readonly body: string;
  readonly method: string;
  readonly path: string;
  readonly query: string;
  readonly region: string;
  readonly service: string;
  readonly target: string;
};

/**
 What the local server answers one request.
 */
export type DirectServerAnswer = {
  readonly body: string;
  readonly headers?: Readonly<Record<string, string>>;
  readonly status?: number;
};

/**
 Sentinel an override returns for a request the world answers.
 */
export const NO_ANSWER_OVERRIDE: unique symbol = Symbol('the world answers this request');

/**
 Sentinel a parsed price list filter returns when the entry is not a filter.
 */
const NO_PRODUCT_FILTER: unique symbol = Symbol('the entry is not a price list filter');

/**
 A per-request answer for the server, or the sentinel to let the world answer.
 */
export type DirectServerOverride = (
  request: DirectServerRequest,
) => DirectServerAnswer | typeof NO_ANSWER_OVERRIDE;

/**
 A running local Amazon server.
 */
export type DirectServer = AsyncDisposable & {
  readonly apiUrl: string;
  readonly requests: readonly DirectServerRequest[];
};

/**
 The program's failure text and status when the credential call must fail.
 */
export type CredentialsFailure = {
  readonly said: string;
  readonly status: number;
};

//endregion Types

//region Answers

/**
 Instance types of the whole world, each once, as the stand-in `aws` answers
 them.

 @param world - the case's world

 @returns the types
 */
function everyTypeOf(world: AwsWorld,): readonly WorldType[] {
  /**
   Types by name, first one kept.
   */
  const byName = new Map<string, WorldType>();
  for (const region of Object.values(world.regions,)) {
    for (const type of region.types ?? []) {
      if (!byName.has(type.name,))
        byName.set(
          type.name,
          type,
        );
    }
  }
  return Array.from(byName.values(),);
}

/**
 XML of `ec2 describe-regions`.

 @param world - the case's world

 @returns the answer body
 */
function regionsXml(world: AwsWorld,): string {
  /**
   One item per enabled region.
   */
  const items = Object.keys(world.regions,)
    .map(function item(region,) {
      return `<item><regionName>${region}</regionName><optInStatus>opt-in-not-required</optInStatus></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><regionInfo>${items}</regionInfo></DescribeRegionsResponse>`;
}

/**
 XML of `ec2 describe-instance-types`.

 @param world - the case's world

 @returns the answer body
 */
function instanceTypesXml(world: AwsWorld,): string {
  /**
   One item per type.
   */
  const items = everyTypeOf(world,)
    .map(function item(type,) {
      /**
       Supported architectures of this type.
       */
      const architectures = (type.architectures ?? ['x86_64',])
        .map(function architecture(name,) {
          return `<item>${name}</item>`;
        },)
        .join('',);
      /**
       Supported usage classes of this type.
       */
      const usageClasses = (type.usageClasses ?? [
        'on-demand',
        'spot',
      ]).map(function usageClass(name,) {
        return `<item>${name}</item>`;
      },)
        .join('',);
      /**
       Supported virtualization types of this type.
       */
      const virtualization = (type.virtualization ?? ['hvm',])
        .map(function kind(name,) {
          return `<item>${name}</item>`;
        },)
        .join('',);
      return `<item><instanceType>${type.name}</instanceType><burstablePerformanceSupported>${String(type.burstable === true,)}</burstablePerformanceSupported><supportedUsageClasses>${usageClasses}</supportedUsageClasses><supportedVirtualizationTypes>${virtualization}</supportedVirtualizationTypes><processorInfo><supportedArchitectures>${architectures}</supportedArchitectures></processorInfo><vCpuInfo><defaultVCpus>${String(type.vcpus,)}</defaultVCpus></vCpuInfo><memoryInfo><sizeInMiB>${String(type.memoryMiB,)}</sizeInMiB></memoryInfo></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeInstanceTypesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><instanceTypeSet>${items}</instanceTypeSet></DescribeInstanceTypesResponse>`;
}

/**
 XML of `ec2 describe-spot-price-history` for the types asked.

 @param asked - instance types the request names

 @param said - what the case says of that region

 @returns the answer body
 */
function spotPricesXml({
  asked,
  said,
}: {
  readonly asked: readonly string[];
  readonly said: WorldRegion;
},): string {
  /**
   One item per price of a type asked.
   */
  const items = (said.spot ?? []).filter(function isAsked(price,) {
    return (asked.length === 0) || asked.includes(price.type,);
  },)
    .map(function item(price,) {
      return `<item><availabilityZone>${price.zone}</availabilityZone><instanceType>${price.type}</instanceType><productDescription>Linux/UNIX</productDescription><spotPrice>${price.usd}</spotPrice><timestamp>${price.since ?? '2026-12-25T05:00:00+00:00'}</timestamp></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeSpotPriceHistoryResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><spotPriceHistorySet>${items}</spotPriceHistorySet></DescribeSpotPriceHistoryResponse>`;
}

/**
 One filter of a `pricing get-products` request body, when it is one.

 @param value - parsed entry of the body's `Filters` list

 @returns the field and value, or `undefined` when the entry is not a filter
 */
function productFilterOf(value: unknown,): {
  readonly field: string;
  readonly value: string;
} | typeof NO_PRODUCT_FILTER {
  if (!isRecord(value,))
    return NO_PRODUCT_FILTER;
  if (((typeof value.Field) !== 'string') || ((typeof value.Value) !== 'string'))
    return NO_PRODUCT_FILTER;
  return {
    field: value.Field,
    value: value.Value,
  };
}

/**
 JSON of `pricing get-products` for the region its filters name.

 @param body - parsed request body

 @param world - the case's world

 @returns the answer
 */
function productsAnswer({
  body,
  world,
}: {
  readonly body: unknown;
  readonly world: AwsWorld;
},): DirectServerAnswer {
  /**
   Filters the body names, when it names any.
   */
  const rawFilters = (isRecord(body,) && Array.isArray(body.Filters,)) ? body.Filters : [];
  /**
   Filter naming the region.
   */
  const regionFilter = rawFilters.map(productFilterOf,)
    .find(function isRegion(filter,) {
      return (filter !== NO_PRODUCT_FILTER) && (filter.field === 'regionCode');
    },);
  /**
   Region priced.
   */
  const region = ((regionFilter === undefined) || (regionFilter === NO_PRODUCT_FILTER))
    ? ''
    : regionFilter.value;
  /**
   On-demand prices the case gives the region.
   */
  const priced = world.regions[region];
  /**
   On-demand prices of the region.
   */
  const listed = priced?.onDemand ?? {};
  return {
    body: JSON.stringify({
      FormatVersion: 'aws_v1',
      PriceList: Object.entries(listed,)
        .map(function product([instanceType, usd,]: readonly [
          string,
          string,
        ],) {
          return JSON.stringify({
            product: { attributes: { instanceType, }, },
            serviceCode: 'AmazonEC2',
            terms: {
              OnDemand: {
                'SKU.TERM': {
                  priceDimensions: {
                    'SKU.TERM.RATE': {
                      pricePerUnit: { USD: usd, },
                      unit: 'Hrs',
                    },
                  },
                },
              },
            },
          },);
        },),
    },),
    headers: { 'content-type': 'application/x-amz-json-1.1', },
  };
}

//region Machine requests

/**
 XML-escapes one text value.

 @param value - text

 @returns escaped text
 */
function xmlEscape(value: string,): string {
  return value
    .replaceAll(
    '&',
    '&amp;',
    )
    .replaceAll(
    '<',
    '&lt;',
    )
    .replaceAll(
    '>',
    '&gt;',
    )
    .replaceAll(
    '"',
    '&quot;',
    )
    .replaceAll(
    "'",
    '&apos;',
    );
}

/**
 XML namespace of each Query service the local server answers.
 */
const QUERY_NAMESPACES: Readonly<Record<'ec2' | 'iam' | 'sts', string>> = {
  ec2: 'http://ec2.amazonaws.com/doc/2016-11-15/',
  iam: 'https://iam.amazonaws.com/doc/2010-05-08/',
  sts: 'https://sts.amazonaws.com/doc/2011-06-15/',
};

/**
 Serializes one CLI-shaped Query answer back into Query XML.

 @param operation - operation name

 @param service - Query service that answers

 @param value - CLI-shaped JSON value

 @returns XML text
 */
function queryXmlOf({
  operation,
  service,
  value,
}: {
  readonly operation: string;
  readonly service: 'ec2' | 'iam' | 'sts';
  readonly value: unknown;
},): string {
  /**
   Model table.
   */
  const table = (service === 'iam'
    ? iamAnswerShapes
    : ((service === 'sts') ? stsAnswerShapes : ec2AnswerShapes)) as unknown as {
      readonly operations: Readonly<Record<string, {
        readonly resultWrapper?: string;
        readonly root: string;
        readonly shape?: string;
      }>>;
      readonly shapes: Readonly<Record<string, unknown>>;
    };
  /**
   Operation definition.
   */
  const definition = table.operations[operation];
  if (definition === undefined)
    return `<?xml version="1.0" encoding="UTF-8"?><${operation}Response xmlns="${QUERY_NAMESPACES[service]}"/>`;
  /**
   Scalars.
   */
  const scalars = new Set([
    'blob',
    'boolean',
    'double',
    'float',
    'integer',
    'long',
    'string',
    'timestamp',
  ],);
  /**
   Serializes the body of one shape inside a tag.

   @param shapeName - shape name

   @param item - value

   @returns XML children
   */
  function bodyOf({
    item,
    shapeName,
  }: {
    readonly item: unknown;
    readonly shapeName: string;
  },): string {
    if (scalars.has(shapeName,))
      return xmlEscape(String(item ?? '',),);
    /**
     Shape definition.
     */
    const shape = table.shapes[shapeName] as undefined | {
      readonly kind: 'list';
      readonly member: string;
      readonly tag: string;
    } | {
      readonly kind: 'structure';
      readonly members: Readonly<Record<string, {
        readonly shape: string;
        readonly tag: string
      }>>;
    } | { readonly kind: string; };
    if (shape === undefined)
      return '';
    if (shape.kind === 'list') {
      if (!isUnknownArray(item,))
        return '';
      /**
       List shape with its member.
       */
      const listShape = shape as {
        readonly member: string;
        readonly tag: string
      };
      return item.map(function one(member,) {
        return `<${listShape.tag}>${bodyOf({
          item: member,
          shapeName: listShape.member,
        },)}</${listShape.tag}>`;
      },)
        .join('',);
    }
    if (shape.kind === 'structure') {
      if (!isRecord(item,))
        return '';
      /**
       Structure shape with its members.
       */
      const structure = shape as { readonly members: Readonly<Record<string, {
        readonly shape: string;
        readonly tag: string
      }>>; };
      /**
       XML of each member present.
       */
      const parts: string[] = [];
      for (const [memberName, member] of Object.entries(structure.members,)) {
        if (!(memberName in item))
          continue;
        parts.push(`<${member.tag}>${bodyOf({
          item: item[memberName],
          shapeName: member.shape,
        },)}</${member.tag}>`,);
      }
      return parts.join('',);
    }
    return '';
  }
  /**
   XML inside the root, wrapped in the result element when the service uses one.
   */
  const inner = (definition.shape === undefined)
    ? ''
    : bodyOf({
      item: value,
      shapeName: definition.shape,
    },);
  /**
   Result-wrapped body of an IAM or STS answer.
   */
  const wrapped = (definition.resultWrapper === undefined)
    ? inner
    : `<${definition.resultWrapper}>${inner}</${definition.resultWrapper}>`;
  return `<?xml version="1.0" encoding="UTF-8"?><${definition.root} xmlns="${QUERY_NAMESPACES[service]}">${wrapped}</${definition.root}>`;
}

/**
 CLI option name of one EC2 action.

 @param action - action such as `DescribeInstances`

 @returns word such as `describe-instances`
 */
function kebabAction(action: string,): string {
  return action.replaceAll(
    /([a-z0-9])([A-Z])/g,
    '$1-$2',
  )
    .toLowerCase();
}

/**
 Filter words of one query form.

 @param form - form body

 @returns `Name=...,Values=...` words
 */
function filterWordsOf(form: URLSearchParams,): string[] {
  /**
   Names by filter number.
   */
  const names = new Map<string, string>();
  /**
   Values by filter number.
   */
  const values = new Map<string, string[]>();
  for (const [key, value] of form.entries()) {
    /**
     Match of one filter key.
     */
    const named = /^Filter\.(\d+)\.Name$/.exec(key,);
    if (named?.[1] !== undefined) {
      names.set(
        named[1],
        value,
      );
      continue;
    }
    /**
     Match of one filter value key.
     */
    const valued = /^Filter\.(\d+)\.Value\.(\d+)$/.exec(key,);
    if (valued?.[1] !== undefined) {
      /**
       Values of this filter so far.
       */
      const held = values.get(valued[1]) ?? [];
      held.push(value,);
      values.set(
        valued[1],
        held,
      );
    }
  }
  /**
   Filter words built from the form.
   */
  const words: string[] = [];
  for (const [number, name] of names.entries()) {
    words.push(`Name=${name},Values=${(values.get(number) ?? []).join(',',)}`,);
  }
  return words;
}

/**
 Tag specification list from one Query form.

 @param form - form body

 @param prefix - flattened list name

 @returns tag specifications in JSON shape
 */
function tagSpecificationsOf({
  form,
  prefix,
}: {
  readonly form: URLSearchParams;
  readonly prefix: string;
},): {
  ResourceType: string;
  Tags: {
    Key: string;
    Value: string
  }[]
}[] {
  /**
   Specifications by number.
   */
  const specs = new Map<string, {
    ResourceType: string;
    Tags: Map<string, {
      Key?: string;
      Value?: string
    }>
  }>();
  for (const [key, value] of form.entries()) {
    /**
     Pattern of a specification's fields.
     */
    const match = new RegExp(`^${prefix}\\.(\\d+)\\.(.*)$`,).exec(key,);
    if ((match?.[1] === undefined) || (match[2] === undefined))
      continue;
    /**
     Number of this specification.
     */
    const number = match[1];
    /**
     Field path.
     */
    const field = match[2];
    /**
     Specification held.
     */
    const held = specs.get(number) ?? {
      ResourceType: '',
      Tags: new Map(),
    };
    if (field === 'ResourceType') {
      held.ResourceType = value;
    }
    else {
      /**
       Match of one tag field.
       */
      const tagMatch = /^Tag\.(\d+)\.(Key|Value)$/.exec(field,);
      if ((tagMatch?.[1] !== undefined) && ((tagMatch[2] === 'Key') || (tagMatch[2] === 'Value'))) {
        /**
         Tag held.
         */
        const tag = held.Tags
          .get(tagMatch[1])
          ?? {};
        tag[tagMatch[2] as 'Key' | 'Value'] = value;
        held.Tags
          .set(
          tagMatch[1],
          tag,
          );
      }
    }
    specs.set(
      number,
      held,
    );
  }
  /**
   Tag specifications built from the form.
   */
  const specifications: {
    ResourceType: string;
    Tags: {
      Key: string;
      Value: string;
    }[];
  }[] = [];
  for (const spec of specs.values()) {
    /**
     Tags of this specification.
     */
    const tags: {
      Key: string;
      Value: string
    }[] = [];
    for (const tag of spec.Tags
      .values()) {
      if ((tag.Key !== undefined) && (tag.Value !== undefined))
        tags.push({
          Key: tag.Key,
          Value: tag.Value,
        },);
    }
    specifications.push({
      ResourceType: spec.ResourceType,
      Tags: tags,
    },);
  }
  return specifications;
}

/**
 Synthetic `aws` words for the machine stand-in, from one direct EC2 request.

 @param request - recorded request

 @param form - form body

 @returns its `aws` arguments
 */
function ec2ArgvOf({
  form,
  request,
}: {
  readonly form: URLSearchParams;
  readonly request: DirectServerRequest;
},): string[] {
  /**
   Service and operation words.
   */
  const head = [
    'ec2',
    kebabAction(request.action,),
  ];
  if ([
    `DescribeInstances`,
    `DescribeSecurityGroups`,
    `DescribeVpcs`,
    `DescribeLaunchTemplates`,
  ].includes(request.action,)) {
    return [
      ...head,
      '--filters',
      ...filterWordsOf(form,),
    ];
  }
  if (request.action === 'DescribeImages') {
    /**
     Image ids asked.
     */
    const ids: string[] = [];
    for (const [key, value] of form.entries()) {
      if (/^ImageId\.\d+$/.test(key,))
        ids.push(value,);
    }
    return [
      ...head,
      ...((ids.length === 0) ? [] : [
        '--image-ids',
        ...ids
      ]),
      ...((filterWordsOf(form,)
        .length
        === 0) ? [] : [
          '--filters',
          ...filterWordsOf(form,)
        ]),
    ];
  }
  if (request.action === 'CreateDefaultVpc')
    return head;
  if (request.action === 'CreateSecurityGroup') {
    return [
      ...head,
      '--group-name',
      form.get('GroupName',) ?? '',
      '--description',
      form.get('GroupDescription',) ?? '',
      '--vpc-id',
      form.get('VpcId',) ?? '',
      '--tag-specifications',
      JSON.stringify(tagSpecificationsOf({
        form,
        prefix: 'TagSpecification',
      }),),
    ];
  }
  if (request.action === 'CreateImage') {
    return [
      ...head,
      '--instance-id',
      form.get('InstanceId',) ?? '',
      '--name',
      form.get('Name',) ?? '',
      '--description',
      form.get('Description',) ?? '',
      ...((form.get('NoReboot',) === 'true') ? ['--no-reboot'] : []),
      '--tag-specifications',
      JSON.stringify(tagSpecificationsOf({
        form,
        prefix: 'TagSpecification',
      }),),
    ];
  }
  if (request.action === 'DeregisterImage')
    return [
      ...head,
      '--image-id',
      form.get('ImageId',) ?? '',
    ];
  if (request.action === 'DeleteSnapshot')
    return [
      ...head,
      '--snapshot-id',
      form.get('SnapshotId',) ?? '',
    ];
  if (request.action === 'CreateLaunchTemplate') {
    return [
      ...head,
      '--launch-template-name',
      form.get('LaunchTemplateName',) ?? '',
      '--launch-template-data',
      JSON.stringify({ TagSpecifications: tagSpecificationsOf({
        form,
        prefix: 'LaunchTemplateData.TagSpecification',
      }), },),
      '--tag-specifications',
      JSON.stringify(tagSpecificationsOf({
        form,
        prefix: 'TagSpecification',
      }),),
    ];
  }
  if (request.action === 'DeleteLaunchTemplate')
    return [
      ...head,
      '--launch-template-id',
      form.get('LaunchTemplateId',) ?? '',
    ];;
  if (request.action === 'TerminateInstances') {
    /**
     Ids named.
     */
    const ids: string[] = [];
    for (const [key, value] of form.entries()) {
      if (/^InstanceId\.\d+$/.test(key,))
        ids.push(value,);
    }
    return [
      ...head,
      '--instance-ids',
      ...ids,
    ];
  }
  if (request.action === 'CreateFleet') {
    /**
     Market of the request.
     */
    const market = form.get('TargetCapacitySpecification.DefaultTargetCapacityType',) ?? '';
    /**
     Instance types of the overrides.
     */
    const types: string[] = [];
    for (const [key, value] of form.entries()) {
      if (/^LaunchTemplateConfigs\.1\.Overrides\.\d+\.InstanceType$/.test(key,))
        types.push(value,);
    }
    return [
      ...head,
      '--type',
      form.get('Type',) ?? 'instant',
      '--target-capacity-specification',
      JSON.stringify({
        DefaultTargetCapacityType: market,
        TotalTargetCapacity: 1,
      },),
      '--launch-template-configs',
      JSON.stringify([{
        LaunchTemplateSpecification: {
          LaunchTemplateId: form.get('LaunchTemplateConfigs.1.LaunchTemplateSpecification.LaunchTemplateId',) ?? '',
          Version: form.get('LaunchTemplateConfigs.1.LaunchTemplateSpecification.Version',) ?? '1',
        },
        Overrides: types.map(function one(type,) {
          return { InstanceType: type, };
        },),
      },],),
    ];
  }
  return head;
}

/**
 Synthetic `aws` words for the machine stand-in, from one direct scheduler request.

 @param request - recorded request

 @returns its `aws` arguments
 */
function schedulerArgvOf(request: DirectServerRequest,): string[] {
  /**
   Service and operation words.
   */
  const head = [
    'scheduler',
    kebabAction(request.action,),
  ];
  /**
   Last path word, which is the schedule name when the path names one.
   */
  const pathParts = request.path
    .split('/',)
    .filter(function notEmpty(part,) {
      return part !== '';
    },);
  /**
   Schedule name.
   */
  const name = decodeURIComponent(pathParts.at(-1) ?? '',);
  if (request.action === 'DeleteSchedule')
    return [
      ...head,
      '--name',
      name,
    ];
  if (request.action === 'ListSchedules')
    return head;
  /**
   Parsed body of the create.
   */
  const body: unknown = JSON.parse(request.body || '{}',);
  if (!isRecord(body,))
    return [
      ...head,
      '--name',
      name,
    ];
  return [
    ...head,
    '--name',
    name,
    '--schedule-expression',
    String(body.ScheduleExpression ?? '',),
    '--schedule-expression-timezone',
    String(body.ScheduleExpressionTimezone ?? '',),
    '--flexible-time-window',
    JSON.stringify(body.FlexibleTimeWindow ?? {},),
    '--action-after-completion',
    String(body.ActionAfterCompletion ?? '',),
    '--target',
    JSON.stringify(body.Target ?? {},),
  ];
}

/**
 Synthetic `aws` words for the machine stand-in, from one direct IAM or STS
 request.

 @param form - form body

 @param request - recorded request

 @returns its `aws` arguments
 */
function iamStsArgvOf({
  form,
  request,
}: {
  readonly form: URLSearchParams;
  readonly request: DirectServerRequest;
},): string[] {
  /**
   Service and operation words.
   */
  const head = [
    request.service,
    kebabAction(request.action,),
  ];
  if (request.action === 'GetCallerIdentity')
    return head;
  if ((request.action === 'GetInstanceProfile') || (request.action === 'CreateInstanceProfile'))
    return [
      ...head,
      '--instance-profile-name',
      form.get('InstanceProfileName',) ?? '',
    ];
  if ((request.action === 'GetRole') || (request.action === 'CreateRole'))
    return [
      ...head,
      '--role-name',
      form.get('RoleName',) ?? '',
      ...((request.action === 'CreateRole')
        ? [
          '--assume-role-policy-document',
          form.get('AssumeRolePolicyDocument',) ?? '',
          '--permissions-boundary',
          form.get('PermissionsBoundary',) ?? '',
        ]
        : []),
    ];
  if ((request.action === 'GetRolePolicy') || (request.action === 'PutRolePolicy'))
    return [
      ...head,
      '--role-name',
      form.get('RoleName',) ?? '',
      '--policy-name',
      form.get('PolicyName',) ?? '',
      ...((request.action === 'PutRolePolicy')
        ? [
          '--policy-document',
          form.get('PolicyDocument',) ?? '',
        ]
        : []),
    ];
  if (request.action === 'AddRoleToInstanceProfile')
    return [
      ...head,
      '--instance-profile-name',
      form.get('InstanceProfileName',) ?? '',
      '--role-name',
      form.get('RoleName',) ?? '',
    ];
  return head;
}

/**
 Client token of one machine request, empty when it carries none.

 @param request - recorded request

 @returns the token
 */
function clientTokenOf(request: DirectServerRequest,): string {
  if (request.service === 'scheduler') {
    if (request.action === 'DeleteSchedule')
      return new URLSearchParams(request.query,).get('clientToken',) ?? '';
    /**
     Parsed body of the create.
     */
    const body: unknown = JSON.parse(request.body || '{}',);
    return (isRecord(body,) && ((typeof body.ClientToken) === 'string')) ? body.ClientToken : '';
  }
  return new URLSearchParams(request.body,).get('ClientToken',) ?? '';
}

/**
 File holding the idempotent answer of one client token.

 @param state - case state folder

 @param key - service, operation and token

 @returns its path
 */
function tokenFile({
  key,
  state,
}: {
  readonly key: string;
  readonly state: string;
},): string {
  return join(
    state,
    'direct-tokens',
    `${createHash('sha256',)
      .update(key,)
      .digest('hex',)}.json`,
  );
}

/**
 Answers one machine or scheduler request through the machine stand-in,
 converting the answer to EC2 XML or REST-JSON and keeping one answer per client
 token.

 @param request - recorded request

 @param state - case state folder

 @param world - case world

 @returns the HTTP answer
 */
async function machineAnswer({
  request,
  state,
  world,
}: {
  readonly request: DirectServerRequest;
  readonly state: string;
  readonly world: AwsWorld;
},): Promise<DirectServerAnswer> {
  /**
   Whether this is a scheduler request.
   */
  const scheduler = request.service === 'scheduler';
  /**
   Client token carried, empty when none.
   */
  const token = clientTokenOf(request,);
  /**
   Token key of this operation.
   */
  const key = `${request.service} ${request.action} ${token}`;
  if (token !== '') {
    try {
      /**
       Stored answer of this token.
       */
      const heldFile = await readFile(
        tokenFile({
          key,
          state,
        }),
        'utf8',
      );
      return JSON.parse(heldFile,) as DirectServerAnswer;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT')))
        throw error;
    }
  }
  /**
   Machine scenarios without the answer cut, which is applied here after the
   token answer is kept.
   */
  const machines = {
    ...world.machines,
  };
  delete machines.loses;
  /**
   Form body of an EC2, IAM or STS request.
   */
  const form = new URLSearchParams(request.body,);
  /**
   Whether the request is an IAM or STS Query call.
   */
  const query = (request.service === 'iam') || (request.service === 'sts');
  /**
   What the stand-in answered.
   */
  const answered = await answerMachineCall({
    argv: scheduler
      ? schedulerArgvOf(request,)
      : (query
        ? iamStsArgvOf({
          form,
          request,
        },)
        : ec2ArgvOf({
          form,
          request,
        },)),
    operation: `${request.service} ${kebabAction(request.action,)}`,
    region: request.region,
    stateDirectory: state,
    world: machines,
  },);
  /**
   Whether this answer ended machines the local server should report terminated.
   */
  const finishesMachines = (request.action === 'TerminateInstances')
    && (answered.failure === undefined)
    // oxlint-disable-next-line stylistic/chain-per-line -- one short condition of three parts
    && (world.machines?.neverTerminates !== true);
  if (finishesMachines) {
    /**
     Ids the request terminated.
     */
    const ids: string[] = [];
    /**
     Form body carrying the instance ids.
     */
    const terminateForm = new URLSearchParams(request.body,);
    for (const [formKey, value] of terminateForm.entries()) {
      if (/^InstanceId\.\d+$/.test(formKey,))
        ids.push(value,);
    }
    await answerMachineCall({
      argv: [
        'ec2',
        'wait',
        'instance-terminated',
        '--instance-ids',
        ...ids,
      ],
      operation: 'ec2 wait',
      region: request.region,
      stateDirectory: state,
      world: machines,
    },);
  }
  /**
   HTTP answer built from what the stand-in answered.
   */
  let answer: DirectServerAnswer;
  if (answered.failure !== undefined) {
    /**
     Code of the refusal, from its CLI-shaped line.
     */
    const code = /An error occurred \(([^)]+)\) when calling the [^ ]+ operation: (.*)$/s.exec(answered.failure
      .message,);
    /**
     Amazon's code.
     */
    const errorCode = code?.[1] ?? 'InternalError';
    /**
     Amazon's words.
     */
    const message = code?.[2]
      ?? answered.failure
        .message;
    /**
     HTTP status of the refusal.
     */
    const status = (answered.failure
      .status
      === 254) ? 400 : answered.failure
        .status;
    answer = scheduler
      ? {
        body: JSON.stringify({ Message: message, },),
        headers: {
          'content-type': 'application/json',
          'x-amzn-errortype': errorCode,
        },
        status,
      }
      : {
        body: query
          ? `<?xml version="1.0" encoding="UTF-8"?><ErrorResponse xmlns="${QUERY_NAMESPACES[request.service as 'iam' | 'sts']}"><Error><Type>Sender</Type><Code>${xmlEscape(errorCode,)}</Code><Message>${xmlEscape(message,)}</Message></Error><RequestId>made-up</RequestId></ErrorResponse>`
          : `<?xml version="1.0" encoding="UTF-8"?><Response><Errors><Error><Code>${xmlEscape(errorCode,)}</Code><Message>${xmlEscape(message,)}</Message></Error></Errors><RequestID>made-up</RequestID></Response>`,
        headers: { 'content-type': 'text/xml', },
        status,
      };
  }
  else if (answered.text !== undefined) {
    answer = {
      body: answered.text,
      headers: { 'content-type': 'text/plain', },
    };
  }
  else {
    /**
     JSON the stand-in answered.
     */
    const json = answered.json ?? {};
    answer = scheduler
      ? {
        body: JSON.stringify(json,),
        headers: { 'content-type': 'application/json', },
      }
      : {
        body: queryXmlOf({
          operation: request.action,
          service: query ? (request.service as 'iam' | 'sts') : 'ec2',
          value: json,
        },),
        headers: { 'content-type': 'text/xml', },
      };
  }
  if ((token !== '') && (answer.status === undefined)) {
    await mkdir(
      join(
        state,
        'direct-tokens',
      ),
      { recursive: true, },
    );
    await writeFile(
      tokenFile({
        key,
        state,
      }),
      JSON.stringify(answer,),
    );
  }
  if (world.machines
    ?.loses
    === `${request.service} ${kebabAction(request.action,)}`) {
    return {
      body: '{"cut off',
      headers: { 'content-type': scheduler ? 'application/json' : 'text/xml', },
    };
  }
  return answer;
}

/**
 Action name of one scheduler request, from its method and path.

 @param method - HTTP method

 @param parts - path parts after the host

 @returns the action, or empty text when the path is not a scheduler path
 */
function schedulerActionOf({
  method,
  parts,
}: {
  readonly method: string;
  readonly parts: readonly string[];
},): string {
  if ((parts[0] !== 'scheduler') || (parts[2] !== 'schedules'))
    return '';
  if (method === 'POST')
    return 'CreateSchedule';
  if (method === 'DELETE')
    return 'DeleteSchedule';
  if (parts.length >= 4)
    return 'GetSchedule';
  return 'ListSchedules';
}

/**
 Whether one request concerns machines, schedules or standing things the machine
 stand-in answers.

 @param request - recorded request

 @returns whether it is such a request
 */
function isMachineRequest(request: DirectServerRequest,): boolean {
  if (request.service === 'scheduler')
    return true;
  if ((request.service === 'iam') || (request.service === 'sts'))
    return true;
  if (request.service !== 'ec2')
    return false;
  return [
    'CreateDefaultVpc',
    'CreateFleet',
    'CreateImage',
    'CreateLaunchTemplate',
    'CreateSecurityGroup',
    'DeregisterImage',
    'DeleteLaunchTemplate',
    'DeleteSnapshot',
    'DescribeImages',
    'DescribeInstances',
    'DescribeLaunchTemplates',
    'DescribeSecurityGroups',
    'DescribeVpcs',
    'TerminateInstances',
  ].includes(request.action,);
}

//endregion Machine requests

/**
 Answers one request from the case's world.

 @param request - the recorded request

 @param world - the case's world

 @returns the answer
 */
function worldAnswer({
  request,
  world,
}: {
  readonly request: DirectServerRequest;
  readonly world: AwsWorld;
},): DirectServerAnswer {
  /**
   What the case says of this region.
   */
  const said: WorldRegion = world.regions[request.region] ?? {};
  if (request.service === 'ec2') {
    /**
     Form body of the query request.
     */
    const form = new URLSearchParams(request.body,);
    if (request.action === 'DescribeRegions') {
      return {
        body: regionsXml(world,),
        headers: { 'content-type': 'text/xml', },
      };
    }
    if (request.action === 'DescribeInstanceTypes') {
      return {
        body: instanceTypesXml(world,),
        headers: { 'content-type': 'text/xml', },
      };
    }
    if (request.action === 'DescribeSpotPriceHistory') {
      /**
       Types named by the request.
       */
      const asked: string[] = [];
      for (let index = 1; ; index += 1) {
        /**
         Instance type at this one-based position.
         */
        const type = form.get(`InstanceType.${String(index,)}`,);
        if (type === null)
          break;
        asked.push(type,);
      }
      return {
        body: spotPricesXml({
          asked,
          said,
        },),
        headers: { 'content-type': 'text/xml', },
      };
    }
    return {
      body: '<?xml version="1.0" encoding="UTF-8"?><DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><reservationSet/></DescribeInstancesResponse>',
      headers: { 'content-type': 'text/xml', },
    };
  }
  /**
   Parsed JSON body of the request.
   */
  const parsed: unknown = JSON.parse(request.body,);
  /**
   Quota code asked.
   */
  const code = (isRecord(parsed,) && ((typeof parsed.QuotaCode) === 'string'))
    ? parsed.QuotaCode
    : undefined;
  if (request.action === 'ListServiceQuotas') {
    /**
     Value the case gives the code, when it gives one.
     */
    const value = (code === undefined) ? undefined : said.quotas?.[code];
    return {
      body: JSON.stringify({ Quotas: (value === undefined)
        ? []
        : [{
          QuotaCode: code,
          Value: value,
        },], },),
      headers: { 'content-type': 'application/x-amz-json-1.1', },
    };
  }
  if (request.action === 'GetAWSDefaultServiceQuota') {
    return {
      body: JSON.stringify({ Quota: {
        QuotaCode: code,
        Value: (code === undefined) ? undefined : said.defaultQuotas?.[code],
      }, },),
      headers: { 'content-type': 'application/x-amz-json-1.1', },
    };
  }
  return productsAnswer({
    body: parsed,
    world,
  },);
}

//endregion Answers

//region Server

/**
 Records one request and writes its answer.

 @param request - incoming request

 @param response - outgoing response

 @param options - the recorded list, the world and the optional override
 */
async function serve({
  options,
  request,
  response,
}: {
  readonly options: {
    readonly override?: DirectServerOverride;
    readonly requests: DirectServerRequest[];
    readonly state?: string;
    readonly world: AwsWorld;
  };
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
},): Promise<void> {
  /**
   Chunks of the body.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of request) {
    chunks.push(Buffer.isBuffer(chunk,)
      ? chunk
      : Buffer.from(String(chunk,),),);
  }
  /**
   Body text.
   */
  const body = Buffer.concat(chunks,)
    .toString('utf8',);
  /**
   URL asked, parsed.
   */
  const url = new URL(
    request.url ?? '/',
    'http://127.0.0.1',
  );
  /**
   Path parts: service and region.
   */
  const parts = url.pathname
    .split('/',)
    .filter(function notEmpty(part,) {
      return part !== '';
    },);
  /**
   Target header of a JSON protocol call.
   */
  const target = String(request.headers['x-amz-target'] ?? '',);
  /**
   Recorded request.
   */
  const recorded: DirectServerRequest = {
    action: (target === '')
      ? (new URLSearchParams(body,).get('Action',) ?? schedulerActionOf({
        method: request.method ?? '',
        parts,
      },))
      : target.slice(target.lastIndexOf('.',) + 1,),
    body,
    method: request.method ?? '',
    path: `/${parts.slice(2,)
      .join('/',)}`,
    query: url.search
      .slice(1,),
    region: parts[1] ?? '',
    service: parts[0] ?? '',
    target,
  };
  options.requests
    .push(recorded,);
  /**
   Answer the override chose, when it chose one.
   */
  const chosen = (options.override === undefined)
    ? NO_ANSWER_OVERRIDE
    : options.override(recorded,);
  /**
   Answer of this request.
   */
  const answer = (chosen !== NO_ANSWER_OVERRIDE)
    ? chosen
    : ((options.state !== undefined) && isMachineRequest(recorded,))
      ? await machineAnswer({
        request: recorded,
        state: options.state,
        world: options.world,
      },)
      : worldAnswer({
        request: recorded,
        world: options.world,
      },);
  response.writeHead(
    answer.status ?? 200,
    answer.headers ?? { 'content-type': 'text/plain', },
  );
  response.end(answer.body,);
}

/**
 Starts a local HTTP server answering one world.

 @param override - optional per-request answer; absent answers from the world

 @param world - the case's world

 @returns the server, its address and recorded requests

 @example
 ```ts
 await using server = await startAwsDirectServer({ world });
 ```
 */
export async function startAwsDirectServer({
  override,
  state,
  world,
}: {
  readonly override?: DirectServerOverride;
  readonly state?: string;
  readonly world: AwsWorld;
},): Promise<DirectServer> {
  /**
   Requests received so far.
   */
  const requests: DirectServerRequest[] = [];
  /**
   Options every served request shares.
   */
  const options = {
    ...((override === undefined) ? {} : { override, }),
    ...((state === undefined) ? {} : { state, }),
    requests,
    world,
  };
  /**
   HTTP server under test.
   */
  const server = createServer(function serveRequest(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    void (async function answerRequest(): Promise<void> {
      try {
        await serve({
          options,
          request,
          response,
        },);
      }
      catch (error: unknown) {
        response.destroy();
        throw error;
      }
    })();
  },);
  // oxlint-disable-next-line promise/avoid-new -- server.listen reports readiness through a callback
  await new Promise<void>(function listen(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Address the server bound.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the local server has no address',);
  return {
    apiUrl: `http://127.0.0.1:${String(address.port,)}`,
    requests,
    async [Symbol.asyncDispose](): Promise<void> {
      // oxlint-disable-next-line promise/avoid-new -- server.close reports its end through a callback
      await new Promise<void>(function end(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },);
    },
  };
}

//endregion Server

//region The aws program

/**
 Milliseconds the made-up credentials stay valid: one hour.
 */
const CREDENTIALS_LIFETIME_MS = 3_600_000;

/**
 Writes an `aws` executable in the sandbox's bin folder that records every
 program it stands in for: it answers `configure export-credentials` from made-up
 values (or fails as the case says), and answers every other call through
 `fixture.aws-cli-stand-in.ts`.

 @param credentialsFailure - failure of the credential call, when it must fail

 @param sandbox - the case's sandbox

 @param state - the stand-in state folder

 @returns the recorded programs, oldest first

 @example
 ```ts
 const programs = await writeAwsDirectCommand({ sandbox, state });
 ```
 */
export async function writeAwsDirectCommand({
  credentialsFailure,
  sandbox,
  state,
}: {
  readonly credentialsFailure?: CredentialsFailure;
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<() => Promise<readonly (readonly string[])[]>> {
  /**
   File the executable appends one call line to.
   */
  const programsFile = join(
    state,
    'aws-programs.jsonl',
  );
  /**
   Stand-in answering all calls but the credential one.
   */
  const standIn = join(
    import.meta.dirname,
    'fixture.aws-cli-stand-in.ts',
  );
  /**
   Words the credential answer prints.
   */
  const credentials = JSON.stringify({
    AccessKeyId: MADE_UP_ACCESS_KEY,
    Expiration: new Date(Date.now() + CREDENTIALS_LIFETIME_MS,)
      .toISOString(),
    SecretAccessKey: MADE_UP_SECRET_KEY,
    SessionToken: MADE_UP_SESSION_TOKEN,
    Version: 1,
  },);
  /**
   What the credential branch does.
   */
  const credentialWords = (credentialsFailure === undefined)
    ? `  process.stdout.write(${JSON.stringify(credentials,)});`
    : `  process.stderr.write(${JSON.stringify(`${credentialsFailure.said}\n`,)}); process.exitCode = ${String(credentialsFailure.status,)};`;
  /**
   The executable's body: record, answer the credential call or delegate.
   */
  const body = [
    `const { appendFileSync } = require('node:fs');`,
    `const { spawnSync } = require('node:child_process');`,
    `const args = process.argv.slice(2);`,
    `appendFileSync(${JSON.stringify(programsFile,)}, JSON.stringify(args) + '\\n');`,
    `if (args[0] === 'configure' && args[1] === 'export-credentials') {`,
    credentialWords,
    `} else {`,
    `  const run = spawnSync(${JSON.stringify(STAND_IN_RUNTIME)}, [${JSON.stringify(standIn,)}, ...args], { stdio: 'inherit' });`,
    `  process.exitCode = run.status ?? 1;`,
    `}`,
  ].join('\n');
  await writeExecutable({
    body,
    name: 'aws',
    sandbox,
  },);
  return async function programs(): Promise<readonly (readonly string[])[]> {
    try {
      /**
       Text of the call record.
       */
      const printed = await readFile(
        programsFile,
        'utf8',
      );
      return printed.split('\n',)
        .filter(function notEmpty(line,) {
          return line !== '';
        },)
        .map(function parse(line,) {
          /**
           Parsed call words.
           */
          const parsed: unknown = JSON.parse(line,);
          if (!Array.isArray(parsed,))
            throw new Error('the stand-in wrote a call record that is not an array',);
          return parsed.filter(function isWord(word: unknown,): word is string {
            return (typeof word) === 'string';
          },);
        },);
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  };
}

//endregion The aws program
