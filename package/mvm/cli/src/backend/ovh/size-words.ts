/**
 The words a person reads about an OVHcloud size: what a size holds, whether it is
 OVHcloud's flexible instance, and what an hour of it costs.

 One machine described here is described the same way everywhere it appears: in the
 line a create prints, in the rows a listing prints, in the refusal that names the
 sizes nearest an ask, and in the answer an MCP caller is given. That is why these
 live together, apart from the rules that choose a size: a wording change touches
 one file, and no caller can word one machine two ways.

 @module
 */

import { MEBIBYTES_PER_GIBIBYTE, } from '../../config.ts';
import { NO_PRICE, } from './catalog-prices.ts';
import type { OvhFlavor, } from './types.ts';

/**
 Answer for a size that is no flexible twin, so absence travels as a distinct value
 rather than a nullish union.
 */
export const NO_FLAVOR: unique symbol = Symbol(
  'answers that this size is no flexible twin',
);

//region The flexible twin

/**
 Part of a flavor name that marks the flex variation of the same size.
 */
export const FLEX_SUFFIX = '-flex';

/**
 Whether a flavor's name is the flex variation of a size.
 
 OVHcloud's own guide to creating an instance writes the option as "Flexible
 instance (available for eligible models only): single 50 GB disk, allows
 resizing to higher or lower models", and the same catalogue lists a size of that
 family under the plain size's name with `-flex` on the end and 50 GB of disk
 (`https://docs.ovhcloud.com/en/guides/public-cloud/compute/getting-started`,
 section 4.9, read on 2026-11-28). The suffix is therefore the whole way to find
 the twin of a size.
 
 @param flavor - flavor whose name is read
 
 @returns whether the name carries the flex suffix
 
 @example
 ```ts
 isFlexFlavor({ flavor: { name: 'c3-4-flex' } }); // true
 ```
 */
export function isFlexFlavor(flavor: OvhFlavor,): boolean {
  return flavor.name
    .toLowerCase()
    .endsWith(FLEX_SUFFIX,);
}

//region Describing a flexible twin

/**
 Names the plain size a flexible twin belongs to, so a line can say which size the
 machine was flexed from.
 
 @param flavor - size to read the name of
 
 @returns the plain size's name, or {@link NO_FLAVOR} when the size is no twin
 
 @example
 ```ts
 flexibleTwinName({ flavor: b3_16_flex }); // 'b3-16'
 flexibleTwinName({ flavor: d2_4 }); // NO_FLAVOR
 ```
 */
export function flexibleTwinName({
  flavor,
}: {
  readonly flavor: OvhFlavor;
},): string | typeof NO_FLAVOR {
  return (isFlexFlavor(flavor,))
    ? flavor.name
      .slice(
      0,
      -FLEX_SUFFIX.length,
      )
    : NO_FLAVOR;
}

/**
 The clause a create adds to the line about the size it picked: which size the
 machine is the flexible twin of, or that OVHcloud lists no twin for it at all.
 
 A size a person named outright gets no clause, because it is made exactly as
 typed and nothing about it was changed.
 
 @param flavor - size the create picked
 
 @param named - whether a person named this size outright rather than mvm picking it
 
 @returns the clause, beginning with its comma, or `''` when there is nothing to say
 
 @example
 ```ts
 describeTwinClause({ flavor: b3_16_flex, named: false }); // ', the flexible twin of b3-16'
 describeTwinClause({ flavor: d2_4, named: false });        // ', and OVHcloud lists no flexible twin for it, so it is taken as it is'
 ```
 */
export function describeTwinClause({
  flavor,
  named,
}: {
  readonly flavor: OvhFlavor;
  readonly named: boolean;
},): string {
  if (named) {
    return '';
  }
  /**
   The plain size this machine is the twin of, when it is one.
   */
  const plain = flexibleTwinName({ flavor, },);
  return (plain === NO_FLAVOR)
    ? ', and OVHcloud lists no flexible twin for it, so it is taken as it is'
    : `, the flexible twin of ${plain}`;
}

//region Describing a size

/**
 Mebibytes in one unit of the number OVHcloud's catalogue lists for a size.
 
 Measured once, on a size listed with 4: its guest's firmware memory device read
 `Size: 4000 MB` and its kernel's boot line read `Memory: 2901048K/4095460K`, so a
 size listed with 4 holds 4000 MiB, which is 3.91 GiB, and neither 4 GiB nor 4 GB
 in thousands. OVHcloud's own guide to the OpenStack client prints `4000` in the
 RAM column of the same size
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`, "What a
 size's memory number comes to inside the guest").
 */
const MEBIBYTES_PER_LISTED_UNIT = 1_000;

/**
 Decimal places a size's memory is stated to in gibibytes, so 8000 MiB reads as
 `7.81 GiB`, the way the owner's own example of 2026-11-28 does.
 */
const GIBIBYTE_DECIMAL_PLACES = 2;

/**
 Describes one size's numbers as a person reads them, saying what the catalogue's
 memory number comes to.
 
 The catalogue's number is OVHcloud's own label for the size, so it stays in the
 line; what the machine holds is stated beside it, in mebibytes and in gibibytes,
 because a person budgeting memory acts on the amount the guest gets.
 
 @param flavor - size whose numbers are described
 
 @returns its virtual CPUs, memory and disk
 
 @example
 ```ts
 describeSize({ flavor }); // '2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk'
 ```
 */
export function describeSize({
  flavor,
}: {
  readonly flavor: OvhFlavor;
},): string {
  /**
   Memory the size holds, in mebibytes: the catalogue's number counts thousands.
   */
  const mebibytes = flavor.ram * MEBIBYTES_PER_LISTED_UNIT;
  /**
   The same amount in gibibytes, to two decimals.
   */
  const gibibytes = (mebibytes / MEBIBYTES_PER_GIBIBYTE)
    .toFixed(GIBIBYTE_DECIMAL_PLACES,);
  return `${String(flavor.vcpus,)} vCPUs, ${String(mebibytes,)} MiB (${gibibytes} GiB) of memory, which OVHcloud lists as ${String(flavor.ram,)} GiB, ${String(flavor.disk,)} GB of disk`;
}

/**
 Describes one flavor as a person reads it in a report or a refusal.
 
 @param flavor - flavor to describe
 
 @returns its name with its virtual CPUs, memory and disk
 
 @example
 ```ts
 describeFlavor({ flavor }); // 'b3-8 (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)'
 ```
 */
export function describeFlavor(flavor: OvhFlavor,): string {
  return `${flavor.name} (${describeSize({ flavor, },)})`;
}

//endregion Describing a size

//region Describing what an hour costs

/**
 What an hour of one size's machine costs, in the catalogue's own words: the
 instance row, the public IPv4 address line and the size's own local storage,
 summed and stated once.
 
 @param price - the whole hour, as {@link hourlyPriceFor} answers it
 
 @param currency - currency the catalogue states that hour in
 
 @returns the hour as a person reads it, or `''` when no price could be read
 
 @example
 ```ts
 describeHourlyPrice({ currency: 'CAD', price: 0.06392 });
 // '0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax'
 ```
 */
export function describeHourlyPrice({
  currency,
  price,
}: {
  readonly currency: string;
  readonly price: number | typeof NO_PRICE;
},): string {
  return (price === NO_PRICE)
    ? ''
    : `${String(price,)} ${currency} per hour counting the instance, its public IPv4 address and its local storage, excluding tax`;
}

/**
 One machine a create would make, in the words its own line uses: the size, what
 it holds and whether it is a flexible twin, with no price clause.
 
 This is the one place those words are built, so the create's line, the list
 command's rows and the answer an MCP caller gets cannot describe one machine two
 ways.
 
 @param flavor - the size the machine would be made from
 
 @param named - whether a person named this size outright rather than mvm picking it
 
 @returns the machine described, beginning with the size's name
 
 @example
 ```ts
 describeMachineHolding({ flavor: d2_8, named: false });
 // 'd2-8 (4 vCPUs, ...), and OVHcloud lists no flexible twin for it, so it is taken as it is'
 ```
 */
export function describeMachineHolding({
  flavor,
  named,
}: {
  readonly flavor: OvhFlavor;
  readonly named: boolean;
},): string {
  return `${describeFlavor(flavor,)}${describeTwinClause({
    flavor,
    named,
  },)}`;
}

/**
 One machine a create would make, in the words its own line uses: the size, what
 it holds, whether it is a flexible twin and what an hour of it costs.
 
 @param currency - currency the catalogue states the hour in, `''` when unread
 
 @param flavor - the size the machine would be made from
 
 @param named - whether a person named this size outright rather than mvm picking it
 
 @param price - the whole hour, or {@link NO_PRICE} when none could be read
 
 @returns the machine described, beginning with the size's name
 
 @example
 ```ts
 describeMachine({ currency: 'CAD', flavor: d2_8, named: false, price: 0.06392 });
 ```
 */
export function describeMachine({
  currency,
  flavor,
  named,
  price,
}: {
  readonly currency: string;
  readonly flavor: OvhFlavor;
  readonly named: boolean;
  readonly price: number | typeof NO_PRICE;
},): string {
  /**
   What the hour costs, in the words a person reads it in, or the clause saying
   none could be read.
   */
  const hour = describeHourlyPrice({
    currency,
    price,
  },);
  return `${describeMachineHolding({
    flavor,
    named,
  },)}${
    (hour === '')
      ? ', no published hourly price could be read so the smallest numbers win'
      : `, ${hour}`
  }`;
}


//endregion Describing what an hour costs
