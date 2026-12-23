/**
 Validating one Beam create request and preparing the size, name, image and
 published price list it uses.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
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
  if ((image === CACHYOS_IMAGE_NAME) || (image === PLAIN_CACHYOS_IMAGE_NAME)) {
    throw new Error(
      `Beam's virtual machines need Debian or Ubuntu as their root, so the ${image} image cannot boot on the beam backend: for CachyOS at Beam use --backend beam-container create --image ${PLAIN_CACHYOS_IMAGE_NAME}, which makes a container`,
    );
  }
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
   pinned plain Ubuntu image runs.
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
