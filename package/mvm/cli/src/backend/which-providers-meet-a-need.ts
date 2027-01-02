/**
 Which providers have machines that cannot meet a need a job declares.

 A job says what it needs with `--needs-vm` (`machine-kind.ts`). Every virtual
 machine has its own kernel, but not every one lets a virtual machine run inside
 it, so a provider without that is left out before it is asked. A new need gets
 its row here when some provider cannot meet it.

 @module
 */

import type { VirtualMachineNeed, } from './machine-kind.ts';
import type { BackendKind, } from './types.ts';

//region What providers lack

/**
 A need a run-commit machine's package system decides: its desktop packages,
 its QML runtime or the repository's pinned build tools.
 */
export type SystemNeed = 'desktop' | 'pinned-tools' | 'qml';

/**
 Any need the provider rules answer, a virtual-machine need or a system need.
 */
export type ProviderNeed = SystemNeed | VirtualMachineNeed;

/**
 One provider image's system, ordered by its Ubuntu release number so a need
 asks for a least release rather than a list of providers.
 */
type ProviderSystem = {
  readonly name: string;
  readonly order: number;
};

/**
 The system each provider's image runs, in the one place that answers whether
 its packages exist. Beam and Beam's container run stock Ubuntu images whose
 releases the backend documents; the other Linux providers boot Ubuntu 26.04.
 */
const SYSTEM_OF_PROVIDER: ReadonlyMap<BackendKind, ProviderSystem> = new Map([
  ['aws', { name: 'Ubuntu 26.04', order: 2604, },],
  ['beam', { name: 'Ubuntu 24.04', order: 2404, },],
  ['beam-container', { name: 'Ubuntu 22.04', order: 2204, },],
  ['gcloud', { name: 'Ubuntu 26.04', order: 2604, },],
  ['gcloud-run', { name: 'Ubuntu 26.04', order: 2604, },],
  ['hetzner', { name: 'Ubuntu 24.04', order: 2404, },],
  ['hyper-v', { name: 'Ubuntu 26.04', order: 2604, },],
  ['libvirt', { name: 'Ubuntu 26.04', order: 2604, },],
  ['ovh', { name: 'Ubuntu 26.04', order: 2604, },],
  ['podman', { name: 'Ubuntu 26.04', order: 2604, },],
  ['utm', { name: 'Ubuntu 26.04', order: 2604, },],
],);

/**
 The system and least release each package-system need asks for.
 */
const SYSTEM_NEED: ReadonlyMap<SystemNeed, ProviderSystem> = new Map([
  ['desktop', { name: 'Ubuntu 26.04', order: 2604, },],
  ['pinned-tools', { name: 'Ubuntu 24.04', order: 2404, },],
  ['qml', { name: 'Ubuntu 24.04', order: 2404, },],
],);

/**
 Order a refusal lists providers that meet a package-system need.
 */
const PROVIDER_ORDER_FOR_A_SYSTEM_NEED: readonly BackendKind[] = [
  'gcloud',
  'libvirt',
  'ovh',
  'aws',
  'beam',
  'hetzner',
  'beam-container',
  'podman',
  'gcloud-run',
  'hyper-v',
  'utm',
];

/**
 Whether a word names a package-system need.

 @param need - candidate need word

 @returns whether the need asks for packages a system release supplies
 */
function isSystemNeed(need: ProviderNeed,): need is SystemNeed {
  return SYSTEM_NEED.has(need as SystemNeed,);
}

/**
 Why one provider cannot meet one package-system need, when its image's system
 is older than the needed release; undefined when it meets the need.

 @param provider - provider whose image runs a system

 @param need - package-system need

 @returns one sentence saying which system it has and which one the need wants
 */
function systemNeedReason(provider: BackendKind, need: SystemNeed,): string | undefined {
  const system = SYSTEM_OF_PROVIDER.get(provider,);
  const wanted = SYSTEM_NEED.get(need,);
  if ((system === undefined) || (wanted === undefined) || (system.order >= wanted.order))
    return undefined;
  return `${provider} was left out because the job needs the ${need === 'pinned-tools' ? 'pinned tools' : need}, and its image runs ${system.name} while that need wants ${wanted.name}`;
}

/**
 The providers a package-system need can go to, in refusal order.

 @param need - package-system need

 @returns the words a refusal names
 */
function providersMeetingSystemNeed(need: SystemNeed,): string {
  const wanted = SYSTEM_NEED.get(need,);
  const words: string[] = [];
  for (const provider of PROVIDER_ORDER_FOR_A_SYSTEM_NEED) {
    const system = SYSTEM_OF_PROVIDER.get(provider,);
    if ((wanted !== undefined) && (system !== undefined) && (system.order >= wanted.order))
      words.push(`--backend ${provider}`,);
  }
  if (words.length > 0)
    words.push('--backend auto',);
  const last = words.at(-1,);
  return (words.length <= 1)
    ? (last ?? '')
    : `${words.slice(0, -1,).join(', ',)} and ${last ?? ''}`;
}

/**
 Why a provider cannot meet a need, by need and provider. A pair that is absent
 was not found to be lacking.

 Beam and `kvm`: measured on 2026-12-25 on a machine with and one without a
 graphics card, section "A machine with a graphics card has no KVM" of
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.

 Hetzner and `kvm`: measured the same day on one server of each line it sells,
 section "The other backends" of
 `package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md`.
 */
const WHY_A_PROVIDER_LACKS_A_NEED: ReadonlyMap<VirtualMachineNeed, ReadonlyMap<BackendKind, string>> = new Map([
  [
    'kvm',
    new Map<BackendKind, string>([
      [
        'beam',
        'Beam was left out because the job needs KVM, and Beam\'s machines have no /dev/kvm',
      ],
      [
        'hetzner',
        'Hetzner was left out because the job needs KVM, and Hetzner\'s cloud servers have no /dev/kvm',
      ],
    ],),
  ],
  [
    'graphics-card',
    new Map<BackendKind, string>([
      [
        'aws',
        'Amazon was left out because the job needs a graphics card, and mvm\'s Amazon backend has not built graphics-card machines',
      ],
      [
        'beam',
        'Beam was left out because the job needs a graphics card, and mvm\'s Beam backend has not built graphics-card machines',
      ],
      [
        'beam-container',
        'Beam container sandboxes were left out because the job needs a graphics card, and mvm has not built graphics-card sandboxes',
      ],
      [
        'gcloud-run',
        'Cloud Run jobs were left out because the job needs a graphics card, and mvm has not built graphics-card Cloud Run jobs',
      ],
      [
        'hetzner',
        'Hetzner was left out because the job needs a graphics card, and Hetzner\'s cloud servers have no graphics card',
      ],
      [
        'libvirt',
        'the local libvirt backend was left out because the job needs a graphics card, and mvm\'s libvirt backend has not built graphics-card machines',
      ],
      [
        'ovh',
        'OVHcloud was left out because the job needs a graphics card, and mvm\'s OVHcloud backend has not built graphics-card machines',
      ],
    ],),
  ],
],);

/**
 The providers whose machines meet each need, in the words a refusal lists them.

 `auto` routes a virtual machine job to Google Cloud's offers, so it
 meets both needs Google Cloud does. Amazon's backend enables nested
 virtualization on c8i, m8i and r8i types and their flex variants
 (`backend/aws/instance-type-kinds.ts`), so it meets `kvm`. Amazon's own EC2 API
 sells graphics-card instances and Beam's own command takes `--gpu`, but mvm's
 backends for both have not built them.
 */
const PROVIDERS_THAT_MEET_A_NEED: ReadonlyMap<VirtualMachineNeed, string> = new Map([
  [
    'kvm',
    '--backend gcloud, --backend libvirt, --backend ovh, --backend aws and --backend auto',
  ],
  [
    'graphics-card',
    '--backend gcloud and --backend auto',
  ],
],);

/**
 Those of some providers whose machines cannot meet every need of a job, each with
 a sentence saying why.

 @param needs - needs the job declared, empty when none

 @param providers - providers the job may go to

 @returns a sentence for each provider to leave out

 @example
 ```ts
 providersWithoutTheNeed({ needs: ['kvm'], providers: ['beam', 'gcloud'] }).has('beam'); // true
 ```
 */
export function providersWithoutTheNeed<const TProvider extends BackendKind,>({
  needs,
  providers,
}: {
  readonly needs: readonly ProviderNeed[];
  readonly providers: readonly TProvider[];
},): ReadonlyMap<TProvider, string> {
  /**
   Sentences collected by provider.
   */
  const lacking = new Map<TProvider, string>();
  for (const provider of providers) {
    for (const need of needs) {
      /**
       Why this provider cannot meet this need, or undefined.
       */
      const reason = isSystemNeed(need,)
        ? systemNeedReason(provider, need,)
        : WHY_A_PROVIDER_LACKS_A_NEED.get(need,)
          ?.get(provider,);
      if (reason !== undefined) {
        lacking.set(
          provider,
          reason,
        );
      }
    }
  }
  return lacking;
}

/**
 Refuses a job sent to one provider by name when its machines cannot meet a need
 the job declares, before anything is rented.

 @param needs - needs the job declared, or omitted

 @param provider - provider the caller named

 @throws Error naming the need and where such a job can run

 @example
 ```ts
 refuseANeedTheProviderLacks({ needs: ['kvm'], provider: 'beam' });
 ```
 */
export function refuseANeedTheProviderLacks({
  needs = [],
  provider,
}: {
  readonly needs?: readonly ProviderNeed[];
  readonly provider: BackendKind;
},): void {
  /**
   Why this provider cannot run the job, or undefined.
   */
  const reason = providersWithoutTheNeed({
    needs,
    providers: [provider,],
  },)
    .get(provider,);
  if (reason !== undefined) {
    /**
     Providers that can meet the first need this provider lacks, or empty text.
     */
    const canMeet = needs
      .map(function providersFor(need,) {
        return isSystemNeed(need,)
          ? providersMeetingSystemNeed(need,)
          : (PROVIDERS_THAT_MEET_A_NEED.get(need,) ?? '');
      },)
      .find(function nonEmpty(text,) {
        return text !== '';
      },);
    throw new Error(
      `nothing was rented: ${reason}; ${canMeet ?? 'other providers'} have machines that meet it`,
    );
  }
}

//endregion What providers lack
