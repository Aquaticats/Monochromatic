/**
 Types and Query parameter builders of the direct EC2 changes.

 @module
 */


import {
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

import { AwsCallError, } from './failure.ts';

//region Types

/**
 One tag as Amazon Query takes it.
 */
export type Ec2Tag = {
  readonly Key: string;
  readonly Value: string;
};

/**
 One tag specification as Amazon Query takes it.
 */
export type Ec2TagSpecification = {
  readonly ResourceType: string;
  readonly Tags: readonly Ec2Tag[];
};

/**
 Bounds every direct change shares.
 */
export type ChangeBounds = {
  readonly region: string;
  readonly signal?: AbortSignal;
};



//region Helpers

/**
 Query parameters of one tag specification list under one prefix.

 @param prefix - flattened name of the list

 @param specifications - tag specifications

 @returns the parameters
 
 @example
 ```ts
 tagSpecificationParams({ prefix: 'TagSpecification', specifications: [] });
 ```
 */
export function tagSpecificationParams({
  prefix,
  specifications,
}: {
  readonly prefix: string;
  readonly specifications: readonly Ec2TagSpecification[];
},): readonly (readonly [
  string,
  string
])[] {
  return specifications.flatMap(function oneSpecification(
    specification,
    specIndex
  ) {
    /**
     One-based number of this specification.
     */
    const number = String(specIndex + 1,);
    return [
      [
        `${prefix}.${number}.ResourceType`,
        specification.ResourceType,
      ] as const,
      ...specification.Tags
        .flatMap(function oneTag(
          tag,
          tagIndex
        ) {
        /**
         One-based number of this tag.
         */
          const tagNumber = String(tagIndex + 1,);
          return [
            [
              `${prefix}.${number}.Tag.${tagNumber}.Key`,
              tag.Key,
            ] as const,
            [
              `${prefix}.${number}.Tag.${tagNumber}.Value`,
              tag.Value,
            ] as const,
          ];
        },),
    ];
  },);
}

/**
 Query parameters of one launch template data object.

 @param data - launch template data as the `aws` call took it

 @returns flattened query parameters

 @throws {@link AwsCallError} when an unsupported field stands in it
 
 @example
 ```ts
 launchTemplateDataParams({});
 ```
 */
export function launchTemplateDataParams(data: Readonly<Record<string, unknown>>,): readonly (readonly [
  string,
  string
])[] {
  /**
   Parameters collected so far.
   */
  const params: (readonly [
    string,
    string
  ])[] = [];
  /**
   Prefix of every launch template data field.
   */
  const root = 'LaunchTemplateData';
  for (const [key, value] of Object.entries(data,)) {
    if ((key === 'ImageId') || (key === 'InstanceInitiatedShutdownBehavior')
      || (key === 'UserData')) {
      params.push([
        `${root}.${key}`,
        String(value,),
      ],);
      continue;
    }
    if (key === 'IamInstanceProfile') {
      if ((!isRecord(value,)) || ((typeof value.Name) !== 'string'))
        throw new AwsCallError('the launch template data names no instance profile name',);
      params.push([
        `${root}.IamInstanceProfile.Name`,
        value.Name,
      ],);
      continue;
    }
    if (key === 'CpuOptions') {
      if ((!isRecord(value,)) || ((typeof value.NestedVirtualization) !== 'string'))
        throw new AwsCallError('the launch template data names no CpuOptions value',);
      params.push([
        `${root}.CpuOptions.NestedVirtualization`,
        value.NestedVirtualization,
      ],);
      continue;
    }
    if (key === 'MetadataOptions') {
      if ((!isRecord(value,)) || ((typeof value.HttpTokens) !== 'string'))
        throw new AwsCallError('the launch template data names no MetadataOptions value',);
      params.push([
        `${root}.MetadataOptions.HttpTokens`,
        value.HttpTokens,
      ],);
      continue;
    }
    if (key === 'BlockDeviceMappings') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data names no block device mappings',);
      for (const [index, mapping] of value.entries()) {
        if (!isRecord(mapping,))
          throw new AwsCallError('a launch template block device mapping is not an object',);
        /**
         One-based number of this mapping.
         */
        const number = String(index + 1,);
        params.push([
          `${root}.BlockDeviceMapping.${number}.DeviceName`,
          String(mapping.DeviceName,),
        ],);
        if (isRecord(mapping.Ebs,)) {
          for (const [ebsKey, ebsValue] of Object.entries(mapping.Ebs,)) {
            params.push([
              `${root}.BlockDeviceMapping.${number}.Ebs.${ebsKey}`,
              String(ebsValue,),
            ],);
          }
        }
      }
      continue;
    }
    if (key === 'NetworkInterfaces') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data names no network interfaces',);
      for (const [index, entry] of value.entries()) {
        if (!isRecord(entry,))
          throw new AwsCallError('a launch template network interface is not an object',);
        /**
         One-based number of this interface.
         */
        const number = String(index + 1,);
        for (const [field, fieldValue] of Object.entries(entry,)) {
          if (field === 'Groups') {
            if (!isUnknownArray(fieldValue,))
              throw new AwsCallError('a launch template network interface groups value is not a list',);
            for (const [groupIndex, group] of fieldValue.entries()) {
              params.push([
                `${root}.NetworkInterface.${number}.SecurityGroupId.${String(groupIndex + 1,)}`,
                String(group,),
              ],);
            }
            continue;
          }
          params.push([
            `${root}.NetworkInterface.${number}.${field}`,
            String(fieldValue,),
          ],);
        }
      }
      continue;
    }
    if (key === 'TagSpecifications') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data tag specifications are not a list',);
      /**
       Tag specifications parsed.
       */
      const specifications: Ec2TagSpecification[] = [];
      for (const entry of value) {
        if ((!isRecord(entry,)) || ((typeof entry.ResourceType) !== 'string')
          || (!isUnknownArray(entry.Tags,)))
          throw new AwsCallError('a launch template tag specification is not understood',);
        /**
         Tags parsed.
         */
        const tags: Ec2Tag[] = [];
        for (const tag of entry.Tags) {
          if ((!isRecord(tag,)) || ((typeof tag.Key) !== 'string')
            || ((typeof tag.Value) !== 'string'))
            throw new AwsCallError('a launch template tag is not understood',);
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
      params.push(...tagSpecificationParams({
        prefix: `${root}.TagSpecification`,
        specifications,
      }),);
      continue;
    }
    throw new AwsCallError(`the direct Amazon path does not understand launch template data field ${key}`,);
  }
  return params;
}
