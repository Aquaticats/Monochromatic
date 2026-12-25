/**
 Which providers have machines that cannot meet a need a job declares.

 A job says what it needs with `--needs-vm` (`machine-kind.ts`). Every virtual
 machine has its own kernel, but not every one lets a virtual machine run inside
 it, so a provider without that is left out before it is asked. A new need gets
 its row here when some provider cannot meet it.

 @module
 */

import type { VirtualMachineNeed, } from './machine-kind.ts';
import type { ProviderName, } from './provider-record-types.ts';

//region What providers lack

/**
 Why a provider cannot meet a need, by need and provider. A pair that is absent
 was not found to be lacking.

 Beam and `kvm`: measured on 2026-12-25 on a machine with and one without a
 graphics card, section "A machine with a graphics card has no KVM" of
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const WHY_A_PROVIDER_LACKS_A_NEED: ReadonlyMap<VirtualMachineNeed, ReadonlyMap<ProviderName, string>> = new Map([
  [
    'kvm',
    new Map([
      [
        'beam',
        'Beam was left out because the job needs KVM, and Beam\'s machines have no /dev/kvm',
      ],
    ],),
  ],
],);

/**
 The providers whose machines cannot meet every need of a job, each with a
 sentence saying why.

 @param needs - needs the job declared, empty when none

 @returns a sentence for each provider to leave out

 @example
 ```ts
 providersWithoutTheNeed(['kvm']).has('beam'); // true
 ```
 */
export function providersWithoutTheNeed(
  needs: readonly VirtualMachineNeed[],
): ReadonlyMap<ProviderName, string> {
  return new Map(needs.flatMap(function rowsOf(need,) {
    return [...WHY_A_PROVIDER_LACKS_A_NEED.get(need,) ?? [],];
  },),);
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
  readonly provider: ProviderName;
},): void {
  /**
   Why this provider cannot run the job, or undefined.
   */
  const reason = providersWithoutTheNeed(needs,)
    .get(provider,);
  if (reason !== undefined) {
    throw new Error(
      `nothing was rented: ${reason}; --backend gcloud, --backend libvirt and --backend local-beam-gcloud have machines that meet it`,
    );
  }
}

//endregion What providers lack
