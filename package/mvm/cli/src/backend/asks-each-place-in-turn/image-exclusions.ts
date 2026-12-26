/**
 Which places of the virtual provider cannot make the image a request names.

 Each backend says this itself (`Backend.imageRefusal`), so a new image needs no
 edit here.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
import type { MachineKind, } from '../machine-kind.ts';
import {
  isProviderName,
  type ProviderName,
} from '../provider-records.ts';
import {
  providerLabel,
  type ChainProviders,
} from './chain-types.ts';

//region Places

/**
 Kind of machine each place of the chain makes.
 */
const KIND_OF_PLACE: Readonly<Record<ProviderName, MachineKind>> = {
  aws: 'virtual-machine',
  beam: 'virtual-machine',
  'beam-container': 'container',
  gcloud: 'virtual-machine',
  'gcloud-run': 'container',
  libvirt: 'virtual-machine',
  podman: 'container',
};

/**
 Every place of the chain.
 */
const PLACES: readonly ProviderName[] = Object.keys(KIND_OF_PLACE,)
  .filter(function isPlace(word,) {
    return isProviderName(word,);
  },);

/**
 Image names that mean the same system in a container and on a virtual machine.
 Every other name a container job gives is a container image, which no machine
 boots.
 */
const IMAGES_OF_BOTH_KINDS: ReadonlySet<string> = new Set([
  '',
  'default',
  'ubuntu',
  CACHYOS_IMAGE_NAME,
  PLAIN_CACHYOS_IMAGE_NAME,
  PLAIN_UBUNTU_IMAGE_NAME,
],);

/**
 The sentence for each place that cannot make the request's image, by place.
 */
export type ImageExclusions = ReadonlyMap<ProviderName, string>;

/**
 Asks every place whether it can make the image.

 @param image - image the caller named, or empty text for none

 @param kind - kind of machine the job asks for; for a container's job the
 machines are left out when its image is a container image

 @param providers - the chain's backends

 @returns a sentence naming place and reason for each place that cannot

 @example
 ```ts
 const exclusions = imageExclusions({ image: 'cachyos-plain', providers: ctx.providers });
 exclusions.has('beam'); // true
 ```
 */
export function imageExclusions({
  image,
  kind = 'virtual-machine',
  providers,
}: {
  readonly image: string;
  readonly kind?: MachineKind;
  readonly providers: ChainProviders;
},): ImageExclusions {
  /**
   Sentences collected by place.
   */
  const exclusions = new Map<ProviderName, string>();
  /**
   Whether a container's job names an image no virtual machine boots.
   */
  const onlyContainersBootIt = (kind === 'container') && (!IMAGES_OF_BOTH_KINDS.has(image,));
  for (const place of PLACES) {
    /**
     Why this place cannot make the image, or empty text.
     */
    const reason = (onlyContainersBootIt && (KIND_OF_PLACE[place] === 'virtual-machine'))
      ? 'it is a container image, which a virtual machine cannot boot'
      : providers[place]
        .imageRefusal?.({ image, },)
        ?? '';
    if (reason !== '') {
      exclusions.set(
        place,
        `${providerLabel(place,)} was left out because the call names an image it cannot make: ${reason}`,
      );
    }
  }
  return exclusions;
}

/**
 Refuses a request whose image no place that may run it can make. A virtual
 machine runs a container's job too, so a container request is refused only when
 no place of either kind can.

 @param exclusions - places that cannot make the image

 @param image - image the caller named

 @param kind - kind of machine the request runs on

 @param name - machine name without mvm's prefix

 @throws Error naming every place of the kind and its reason

 @example
 ```ts
 refuseImageNoPlaceMakes({ exclusions, image: 'cachyos', kind: 'container', name: 'dev-01' });
 ```
 */
export function refuseImageNoPlaceMakes({
  exclusions,
  image,
  kind,
  name,
}: {
  readonly exclusions: ImageExclusions;
  readonly image: string;
  readonly kind: MachineKind;
  readonly name: string;
},): void {
  /**
   Places that may run the request.
   */
  const places = PLACES.filter(function mayRun(place,) {
    return (kind === 'container') || (KIND_OF_PLACE[place] === kind);
  },);
  if (!places.every(function isLeftOut(place,) {
    return exclusions.has(place,);
  },))
    return;
  throw new Error(
    `creating ${name} failed: no place can make the image ${image}${(kind === 'container') ? '' : ' on a virtual machine'}, so nothing was asked for: ${
      places
        .map(function sentenceOf(place,) {
          return exclusions.get(place,);
        },)
        .join('; ',)
    }`,
  );
}

//endregion Places
