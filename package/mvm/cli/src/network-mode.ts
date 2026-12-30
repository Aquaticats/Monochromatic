/**
 The network device a guest is given, or the choice that it is given none.

 Every guest `mvm` makes on this host got outbound network access and there was no
 way to ask for one without it, until `--network` took a word naming the mode. The
 owner asked for the switch in their own words on 2026-11-18:

 > mvm is our too so its own builtin disabling net is possible and should be added
 > as a gh issue feature request on our repo.

 The reason is the application firewall: the owner allows a tool through OpenSnitch
 when it has network permission controls of its own, and `mvm` had none
 (`doc/troubleshooting/rootless-podman-traffic-reaches-opensnitch-as-pasta.md`).

 A guest made with `none` has no `<interface>` element in its domain XML at all, so
 nothing inside it can reach a network. The guest agent channel, the serial console
 and the virtiofs share keep working, because none of them uses the guest's network.

 @module
 */

//region The modes

/**
 The network device a guest gets.

 `user` is QEMU user-mode networking (SLIRP), which every guest got before the
 switch existed and which a create that names no mode still gets. `none` is no
 network device at all.

 @example
 ```ts
 const mode: NetworkMode = 'none';
 ```
 */
export type NetworkMode = 'none' | 'user';

/**
 Every mode this build implements, in the order a refusal lists them: today's
 default first, then the switch that leaves the device out.

 The option's value parser is built from this list and the refusal is the parser's
 own, so the words the help offers and the words a call is held to cannot disagree.

 @example
 ```ts
 NETWORK_MODES.includes('none'); // true
 ```
 */
export const NETWORK_MODES: readonly NetworkMode[] = [
  'user',
  'none',
];

/**
 The mode a create that names none gets, which is what every guest got before the
 switch existed.

 @example
 ```ts
 domainXml({ diskPath, name, network: DEFAULT_NETWORK_MODE });
 ```
 */
export const DEFAULT_NETWORK_MODE: NetworkMode = 'user';

/**
 Whether a value names one of {@link NETWORK_MODES}.

 A caller's argument arrives as `unknown`, and the mode names this build implements
 are the only values it may take, so the check reads the list rather than restating
 the words.

 @param value - value a caller sent, which may be anything at all

 @returns whether the value is a {@link NetworkMode}

 @example
 ```ts
 isNetworkMode('none'); // true
 isNetworkMode('bridge'); // false
 ```
 */
export function isNetworkMode(value: unknown,): value is NetworkMode {
  /**
   The same list, typed so that any value can be looked up in it.
   */
  const known: readonly unknown[] = NETWORK_MODES;
  return known.includes(value,);
}

//endregion The modes

//region The refusal on a machine whose network this tool does not build

/**
 Refuses `none` on a backend whose machine is an instance the provider starts,
 because such an instance always has a network interface and nothing here can
 remove it.

 Dropping the choice quietly would hand a person a machine that reaches the network
 while they asked for one that cannot, which is the whole point of the switch. So
 the call is refused before anything is provisioned or billed, and the refusal names
 the backend whose guest's own definition is built here.

 @param backend - the backend the call was made on, as a person names it

 @param network - the mode the call asked for, or `undefined` when it named none

 @throws Error when the call asked for a guest with no network device

 @example
 ```ts
 refuseNetworkNoneOnRentedMachine({ backend: 'ovh', network: 'none' });
 ```
 */
export function refuseNetworkNoneOnRentedMachine({
  backend,
  network,
}: {
  readonly backend: string;
  readonly network?: NetworkMode;
},): void {
  if (network !== 'none') {
    return;
  }
  throw new Error(
    `--network none asks for a guest with no network device, and a machine on the ${backend} backend is an instance the provider starts with a network interface of its own that nothing here can remove, so the guest would reach the network while you asked it not to: drop --network none to accept the interface the provider gives, or use --backend libvirt, whose guest's domain is written here and can leave the device out`,
  );
}

//endregion The refusal on a machine whose network this tool does not build

//region The refusal on a clone

/**
 The sentence a call that asked for a machine with no network device beside a
 source machine to clone is refused with.

 A clone's definition is built from that source's disk and image, and it takes the
 user-mode network device every guest got before the switch existed. One sentence
 rather than one per caller, so the CLI's refusal and the MCP tool's cannot say
 different things about the same limit.

 @param source - the machine the call would clone, as the caller named it

 @returns the refusal, spelled for both callers

 @example
 ```ts
 networkNoneOnACloneMessage({ source: 'base-01' });
 ```
 */
export function networkNoneOnACloneMessage({ source, }: { readonly source: string; },): string {
  return `a clone of ${source} is defined from that machine's disk and image with the user-mode network device every guest got before the switch existed, so \`none\` cannot be honoured beside it: drop the source machine to make a machine with no network device, or drop \`none\` and clone as the source is`;
}

/**
 Refuses `none` beside a source machine to clone, before anything is copied.

 Dropping the ask quietly would hand a person a clone that reaches the network
 while they asked for a machine that cannot, which is the whole point of the
 switch.

 @param network - the mode the call asked for, or `undefined` when it named none

 @param source - the machine the call would clone, as the caller named it

 @throws Error when a clone was asked for with no network device

 @example
 ```ts
 refuseNetworkNoneOnAClone({ network: 'none', source: 'base-01' });
 ```
 */
export function refuseNetworkNoneOnAClone({
  network,
  source,
}: {
  readonly network?: NetworkMode;
  readonly source: string;
},): void {
  if (network !== 'none') {
    return;
  }
  throw new Error(networkNoneOnACloneMessage({ source, },),);
}

//endregion The refusal on a clone
