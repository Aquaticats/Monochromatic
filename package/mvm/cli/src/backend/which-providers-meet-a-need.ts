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
  readonly needs: readonly VirtualMachineNeed[];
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
      const reason = WHY_A_PROVIDER_LACKS_A_NEED.get(need,)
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
  readonly needs?: readonly VirtualMachineNeed[];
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
    throw new Error(
      `nothing was rented: ${reason}; --backend gcloud, --backend libvirt, --backend ovh and --backend local-beam-gcloud have machines that meet it`,
    );
  }
}

//endregion What providers lack
