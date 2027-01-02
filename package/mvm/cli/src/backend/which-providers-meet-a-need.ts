/**
 Which providers have machines that cannot meet a need a job declares.

 A job says what it needs with `--needs-vm` (`machine-kind.ts`), and a
 `run-commit` job also asks for the desktop packages, QML runtime or pinned
 tools. Every virtual machine has its own kernel, but not every one lets a
 virtual machine run inside it, and a provider image's Ubuntu release decides
 which packages it has. A provider without a need is left out before it is
 asked. A new need gets its row here when some provider cannot meet it.

 @module
 */

import type { VirtualMachineNeed, } from './machine-kind.ts';
import {
  providersMeetingSystemNeed,
  SYSTEM_NEED,
  systemNeedReason,
  type SystemNeed,
} from './provider-systems.ts';
import type { BackendKind, } from './types.ts';

export type { SystemNeed, } from './provider-systems.ts';

//region What providers lack

/**
 Any need the provider rules answer, a virtual-machine need or a system need.
 */
export type ProviderNeed = SystemNeed | VirtualMachineNeed;

/**
 Whether a word names a package-system need.

 @param need - candidate need word

 @returns whether the need asks for packages a system release supplies

 @example
 ```ts
 isSystemNeed('desktop'); // true
 ```
 */
function isSystemNeed(need: ProviderNeed,): need is SystemNeed {
  /**
   The same map, typed so any need word can be looked up in it.
   */
  const known: ReadonlyMap<string, string> = SYSTEM_NEED;
  return known.has(need,);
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

 @param image - image word this call names, empty for each provider's default

 @param needs - needs the job declared, empty when none

 @param providers - providers the job may go to

 @returns a sentence for each provider to leave out

 @example
 ```ts
 providersWithoutTheNeed({ needs: ['kvm'], providers: ['beam', 'gcloud'] }).has('beam'); // true
 ```
 */
export function providersWithoutTheNeed<const TProvider extends BackendKind,>({
  image = '',
  needs,
  providers,
}: {
  readonly image?: string;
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
       Why this provider cannot meet this need, or the absent sentinel.
       */
      const reason = isSystemNeed(need,)
        ? systemNeedReason({
          image,
          need,
          provider,
        },)
        : WHY_A_PROVIDER_LACKS_A_NEED.get(need,)
          ?.get(provider,);
      if ((typeof reason) === 'string') {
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

 @param image - image word this call names, empty for the provider's default

 @param needs - needs the job declared, or omitted

 @param provider - provider the caller named

 @throws Error naming the need and where such a job can run

 @example
 ```ts
 refuseANeedTheProviderLacks({ needs: ['kvm'], provider: 'beam' });
 ```
 */
export function refuseANeedTheProviderLacks({
  image = '',
  needs = [],
  provider,
}: {
  readonly image?: string;
  readonly needs?: readonly ProviderNeed[];
  readonly provider: BackendKind;
},): void {
  /**
   Why this provider cannot run the job, or undefined.
   */
  const reason = providersWithoutTheNeed({
    image,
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
          ? providersMeetingSystemNeed({
            image,
            need,
          },)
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
