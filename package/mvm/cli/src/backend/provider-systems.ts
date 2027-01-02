/**
 Which Ubuntu release each provider's default image runs, and the least release
 each package-system need asks for.

 @module
 */

import { BEAM_DEFAULT_UBUNTU_RELEASE, } from './beam-configuration.ts';
import { BEAM_CONTAINER_DEFAULT_UBUNTU_RELEASE, } from './beam-container/config.ts';
import type { BackendKind, } from './types.ts';

//region What providers lack

/**
 A need a run-commit machine's package system decides: its desktop packages,
 its QML runtime or the repository's pinned build tools.
 */
export type SystemNeed = 'desktop' | 'pinned-tools' | 'qml';

/**
 Returned when a provider meets a package-system need, or its image is not known
 to be older than the need.
 */
export const NO_SYSTEM_REASON: unique symbol = Symbol('this provider meets the package-system need',);

/**
 The least Ubuntu release each package-system need asks for.
 */
export const SYSTEM_NEED: ReadonlyMap<SystemNeed, string> = new Map<SystemNeed, string>([
  [
    'desktop',
    '26.04',
  ],
  [
    'pinned-tools',
    '24.04',
  ],
  [
    'qml',
    '24.04',
  ],
]);

/**
 The Ubuntu release each provider's default image runs. A provider absent here
 is not shown to be too old and is left out of nothing.
 */
const PROVIDER_UBUNTU_RELEASE: ReadonlyMap<BackendKind, string> = new Map<BackendKind, string>([
  [
    'beam',
    BEAM_DEFAULT_UBUNTU_RELEASE,
  ],
  [
    'beam-container',
    BEAM_CONTAINER_DEFAULT_UBUNTU_RELEASE,
  ],
]);

/**
 Providers `run-commit` runs on, in the order a refusal lists them. Only a
 `run-commit` asks for a package-system need, so a refusal names no provider it
 cannot be sent to.
 */
const PROVIDER_ORDER_FOR_A_SYSTEM_NEED: readonly BackendKind[] = [
  'gcloud',
  'libvirt',
  'aws',
  'auto',
  'beam',
  'hyper-v',
  'utm',
];

/**
 Ordering number of one Ubuntu release word.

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
 Why one provider cannot meet one package-system need, when its default image's
 system is older than the needed release.

 @param need - package-system need

 @param provider - provider whose default image runs a system

 @returns one sentence naming both systems, or {@link NO_SYSTEM_REASON} when it
 meets the need or this call cannot show its image

 @example
 ```ts
 systemNeedReason({ need: 'desktop', provider: 'beam' });
 ```
 */
export function systemNeedReason({
  need,
  provider,
}: {
  readonly need: SystemNeed;
  readonly provider: BackendKind;
},): string | typeof NO_SYSTEM_REASON {
  /**
   Release the need asks for, when the need is known.
   */
  const wanted = SYSTEM_NEED.get(need,);
  /**
   Release this provider's default image runs, when this call can show it.
   */
  const release = PROVIDER_UBUNTU_RELEASE.get(provider,);
  if ((wanted === undefined) || (release === undefined)
    || (releaseOrder(release,) >= releaseOrder(wanted,)))
    return NO_SYSTEM_REASON;
  return `${provider} was left out because the job needs the ${need === 'pinned-tools' ? 'pinned tools' : need}, and its image runs Ubuntu ${release} while that need wants Ubuntu ${wanted}`;
}

/**
 The providers a package-system need can go to, in refusal order.

 @param need - package-system need

 @returns the words a refusal names

 @example
 ```ts
 providersMeetingSystemNeed({ need: 'desktop' });
 ```
 */
export function providersMeetingSystemNeed({
  need,
}: {
  readonly need: SystemNeed;
},): string {
  if (!SYSTEM_NEED.has(need,)) return '';
  /**
   Providers whose image is not shown too old for this need, excluding auto.
   */
  const meeting = new Set<BackendKind>();
  for (const provider of PROVIDER_ORDER_FOR_A_SYSTEM_NEED) {
    if ((provider !== 'auto') && (systemNeedReason({
      need,
      provider,
    },) === NO_SYSTEM_REASON))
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
  const last = words.at(-1,);
  /**
   All words before the last.
   */
  const earlier = words.slice(
    0,
    -1,
  );
  return (words.length <= 1)
    ? (last ?? '')
    : `${earlier.join(', ',)} and ${last ?? ''}`;
}

//endregion What providers lack
