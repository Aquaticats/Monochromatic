/**
 Validating one Beam create request and preparing the size, name, image and
 published price list it uses.

 @module
 */

import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import {
  readBeamPriceList,
  type BeamPriceListRead,
} from '../price-lists/beam-price-list.ts';
import {
  floorsInEffect,
  memoryGiBArgument,
  sizeRequest,
  vcpusArgument,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import { validateBeamName, } from './config.ts';
import {
  locationRefusal,
  namedSizeRefusal,
} from './failure.ts';
import { beamImageRefusal, } from './image-refusal.ts';
import {
  beamAllocation,
  type BeamAllocation,
} from './size.ts';

//region Types

/**
 The prepared facts one Beam create runs with.

 @example
 ```ts
 const setup = await prepareBeamCreate({ name: 'dev-01' });
 ```
 */
export type BeamCreateSetup = {
  /**
   Numbers the Beam machine is made at.
   */
  readonly allocation: BeamAllocation;
  /**
   Image word passed to Beam, absent for Beam's own default Ubuntu image.
   */
  readonly beamImage?: string;
  /**
   Floors in effect, naming whether the default set them.
   */
  readonly floors: SizeFloors;
  /**
   Full machine name with mvm's prefix.
   */
  readonly fullName: string;
  /**
   Published tier price list read at this create's choice.
   */
  readonly prices: BeamPriceListRead;
};

//endregion Types

//region Setup

/**
 Validates one Beam create request and prepares its allocation, floors, full
 name, image word and price list.

 @param image - registry image passed to Beam's own `--image`, or omitted for Beam's default Ubuntu 24.04

 @param location - location named by the caller, which Beam refuses

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param name - VM name without the mvm- prefix

 @param network - whether the guest gets a network device, refused when `none`

 @param overrideFlag - option the calling command parses to name a size, for a refusal's words

 @param serverType - size named outright, which Beam refuses

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the prepared create facts

 @throws Error on an invalid name, a named size, a guest with no network device or a CachyOS image name

 @example
 ```ts
 const setup = await prepareBeamCreate({ name: 'dev-01' });
 ```
 */
export async function prepareBeamCreate({
  image,
  location,
  memoryGiB,
  name,
  network,
  overrideFlag,
  serverType,
  vcpus,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly vcpus?: number;
},): Promise<BeamCreateSetup> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(network === undefined ? {} : { network, }),
  },);
  if ((serverType !== undefined) && (serverType !== '')) {
    throw new Error(namedSizeRefusal({
      ...(overrideFlag === undefined ? {} : { overrideFlag, }),
      serverType,
    },),);
  }
  if ((location !== undefined) && (location !== '')) {
    throw new Error(locationRefusal({ location, },),);
  }
  /**
   Why Beam cannot boot this image, or empty text.
   */
  const imageRefusal = beamImageRefusal({ image: image ?? '', },);
  if (imageRefusal !== '')
    throw new Error(imageRefusal,);
  validateBeamName(name,);
  /**
   Floors this create wrote, empty when it wrote neither number.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Floors in effect, naming whether the default set both numbers.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   Image word passed to Beam, omitting `ubuntu` and `ubuntu-plain` so Beam's own
   pinned plain Ubuntu image runs. Beam's documentation lists Ubuntu 24.04 as
   that default and no Ubuntu 26.04 image (`beam vm new --help` and
   https://docs.beam.cloud/v2/vm/cli, read 2026-12-31), so the default stays;
   when `beam vm new --help` names another default, pass it here.
   */
  const beamImage = ((image === undefined) || (image === 'ubuntu')
    || (image === PLAIN_UBUNTU_IMAGE_NAME))
    ? undefined
    : image;
  return {
    allocation: beamAllocation({ request: floors.request, },),
    ...((beamImage === undefined) ? {} : { beamImage, }),
    floors,
    fullName: `${VM_PREFIX}${name}`,
    prices: await readBeamPriceList(),
  };
}

//endregion Setup
