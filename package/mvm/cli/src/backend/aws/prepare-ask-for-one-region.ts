/**
 What one create asks of a region before its first fleet request: the machines
 of the name, the network rules, the image to boot and its launch template.

 The stored dev-tools image choice of the region is logged and passed on to
 whoever watches the create, so a run can start a bake beside itself.

 @module
 */

import type { AwsRoles, } from './aws-machine-roles.ts';
import {
  AwsCreateFailureError,
} from './refusal-kinds.ts';
import {
  awsBootImageForRegion,
  type AwsBootImageChoice,
} from './stored-image-choice.ts';
import { createLaunchTemplate, } from './fleet-request.ts';
import { awsUserData, } from './machine-end.ts';
import { awsMachinesIn, } from './machines-found.ts';
import {
  ensureAwsSecurityGroup,
  newestUbuntuImage,
} from './standing-in-region.ts';

/**
 Prepares one region for the first fleet request of a create: refuses a taken
 name, ensures the network rules, chooses the image and makes the launch
 template.

 @param afterSeconds - seconds the machine lives

 @param endsAt - when the machine ends

 @param kvm - whether the job needs KVM

 @param l - logger the image choice reports through

 @param name - machine name

 @param onStoredImageChoice - told which image the region boots, when a stored one was asked for

 @param publicKey - key the machine takes

 @param region - region prepared

 @param requestWord - word of this create

 @param roles - both roles, awaited here

 @param storedDevToolsDigest - digest of this checkout's recipe, absent when no lock was found

 @param storedDevToolsImage - whether the machine may boot a stored dev-tools image

 @param templates - launch templates made, by region, filled here

 @returns the template id of the region

 @throws {@link AwsCreateFailureError} when a machine of the name already stands in the region

 @example
 ```ts
 const templateId = await prepareAskForOneRegion({ afterSeconds: 600, endsAt: '2026-12-26T00:00:00Z', kvm: false, l, name: 'dev', publicKey, region: 'us-east-1', requestWord: 'abc', roles, storedDevToolsImage: true, templates: new Map() });
 ```
 */
export async function prepareAskForOneRegion({
  afterSeconds,
  commandUser,
  diskSizeGb,
  endsAt,
  kvm,
  l,
  name,
  onStoredImageChoice,
  publicKey,
  region,
  requestWord,
  roles,
  storedDevToolsDigest,
  storedDevToolsImage,
  templates,
}: {
  readonly afterSeconds: number;
  readonly commandUser?: string;
  readonly diskSizeGb?: number;
  readonly endsAt: string;
  readonly kvm: boolean;
  readonly l: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly name: string;
  readonly onStoredImageChoice?: (choice: {
    readonly startBake: boolean;
    readonly used: boolean;
    readonly region: string
  }) => void;
  readonly publicKey: string;
  readonly region: string;
  readonly requestWord: string;
  readonly roles: Promise<AwsRoles>;
  readonly storedDevToolsDigest?: string;
  readonly storedDevToolsImage: boolean;
  readonly templates: Map<string, string>;
},): Promise<string> {
  /**
   What the region has to have, asked at once.
   */
  const needed = await Promise.all([
    awsMachinesIn({
      name,
      region,
    },),
    ensureAwsSecurityGroup(region,),
    (storedDevToolsImage)
      ? awsBootImageForRegion({
        ...((storedDevToolsDigest === undefined) ? {} : { digest: storedDevToolsDigest, }),
        nowMs: Date.now(),
        region,
        rl: l,
      },)
      : undefined,
    roles,
  ],);
  /**
   The region's machines of the name, security group and image choice.
   */
  const [
    namesakes,
    securityGroupId,
    storedChoice,
  ] = needed;
  /**
   Image the machine boots.
   */
  const imageId = storedChoice?.imageId ?? await newestUbuntuImage(region,);
  if (storedChoice !== undefined) {
    l.info(storedChoice.note,);
    onStoredImageChoice?.({
      region,
      startBake: storedChoice.startBake,
      used: storedChoice.imageId !== undefined,
    },);
  }
  if (namesakes.length > 0) {
    throw new AwsCreateFailureError({
      kind: 'name-taken',
      message: `a machine named ${name} already stands in ${region}: end it with mvm --backend aws destroy ${name}`,
    },);
  }
  /**
   Template id the region's first request names.
   */
  const templateId = await createLaunchTemplate({
    ...((commandUser === undefined) ? {} : { commandUser, }),
    ...((diskSizeGb === undefined) ? {} : { diskSizeGb, }),
    endsAt,
    imageId,
    name,
    nestedVirtualization: kvm,
    region,
    requestWord,
    securityGroupId,
    userData: awsUserData({
      afterSeconds,
      endsAt,
      openKvm: kvm,
      publicKey,
    },),
  },);
  templates.set(
    region,
    templateId,
  );
  return templateId;
}
