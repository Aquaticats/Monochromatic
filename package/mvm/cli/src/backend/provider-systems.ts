/**
 Which Ubuntu release each provider's image runs, read from the constant or
 image name that provider really uses, and the package-system needs a release
 decides.

 @module
 */

import { PLAIN_UBUNTU_IMAGE_NAME, } from '../dev-tools-image.ts';
import {
  DEFAULT_IMAGE as REGISTRY_DEFAULT_IMAGE,
  IMAGES,
} from '../registry.ts';
import { AWS_UBUNTU_IMAGE_BASE, } from './aws/machine-settings.ts';
import { BEAM_DEFAULT_UBUNTU_RELEASE, } from './beam-configuration.ts';
import { BEAM_CONTAINER_DEFAULT_UBUNTU_RELEASE, } from './beam-container/config.ts';
import { GCLOUD_DEFAULT_IMAGE_FAMILY, } from './gcloud/config.ts';
import { GCLOUDRUN_DEFAULT_IMAGE, } from './gcloud-run/config.ts';
import { DEFAULT_IMAGE as HETZNER_DEFAULT_IMAGE, } from './hetzner/config.ts';
import { HYPERV_BASE_FILE_PREFIX, } from './hyper-v/base-image-facts.ts';
import { DEFAULT_IMAGE as OVH_DEFAULT_IMAGE, } from './ovh/config.ts';
import { PODMAN_BASE_IMAGE, } from './podman/config.ts';
import type { BackendKind, } from './types.ts';
import { UTM_BASE_IMAGE_NAME, } from './utm/utm-base-build-script.ts';

//region What providers lack

/**
 A need a run-commit machine's package system decides: its desktop packages,
 its QML runtime or the repository's pinned build tools.
 */
export type SystemNeed = 'desktop' | 'pinned-tools' | 'qml';

/**
 Returned when this call cannot show which Ubuntu release a provider runs.
 */
export const NO_UBUNTU_RELEASE: unique symbol = Symbol('no Ubuntu release this rule can show',);

/**
 A release word, or the sentence saying why a provider lacks a need, or the
 absent sentinel when nothing is said.
 */
export type ProviderSystemText = string | typeof NO_UBUNTU_RELEASE;

/**
 Ubuntu release of the desktop packages, the release the recipe prepares.
 */
const DESKTOP_RELEASE = '26.04';

/**
 Ubuntu release the pinned tools and QML runtime need at least.
 */
const PINNED_TOOLS_RELEASE = '24.04';

/**
 The least release each package-system need asks for.
 */
export const SYSTEM_NEED: ReadonlyMap<SystemNeed, string> = new Map<SystemNeed, string>([
  [
    'desktop',
    DESKTOP_RELEASE,
  ],
  [
    'pinned-tools',
    PINNED_TOOLS_RELEASE,
  ],
  [
    'qml',
    PINNED_TOOLS_RELEASE,
  ],
]);

/**
 Characters a year-and-month release text fills.
 */
const RELEASE_TEXT_LENGTH = 5;

/**
 Index of the dot in a year-and-month release text.
 */
const RELEASE_DOT_INDEX = 2;

/**
 Index where the month digits start in a year-and-month release text.
 */
const RELEASE_MONTH_INDEX = 3;

/**
 Index of the second month digit in a year-and-month release text.
 */
const RELEASE_MONTH_SECOND_INDEX = RELEASE_MONTH_INDEX + 1;

/**
 Characters a four-digit Google Cloud release fills.
 */
const FOUR_DIGIT_RELEASE_LENGTH = 4;

/**
 Characters the year fills in a four-digit Google Cloud release.
 */
const YEAR_DIGITS = 2;

/**
 Index returned when a word is not found in a name.
 */
const MISSING_INDEX = -1;

/**
 Canonical's codenames for the Ubuntu releases this repository's images carry.
 */
const UBUNTU_RELEASE_OF_CODENAME: ReadonlyMap<string, string> = new Map([
  [
    'jammy',
    '22.04',
  ],
  [
    'noble',
    '24.04',
  ],
  [
    'resolute',
    '26.04',
  ],
]);

/**
 Whether a character is one of `0` through `9`.

 @param character - one character, empty text when past the end of a word

 @returns whether the character is a decimal digit
 */
function isDigit(character: string,): boolean {
  return (character >= '0')
    && (character <= '9')
    && (character !== '');
}

/**
 The Ubuntu release an image name names, from its codename or its release
 number, or the absent sentinel when it names neither.

 @param imageName - image name or reference, such as `ubuntu-2604-lts-amd64`

 @returns a release such as `26.04`, or the absent sentinel

 @example
 ```ts
 ubuntuReleaseFromImageName('ubuntu-2604-lts-amd64'); // '26.04'
 ubuntuReleaseFromImageName('resolute-server-cloudimg-amd64.img'); // '26.04'
 ```
 */
function ubuntuReleaseFromImageName(imageName: string,): ProviderSystemText {
  for (const [codename, release,] of UBUNTU_RELEASE_OF_CODENAME) {
    if (imageName.includes(codename,))
      return release;
  }
  for (let index = 0; ((index + RELEASE_TEXT_LENGTH) <= imageName.length); index++) {
    /**
     Text that may spell a release as year dot month.
     */
    const text = imageName.slice(
      index,
      index + RELEASE_TEXT_LENGTH,
    );
    if (isDigit(text.charAt(0),)
      && isDigit(text.charAt(1),)
      && (text.charAt(RELEASE_DOT_INDEX) === '.')
      && isDigit(text.charAt(RELEASE_MONTH_INDEX),)
      && isDigit(text.charAt(RELEASE_MONTH_SECOND_INDEX),))
      return text;
  }
  /**
   Marker before the four-digit release Google Cloud image families spell.
   */
  const marker = 'ubuntu-';
  /**
   Index of the marker in the name, or the missing index.
   */
  const at = imageName.indexOf(marker,);
  if (at !== MISSING_INDEX) {
    /**
     Index where the four digits start.
     */
    const digitsStart = at + marker.length;
    /**
     Four digits after the marker.
     */
    const digits = imageName.slice(
      digitsStart,
      digitsStart + FOUR_DIGIT_RELEASE_LENGTH,
    );
    if (isDigit(digits.charAt(0),)
      && isDigit(digits.charAt(1),)
      && isDigit(digits.charAt(RELEASE_DOT_INDEX),)
      && isDigit(digits.charAt(RELEASE_MONTH_INDEX),)) {
      /**
       Year part of the four-digit release.
       */
      const year = digits.slice(
        0,
        YEAR_DIGITS,
      );
      /**
       Month part of the four-digit release.
       */
      const month = digits.slice(
        YEAR_DIGITS,
        FOUR_DIGIT_RELEASE_LENGTH,
      );
      return `${year}.${month}`;
    }
  }
  return NO_UBUNTU_RELEASE;
}

/**
 Ordering number of one Ubuntu release, from the release word alone.

 @param release - release such as `26.04`

 @returns its year and month as one number

 @example
 ```ts
 releaseOrder('26.04'); // 2604
 ```
 */
function releaseOrder(release: string,): number {
  return Number(release.replace(
    '.',
    '',
  ),);
}

/**
 Display name of one Ubuntu release, from the release word alone.

 @param release - release such as `26.04`

 @returns the name a person reads

 @example
 ```ts
 ubuntuNameOf('26.04'); // 'Ubuntu 26.04'
 ```
 */
function ubuntuNameOf(release: string,): string {
  return `Ubuntu ${release}`;
}

/**
 A provider's Ubuntu release, or a function that reads it from the image of
 this call when that provider boots an image named by the caller.
 */
type ProviderSystemSource = ProviderSystemText | ((image: string) => ProviderSystemText);

/**
 Whether an image word asks for the default Ubuntu image.

 @param image - image word the call names

 @returns whether the call leaves the image to the provider's Ubuntu default
 */
function isDefaultUbuntuImage(image: string,): boolean {
  return (image === '')
    || (image === REGISTRY_DEFAULT_IMAGE)
    || (image === PLAIN_UBUNTU_IMAGE_NAME);
}

/**
 Ubuntu release of the image a Beam machine boots.

 @param image - image word the call names, empty for Beam's default

 @returns the release, or the absent sentinel for a non-Ubuntu image
 */
function beamSystem(image: string,): ProviderSystemText {
  return isDefaultUbuntuImage(image,)
    ? BEAM_DEFAULT_UBUNTU_RELEASE
    : ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image a Beam container sandbox boots.

 @param image - image word the call names, empty for Beam's default

 @returns the release, or the absent sentinel for a non-Ubuntu image
 */
function beamContainerSystem(image: string,): ProviderSystemText {
  return isDefaultUbuntuImage(image,)
    ? BEAM_CONTAINER_DEFAULT_UBUNTU_RELEASE
    : ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image a Google Cloud machine boots, read from the
 default image family unless the call names another image.

 @param image - image word the call names, empty for the default family

 @returns the release, or the absent sentinel for a non-Ubuntu image
 */
function gcloudSystem(image: string,): ProviderSystemText {
  return isDefaultUbuntuImage(image,)
    ? ubuntuReleaseFromImageName(GCLOUD_DEFAULT_IMAGE_FAMILY,)
    : ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image a libvirt machine boots, read from the registry
 entry the image name selects.

 @param image - image word the call names, empty for the default template

 @returns the release, or the absent sentinel for a non-Ubuntu or custom template
 */
function libvirtSystem(image: string,): ProviderSystemText {
  /**
   Registry name the image word selects.
   */
  const name = (image === '') ? REGISTRY_DEFAULT_IMAGE : image;
  /**
   Registry entry of that name, if one exists.
   */
  const spec = Object.hasOwn(
    IMAGES,
    name,
  )
    ? IMAGES[name]
    : undefined;
  if ((spec === undefined) || (spec.osFamily !== 'linux'))
    return NO_UBUNTU_RELEASE;
  return ubuntuReleaseFromImageName(spec.fileName,);
}

/**
 Ubuntu release of the image a Podman container boots, read from the base image
 the name selects.

 @param image - image word the call names, empty for the default image

 @returns the release, or the absent sentinel for a non-Ubuntu image
 */
function podmanSystem(image: string,): ProviderSystemText {
  if (isDefaultUbuntuImage(image,))
    return ubuntuReleaseFromImageName(PODMAN_BASE_IMAGE,);
  return ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image a Hetzner server boots. A shorthand asks Hetzner's
 listing for its newest image, which no static table can show, so only an image
 word naming its release is answered.

 @param image - image word the call names, empty for Hetzner's default shorthand

 @returns the release, or the absent sentinel when the listing decides it
 */
function hetznerSystem(image: string,): ProviderSystemText {
  if ((image === '') || (image === HETZNER_DEFAULT_IMAGE))
    return NO_UBUNTU_RELEASE;
  return ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image an OVHcloud server boots. A shorthand asks
 OVHcloud's catalogue for its newest image, which no static table can show, so
 only an image word naming its release is answered.

 @param image - image word the call names, empty for OVHcloud's default shorthand

 @returns the release, or the absent sentinel when the catalogue decides it
 */
function ovhSystem(image: string,): ProviderSystemText {
  if ((image === '') || (image === OVH_DEFAULT_IMAGE))
    return NO_UBUNTU_RELEASE;
  return ubuntuReleaseFromImageName(image,);
}

/**
 Ubuntu release of the image a Google Cloud Run job runs.

 @param image - image word the call names, empty for the default Alpine image

 @returns the release, or the absent sentinel for a non-Ubuntu image
 */
function gcloudRunSystem(image: string,): ProviderSystemText {
  return ubuntuReleaseFromImageName((image === '') ? GCLOUDRUN_DEFAULT_IMAGE : image,);
}

/**
 Ubuntu release a Hyper-V machine boots, read from its base disk name; a
 Windows image is not Ubuntu.

 @param image - image word the call names, empty for the Ubuntu base

 @returns the release, or the absent sentinel for a Windows machine
 */
function hyperVSystem(image: string,): ProviderSystemText {
  return isDefaultUbuntuImage(image,)
    ? ubuntuReleaseFromImageName(HYPERV_BASE_FILE_PREFIX,)
    : NO_UBUNTU_RELEASE;
}

/**
 Ubuntu release a UTM machine boots, read from its base image name; macOS and
 Windows images are not Ubuntu.

 @param image - image word the call names, empty for the Ubuntu base

 @returns the release, or the absent sentinel for a macOS or Windows machine
 */
function utmSystem(image: string,): ProviderSystemText {
  return isDefaultUbuntuImage(image,)
    ? ubuntuReleaseFromImageName(UTM_BASE_IMAGE_NAME,)
    : NO_UBUNTU_RELEASE;
}

/**
 The system each provider's image runs, taken from the constant or image name
 that provider really uses. Where an image word decides it, the source reads the
 image word; where a provider's listing decides it and no static image name can
 show it, the source answers the absent sentinel and excludes nobody.
 */
const SYSTEM_OF_PROVIDER: ReadonlyMap<BackendKind, ProviderSystemSource> = new Map<BackendKind, ProviderSystemSource>([
  [
    'aws',
    ubuntuReleaseFromImageName(AWS_UBUNTU_IMAGE_BASE,),
  ],
  [
    'beam',
    beamSystem,
  ],
  [
    'beam-container',
    beamContainerSystem,
  ],
  [
    'gcloud',
    gcloudSystem,
  ],
  [
    'gcloud-run',
    gcloudRunSystem,
  ],
  [
    'hetzner',
    hetznerSystem,
  ],
  [
    'hyper-v',
    hyperVSystem,
  ],
  [
    'libvirt',
    libvirtSystem,
  ],
  [
    'ovh',
    ovhSystem,
  ],
  [
    'podman',
    podmanSystem,
  ],
  [
    'utm',
    utmSystem,
  ],
]);

/**
 Order a refusal lists providers that meet a package-system need.
 */
const PROVIDER_ORDER_FOR_A_SYSTEM_NEED: readonly BackendKind[] = [
  'gcloud',
  'libvirt',
  'ovh',
  'aws',
  'auto',
  'beam',
  'beam-container',
  'gcloud-run',
  'hetzner',
  'hyper-v',
  'podman',
  'utm',
];

/**
 The Ubuntu release one provider's image for this call runs.

 @param image - image word this call names, empty for the provider's default

 @param provider - provider whose image runs a system

 @returns the release, or the absent sentinel when this call cannot show it
 */
function systemReleaseOf({
  image,
  provider,
}: {
  readonly image: string;
  readonly provider: BackendKind;
},): ProviderSystemText {
  /**
   Source of this provider's release.
   */
  const source = SYSTEM_OF_PROVIDER.get(provider,);
  if (source === undefined)
    return NO_UBUNTU_RELEASE;
  return ((typeof source) === 'function') ? source(image,) : source;
}

/**
 Why one provider cannot meet one package-system need, when its image's system
 is older than the needed release; the absent sentinel when it meets the need
 or this call cannot show its image.

 @param image - image word this call names

 @param need - package-system need

 @param provider - provider whose image runs a system

 @returns one sentence saying which system it has and which one the need wants

 @example
 ```ts
 systemNeedReason({ image: '', need: 'desktop', provider: 'beam' });
 ```
 */
export function systemNeedReason({
  image,
  need,
  provider,
}: {
  readonly image: string;
  readonly need: SystemNeed;
  readonly provider: BackendKind;
},): ProviderSystemText {
  /**
   Release the need asks for, when the need is known.
   */
  const wanted = SYSTEM_NEED.get(need,);
  if (wanted === undefined) return NO_UBUNTU_RELEASE;
  /**
   Release this provider's image runs, when known.
   */
  const release = systemReleaseOf({
    image,
    provider,
  },);
  if ((release === NO_UBUNTU_RELEASE) || (releaseOrder(release,) >= releaseOrder(wanted,)))
    return NO_UBUNTU_RELEASE;
  return `${provider} was left out because the job needs the ${need === 'pinned-tools' ? 'pinned tools' : need}, and its image runs ${ubuntuNameOf(release,)} while that need wants ${ubuntuNameOf(wanted,)}`;
}

/**
 The providers a package-system need can go to, in refusal order.

 @param image - image word this call names

 @param need - package-system need

 @returns the words a refusal names

 @example
 ```ts
 providersMeetingSystemNeed({ image: '', need: 'desktop' });
 ```
 */
export function providersMeetingSystemNeed({
  image,
  need,
}: {
  readonly image: string;
  readonly need: SystemNeed;
},): string {
  /**
   Release the need asks for, when the need is known.
   */
  const wanted = SYSTEM_NEED.get(need,);
  if (wanted === undefined)
    return '';
  /**
   Providers whose image meets the need, excluding auto itself.
   */
  const meeting = new Set<BackendKind>();
  for (const provider of PROVIDER_ORDER_FOR_A_SYSTEM_NEED) {
    if (provider === 'auto') continue;
    /**
     Release this provider's image runs for this call.
     */
    const release = systemReleaseOf({
      image,
      provider,
    },);
    if ((release !== NO_UBUNTU_RELEASE) && (releaseOrder(release,) >= releaseOrder(wanted,)))
      meeting.add(provider,);
  }
  /**
   Refusal words in order, with auto when any provider meets the need.
   */
  const words = PROVIDER_ORDER_FOR_A_SYSTEM_NEED
    .filter(function included(provider: BackendKind,): boolean {
      return (provider === 'auto') ? (meeting.size > 0) : meeting.has(provider,);
    },)
    .map(function wordOf(provider: BackendKind,): string {
      return `--backend ${provider}`;
    },);
  /**
   Last word of the sentence.
   */
  const last = words.at(MISSING_INDEX,);
  /**
   All words before the last.
   */
  const earlier = words.slice(
    0,
    MISSING_INDEX,
  );
  return (words.length <= 1)
    ? (last ?? '')
    : `${earlier.join(', ',)} and ${last ?? ''}`;
}

//endregion What providers lack
