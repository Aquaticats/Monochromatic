/**
 The size every rented machine of this package is made at, the gate's and a round's own, and the refusal a backend
 without named sizes gives `--flavor`.

 The gate's own work needs eight vCPUs and sixteen gibibytes: the size `c3-16-flex` OVHcloud's catalogue names, which
 every earlier gate page measured and on which the gate after `0.6.1-alpha.67` peaked at 8,238 MiB in use while its
 suite ran, and 8,952 MiB on a whole-library run measured on 2026-11-30
 (`doc/how-to-write-this-packages-code-and-tests.md`, "The whole gate runs on a rented machine"). A call that names no
 `--flavor` therefore asks for those numbers on OVHcloud, through `MVM_OVH_FLAVOR=c3-16-flex`, and on libvirt, through
 `mvm create --vcpus 8 --memory 16`, which the guest recipe forwards. Beam is asked for four vCPUs and the same sixteen
 gibibytes, because its account limits the vCPUs running at once and not the memory (see `RENTED_GATE_BEAM_VCPUS`).

 `--flavor` names a size in a provider's own catalogue. OVHcloud has one, so the flag passes there; Beam has no named
 sizes (`launcher exec -- mvm --backend beam sizes` prints what a create with floors would ask for) and libvirt takes the two
 numbers directly, so a call that gives `--flavor` on either is refused before any provider is asked, with the words a
 person types instead.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type {
  GuestBackend,
} from './mvm-guest-backend.ts';

//region The size the gate asks for

/**
 The OVHcloud catalogue flavor the gate needs, eight vCPUs and sixteen gibibytes, when the call names none.

 The size every earlier gate page names and measures the gate at
 (`doc/the-gate-after-the-split-2026-12-10.md`, "The command as run, and its status").
 */
export const RENTED_GATE_DEFAULT_OVH_FLAVOR = 'c3-16-flex';

/**
 How many virtual CPUs the gate asks a backend without named sizes for: eight, so the suite finishes in the time the size
 was chosen for (eight vCPUs built one driver's tests in 267 to 311 seconds, where two took 910 to 1,111,
 `doc/how-to-write-this-packages-code-and-tests.md`, "The gate on a rented machine").
 */
export const RENTED_GATE_VCPUS = 8;

/**
 How many virtual CPUs the gate asks Beam for: four, half of `RENTED_GATE_VCPUS`, so twice as many runs fit under the
 account's limit of concurrent vCPUs.

 Beam's Developer plan allows 30 vCPUs running at once across the account, and a machine's memory does not count
 (Beam's pricing page, read 2026-12-18; `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md` records the refusal
 `concurrency_limit_reached: cpu quota exceeded` at 30 running vCPUs). With eight-vCPU machines one whole run of this
 package's checks took 16 of the 30, and runs waited up to 81 minutes for room on 2026-12-18. Asked that day whether to
 move to a plan with more vCPUs, use smaller machines or leave it, the owner chose "Stay, use smaller machines", whose
 text was: "I make the wrapper's Beam runs ask for 4-vCPU machines so more fit under 30." Each run is slower than on
 eight vCPUs; the memory stays at `RENTED_GATE_MEMORY_GIB`.
 */
export const RENTED_GATE_BEAM_VCPUS = 4;

/**
 How many virtual CPUs the gate asks Google Cloud and the virtual provider for: four, twice as many runs fit under
 Google Cloud's global vCPU quota, which is close to Beam's 30-vCPU plan, and under Beam's own limit when the virtual
 provider lands there.
 */
export const RENTED_GATE_GCLOUD_VCPUS: number = RENTED_GATE_BEAM_VCPUS;

/**
 How many virtual CPUs the gate asks a backend without named sizes for: four on Beam, Google Cloud and the virtual
 provider, whose accounts limit running vCPUs, and eight on libvirt, which runs on this computer.

 @param backend - the backend this call drives

 @returns the vCPU floor the gate gives `mvm create`

 @example
 ```ts
 gateMachineVcpusOf({ backend: GUEST_BACKENDS.beam }); // 4
 gateMachineVcpusOf({ backend: GUEST_BACKENDS.gcloud }); // 4
 gateMachineVcpusOf({ backend: GUEST_BACKENDS['local-beam-gcloud'] }); // 4
 gateMachineVcpusOf({ backend: GUEST_BACKENDS.libvirt }); // 8
 ```
 */
export function gateMachineVcpusOf({ backend, }: { readonly backend: GuestBackend; },): number {
  if (backend.kind === 'beam')
    return RENTED_GATE_BEAM_VCPUS;
  if ((backend.kind === 'gcloud') || (backend.kind === 'local-beam-gcloud'))
    return RENTED_GATE_GCLOUD_VCPUS;
  return RENTED_GATE_VCPUS;
}

/**
 How many gibibytes of memory the gate asks a backend without named sizes for: sixteen, because the highest memory a gate
 run measured in use was 8,952 MiB and a machine of eight gibibytes could not hold it
 (`doc/how-to-write-this-packages-code-and-tests.md`, "One round's check, clippy and tests run on a rented machine").
 */
export const RENTED_GATE_MEMORY_GIB = 16;

/**
 The words the guest recipe's `create` step forwards to `mvm create` so the machine is made at the gate's size.

 OVHcloud takes its size through `MVM_OVH_FLAVOR`, which the gate sets in its own environment and the recipe inherits, so
 this answers no words there. Beam, Google Cloud, the virtual provider and libvirt have no flavour environment, so the
 two floors `mvm create` takes are given on the command line, which the recipe forwards after its image word.

 @param backend - the backend this call drives

 @returns the size words the recipe's `create` step is given, empty on OVHcloud

 @example
 ```ts
 gateMachineSizeWords({ backend: GUEST_BACKENDS.beam }); // ['--vcpus', '4', '--memory', '16']
 gateMachineSizeWords({ backend: GUEST_BACKENDS.ovh }); // []
 ```
 */
export function gateMachineSizeWords({ backend, }: { readonly backend: GuestBackend; },): readonly string[] {
  if (backend.kind === 'ovh')
    return [];
  return [
    '--vcpus',
    String(gateMachineVcpusOf({ backend, },)),
    '--memory',
    String(RENTED_GATE_MEMORY_GIB),
  ];
}

//endregion The size the gate asks for

//region The OVHcloud flavor in force

/**
 The OVHcloud catalogue flavor a gate call's create takes: what the call named, what the environment already named, or
 the size the gate's work needs.

 @param flavor - the word the call gave `--flavor`, absent when it gave none

 @param environmentFlavor - what `MVM_OVH_FLAVOR` held before the call, absent or empty when it named none

 @returns the flavor the call sets `MVM_OVH_FLAVOR` to

 @example
 ```ts
 ovhFlavorInEffect({}); // 'c3-16-flex'
 ovhFlavorInEffect({ environmentFlavor: 'd2-8', flavor: 'b3-16' }); // 'b3-16'
 ```
 */
export function ovhFlavorInEffect({
  environmentFlavor,
  flavor,
}: {
  readonly environmentFlavor?: string;
  readonly flavor?: string;
},): string {
  if (flavor !== undefined)
    return flavor;
  if ((environmentFlavor !== undefined) && (environmentFlavor !== ''))
    return environmentFlavor;
  return RENTED_GATE_DEFAULT_OVH_FLAVOR;
}

//endregion The OVHcloud flavor in force

//region The `--flavor` word on a backend that has no catalogue

/**
 What the verdict on one `--flavor` word came to: allowed, or refused with the sentence saying what to type.
 */
export type GateFlavorVerdict = {
  /**
   Marks a word this call may use.
   */
  readonly kind: 'allowed';
} | {
  /**
   Marks a word this call may not use.
   */
  readonly kind: 'refused';
  /**
   The sentence the refusal prints.
   */
  readonly problem: string;
};

/**
 Whether `--flavor` means anything on this backend, or the refusal that says what to type instead.

 On OVHcloud the word names a catalogue flavor, as it always has. Beam, Google Cloud, the virtual provider and libvirt
 have no named sizes and take the vCPU and memory floors directly, so a word is refused on any of them before anything
 reaches a provider, naming the floors the gate asks for and the exact `launcher exec -- mvm --backend <kind> sizes`
 command a person types to see what a create would ask for.

 @param flavor - the word the call gave `--flavor`, absent when it gave none

 @param backend - the backend this call resolved

 @returns whether the word is allowed, or the sentence the refusal prints

 @example
 ```ts
 gateFlavorVerdict({ backend: GUEST_BACKENDS.beam, flavor: 'c3-16-flex' }); // { kind: 'refused', problem: '...' }
 gateFlavorVerdict({ backend: GUEST_BACKENDS.ovh, flavor: 'c3-16-flex' }); // { kind: 'allowed' }
 gateFlavorVerdict({ backend: GUEST_BACKENDS.beam }); // { kind: 'allowed' }
 ```
 */
export function gateFlavorVerdict({
  backend,
  flavor,
}: {
  readonly backend: GuestBackend;
  readonly flavor?: string;
},): GateFlavorVerdict {
  if ((flavor === undefined) || (backend.kind === 'ovh'))
    return { kind: 'allowed', };
  return {
    kind: 'refused',
    problem: `--flavor names a size in a provider's catalogue, and backend '${backend.kind}' has no catalogue of named sizes: drop --flavor, so this gate asks for ${String(gateMachineVcpusOf({ backend, },),)} vCPUs and ${String(RENTED_GATE_MEMORY_GIB,)} GiB of memory, the size its work needs; to see what a create would ask for, type: launcher exec -- mvm --backend ${backend.kind} sizes --vcpus ${String(gateMachineVcpusOf({ backend, },),)} --memory ${String(RENTED_GATE_MEMORY_GIB,)}`,
  };
}

/**
 The words a gate call prints and compares for the size its machine was made at.

 OVHcloud prints the catalogue flavor the call named, the inherited environment named, or the default the gate set. Beam,
 Google Cloud, the virtual provider and libvirt print the two floors the gate asked `mvm create` for.

 @param backend - the backend this call drives

 @param ovhFlavor - the flavor in force on OVHcloud after the call set or inherited it, empty text on another backend

 @returns the size words of the line a call prints

 @example
 ```ts
 gateMachineSizeLineOf({ backend: GUEST_BACKENDS.beam, ovhFlavor: '' }); // '4 vCPUs and 16 GiB'
 gateMachineSizeLineOf({ backend: GUEST_BACKENDS.ovh, ovhFlavor: 'c3-16-flex' }); // 'c3-16-flex'
 ```
 */
export function gateMachineSizeLineOf({
  backend,
  ovhFlavor,
}: {
  readonly backend: GuestBackend;
  readonly ovhFlavor: string;
},): string {
  if (backend.kind === 'ovh')
    return ovhFlavor;
  return `${String(gateMachineVcpusOf({ backend, },),)} vCPUs and ${String(RENTED_GATE_MEMORY_GIB,)} GiB`;
}

//endregion The `--flavor` word on a backend that has no catalogue
