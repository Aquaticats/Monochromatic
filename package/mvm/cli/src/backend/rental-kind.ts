/**
 How a rented machine is billed: capacity a provider may take back (`spot`), or
 a machine the provider keeps (`on-demand`).

 Which places sell which kind is read from the providers' own sources:

 - Google Compute Engine sells `SPOT` and `STANDARD` provisioning models
   (`package/mvm/cli/doc/the-google-cloud-backend.md`, and the models this
   backend already asks for in `gcloud/create-size-types.ts`).
 - Amazon EC2 sells spot and on-demand instances
   (`https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-on-demand-instances.html`,
   cited in `aws/reads.ts`).
 - Beam's tiers are `spot` (preemptible), `shared` and `performance`
   (`package/mvm/cli/doc/the-beam-backend.md`, "A create asks for Beam's
   **spot** tier first"); a Beam container sandbox takes the same tiers
   (`package/mvm/cli/doc/running-a-job-in-a-container.md`).
 - Google Cloud Run jobs have no spot price: `https://cloud.google.com/run/pricing`
   read on 2026-12-31 lists Jobs (and delayed jobs) on-demand rates only, with
   no spot rate.
 - Hetzner Cloud sells no spot servers: its OpenAPI schema
   `https://docs.hetzner.cloud/cloud.spec.json` read on 2026-12-31 has no
   spot or preemptible field in `CreateServerRequest` or `ServerType`, and
   `https://docs.hetzner.com/cloud/servers/overview/` offers shared and
   dedicated on-demand plans only.
 - OVHcloud Public Cloud instances sell hourly and monthly on-demand prices and
   no spot price (`https://www.ovh.com/world/es/public-cloud/instances/precios/`
   read on 2026-12-31, and the OVHcloud Public Cloud key-concepts guide).
 - Podman, libvirt, Hyper-V and UTM rent nothing: their machines run on this
   computer or on one of the owner's own computers.

 @module
 */

//region Names

/**
 The two ways `--rental` asks a machine to be billed.
 */
export type RentalKind = 'spot' | 'on-demand';

/**
 Every word `--rental` accepts, in the order help lists them.
 */
export const RENTAL_KINDS: readonly RentalKind[] = [
  'spot',
  'on-demand',
];

/**
 Returned when neither `--rental` nor `--no-spot` was given: a unique symbol
 models "no rental kind asked for" without a nullish union.

 @example
 ```ts
 const rental = NO_RENTAL_KIND;
 ```
 */
export const NO_RENTAL_KIND: unique symbol = Symbol('neither --rental nor --no-spot was given',);

//endregion Names

//region What each backend sells

/**
 Whether `value` names one of the two rental words.

 @param value - candidate word

 @returns whether the word is `spot` or `on-demand`

 @example
 ```ts
 isRentalKind('spot'); // true
 ```
 */
export function isRentalKind(value: unknown,): value is RentalKind {
  return (value === 'spot') || (value === 'on-demand');
}

/**
 Turns the `--rental` and `--no-spot` words into one rental kind.

 @param noSpot - whether `--no-spot` was given

 @param rental - value of `--rental` when given

 @returns the rental kind asked for, or {@link NO_RENTAL_KIND} when neither word was given

 @throws Error when `--no-spot` stands beside `--rental spot`

 @example
 ```ts
 rentalOfCliOptions({ noSpot: true }); // 'on-demand'
 ```
 */
export function rentalOfCliOptions({
  noSpot,
  rental,
}: {
  readonly noSpot?: unknown;
  readonly rental?: unknown;
},): RentalKind | typeof NO_RENTAL_KIND {
  /**
   Word `--rental` named, or the sentinel when it names neither kind.
   */
  const asked = isRentalKind(rental,) ? rental : NO_RENTAL_KIND;
  if (noSpot !== true)
    return asked;
  if (asked === 'spot') {
    throw new Error(
      '--no-spot asks for a machine the provider keeps and --rental spot asks for spare capacity it may take back, so the two cannot be asked together',
    );
  }
  return 'on-demand';
}

/**
 The words that drop the rental option asked for, so this computer may take the job.

 @param rental - rental kind asked for

 @returns the option words a person drops

 @example
 ```ts
 dropRentalOptionWords('on-demand'); // '--rental on-demand or --no-spot'
 ```
 */
export function dropRentalOptionWords(rental: RentalKind,): string {
  return (rental === 'spot') ? '--rental spot' : '--rental on-demand or --no-spot';
}

/**
 Why auto cannot choose this computer or a host place when a rental kind was asked for.

 @param rental - rental kind asked for

 @returns one sentence naming the way without the option

 @example
 ```ts
 noRentedPlaceIsLeftReason('on-demand');
 ```
 */
export function noRentedPlaceIsLeftReason(rental: RentalKind,): string {
  return `no rented place is left: this workstation does not rent; drop ${dropRentalOptionWords(rental,)} to let this computer take the job`;
}

/**
 Rented backends that sell both kinds, those that sell on-demand alone, and the
 local and host backends that rent nothing.

 @example
 ```ts
 backendSellsRental({ backend: 'gcloud-run', rental: 'spot' }); // false
 ```
 */
const SOLD_RENTALS: Readonly<Record<string, readonly RentalKind[]>> = {
  aws: RENTAL_KINDS,
  beam: RENTAL_KINDS,
  'beam-container': RENTAL_KINDS,
  gcloud: RENTAL_KINDS,
  'gcloud-run': ['on-demand',],
  hetzner: ['on-demand',],
  ovh: ['on-demand',],
};

/**
 Whether a place sells the kind of machine asked for. A place absent from the
 table rents nothing.

 @param backend - backend word

 @param rental - kind of rental asked for

 @returns whether the backend sells that kind

 @example
 ```ts
 backendSellsRental({ backend: 'gcloud', rental: 'spot' }); // true
 ```
 */
export function backendSellsRental({
  backend,
  rental,
}: {
  readonly backend: string;
  readonly rental: RentalKind;
},): boolean {
  /**
   Kinds this backend sells, or absent when it rents nothing.
   */
  const kinds = SOLD_RENTALS[backend];
  if (kinds === undefined)
    return false;
  return kinds.includes(rental,);
}

//endregion What each backend sells

//region Refusals

/**
 Refuses `--rental` on a backend that rents nothing, in one sentence saying why.

 @param backend - backend word

 @param rental - kind of rental asked for

 @param runsOn - where that backend's machines run

 @throws Error naming the backend, where its machines run and the option

 @example
 ```ts
 refuseRentalOfBackendThatRentsNothing({ backend: 'libvirt', rental: 'spot', runsOn: 'on this computer' });
 ```
 */
export function refuseRentalOfBackendThatRentsNothing({
  backend,
  rental,
  runsOn,
}: {
  readonly backend: string;
  readonly rental: RentalKind;
  readonly runsOn: string;
}): never {
  throw new Error(
    `the ${backend} backend rents nothing: its machines run ${runsOn}, so --rental ${rental} cannot be honoured`,
  );
}

/**
 Refuses a spot rental on a backend that sells only on-demand machines, in one
 sentence saying why.

 @param backend - backend word

 @param rental - kind of rental asked for

 @throws Error when `rental` is `spot`

 @example
 ```ts
 refuseSpotOnOnDemandBackend({ backend: 'hetzner', rental: 'spot' });
 ```
 */
export function refuseSpotOnOnDemandBackend({
  backend,
  rental,
}: {
  readonly backend: string;
  readonly rental: RentalKind;
}): void {
  if (rental !== 'spot')
    return;
  throw new Error(
    `the ${backend} backend has no spot machines: it sells on-demand machines only, so --rental spot cannot be honoured`,
  );
}

/**
 Refuses `--rental` beside a source machine a clone or a run would copy, because a
 copy keeps its source's rental kind.

 @param rental - rental kind asked for

 @param source - source machine name

 @throws Error naming the source and the option

 @example
 ```ts
 refuseRentalBesideSource({ rental: 'spot', source: 'dev-01' });
 ```
 */
export function refuseRentalBesideSource({
  rental,
  source,
}: {
  readonly rental: RentalKind;
  readonly source: string;
}): never {
  throw new Error(
    `a clone of ${source} keeps its source's rental kind, so --rental ${rental} cannot be honoured with it: drop the source machine, or drop --rental and clone as the source is`,
  );
}

/**
 Refuses `--rental` on a command that named a backend renting nothing, or beside
 a `--from` source machine, before the backend is loaded.

 @param args - parsed command arguments, holding the command word, a source machine and a rental kind

 @param kind - backend word the command named

 @throws Error when the backend rents nothing or a clone was asked with rental

 @example
 ```ts
 refuseRentalForTheCommand({ cmd: 'create', kind: 'libvirt', rental: 'spot' });
 ```
 */
export function refuseRentalForTheCommand({
  args,
  kind,
}: {
  readonly args: {
    readonly cmd: string;
    readonly from?: string;
    readonly rental?: RentalKind;
  };
  readonly kind: string;
}): void {
  if (args.rental === undefined)
    return;
  if ((args.cmd === 'create') && (args.from !== undefined))
    refuseRentalBesideSource({
      rental: args.rental,
      source: args.from,
    },);
  if ((kind === 'podman') || (kind === 'libvirt'))
    refuseRentalOfBackendThatRentsNothing({
      backend: kind,
      rental: args.rental,
      runsOn: 'on this computer',
    },);
  if ((kind === 'hyper-v') || (kind === 'windows-sandbox'))
    refuseRentalOfBackendThatRentsNothing({
      backend: kind,
      rental: args.rental,
      runsOn: 'on the Windows computer',
    },);
  if (kind === 'utm')
    refuseRentalOfBackendThatRentsNothing({
      backend: kind,
      rental: args.rental,
      runsOn: 'on the Mac',
    },);
}

//endregion Refusals

//region Reading a model or tier

/**
 The rental kind of a Google Cloud provisioning model.

 @param model - `SPOT` or `STANDARD`

 @returns `spot` for `SPOT`, `on-demand` otherwise

 @example
 ```ts
 rentalOfGcloudModel('SPOT'); // 'spot'
 ```
 */
export function rentalOfGcloudModel(model: string,): RentalKind {
  return (model === 'SPOT') ? 'spot' : 'on-demand';
}

/**
 The Google Cloud provisioning model a rental asks for.

 @param rental - kind of rental

 @returns `SPOT` for `spot`, `STANDARD` for `on-demand`

 @example
 ```ts
 gcloudModelOfRental('on-demand'); // 'STANDARD'
 ```
 */
export function gcloudModelOfRental(rental: RentalKind,): 'SPOT' | 'STANDARD' {
  return (rental === 'spot') ? 'SPOT' : 'STANDARD';
}

/**
 The rental kind of a Beam tier.

 @param tier - `spot`, `shared` or `performance`

 @returns `spot` for the spot tier, `on-demand` for the tiers Beam does not take back

 @example
 ```ts
 rentalOfBeamTier('shared'); // 'on-demand'
 ```
 */
export function rentalOfBeamTier(tier: string,): RentalKind {
  return (tier === 'spot') ? 'spot' : 'on-demand';
}

//endregion Reading a model or tier
