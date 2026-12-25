/**
 Answer lines of the virtual provider: the price, region and read date of one
 chosen cloud offer, and the zero hourly charge of a local choice.

 @module
 */

import type { MachineKind, } from '../machine-kind.ts';
import type { CloudOffer, } from './create-offers.ts';

//region Constants

/**
 Decimals an answer line prints an hourly price with, enough to show a
 Cloud Billing Catalog rate such as 0.02964 USD per hour without rounding it.
 */
const PRICE_LINE_DECIMALS: number = 6;

/**
 Fewest decimals an answer line keeps when trimming trailing zeros.
 */
const PRICE_LINE_MIN_DECIMALS: number = 4;

//endregion Constants

//region Formatting

/**
 Counts the fraction digits kept after trimming trailing zeros down to four.

 @param fraction - fraction digits as printed

 @param length - digits considered at this step

 @returns kept digit count

 @example
 ```ts
 trimmedDecimals({ fraction: '029640', length: 6 }); // 5
 ```
 */
function trimmedDecimals({
  fraction,
  length,
}: {
  readonly fraction: string;
  readonly length: number;
},): number {
  if ((length <= PRICE_LINE_MIN_DECIMALS) || (fraction.charAt(length - 1,) !== '0'))
    return length;
  return trimmedDecimals({
    fraction,
    length: length - 1,
  },);
}

/**
 Formats one hourly price for an answer line, trimming trailing zeros beyond
 four decimals so 0.029640 prints as 0.02964 and 0.036000 as 0.0360.

 @param usd - hourly rate in USD

 @returns printed price text

 @example
 ```ts
 formatUsdPrice(0.02964); // '0.02964'
 ```
 */
function formatUsdPrice(usd: number,): string {
  /**
   Fixed-decimals text of the rate.
   */
  const fixed = usd.toFixed(PRICE_LINE_DECIMALS,);
  /**
   Position of the decimal point.
   */
  const dot = fixed.indexOf('.',);
  if (dot === (-1))
    return fixed;
  /**
   Fraction digits as printed.
   */
  const fraction = fixed.slice(dot + 1,);
  /**
   Length kept after trimming trailing zeros.
   */
  const end = trimmedDecimals({
    fraction,
    length: fraction.length,
  },);
  /**
   Whole part of the rate.
   */
  const whole = fixed.slice(
    0,
    dot,
  );
  /**
   Fraction part kept after trimming.
   */
  const kept = fraction.slice(
    0,
    end,
  );
  return `${whole}.${kept}`;
}

//endregion Formatting

//region Answer lines

/**
 Builds the line naming one chosen offer's price, region, read date and any
 fallback.

 @param offer - chosen cloud offer

 @returns one answer line

 @example
 ```ts
 const line = offerPriceLine(offer);
 ```
 */
export function offerPriceLine(offer: CloudOffer,): string {
  /**
   Price words, or that the price is unknown under fallback.
   */
  const priceWords = (offer.priceUsdPerHour === undefined)
    ? 'price unknown'
    : `${formatUsdPrice(offer.priceUsdPerHour,)} USD per hour`;
  /**
   Read-date words, or that no date was read.
   */
  const dateWords = (offer.priceReadOn === undefined)
    ? 'no price-read date'
    : `${(offer.priceStatus === 'stale') ? 'stale ' : ''}price list read on ${offer.priceReadOn}`;
  /**
   Named fallback clause, empty when the price was current.
   */
  const fallbackWords = (offer.priceStatus === 'current')
    ? ''
    : ` (fallback: ${offer.priceReason ?? ((offer.priceStatus === 'stale') ? 'refresh failed' : 'price list unreadable')})`;
  return `mvm: chose ${offer.description} at ${priceWords} in region ${offer.region}, ${dateWords}${fallbackWords}`;
}

/**
 Tells the caller of a job a container could have run what is different when a
 virtual machine took it: a container runs commands as root, and the machines of
 Google Cloud and Amazon run them as their login account.

 @param kind - kind of machine the job asked for

 @param offer - offer that took the job

 @returns the line, or none when nothing is different

 @example
 ```ts
 const lines = machineInsteadOfContainerLines({ kind: 'container', offer });
 ```
 */
export function machineInsteadOfContainerLines({
  kind,
  offer,
}: {
  readonly kind: MachineKind;
  readonly offer: CloudOffer;
},): readonly string[] {
  return ((kind === 'container') && ((offer.provider === 'gcloud') || (offer.provider === 'aws')))
    ? ['mvm: a virtual machine took this job, because it was the cheapest offer with room; its commands run as an ordinary account, so put sudo before one that needs root',]
    : [];
}

/**
 Builds the line naming the local workstation choice's zero hourly charge.

 @param kind - whether this workstation ran a container or a virtual machine

 @param pricedOn - calendar day as `YYYY-MM-DD` this choice was made

 @returns one answer line

 @example
 ```ts
 const line = localPriceLine({ kind: 'virtual-machine', pricedOn: '2026-12-19' });
 ```
 */
export function localPriceLine({
  kind,
  pricedOn,
}: {
  readonly kind?: MachineKind;
  readonly pricedOn: string;
},): string {
  /**
   Local route words of this kind.
   */
  const route = (kind === 'container')
    ? 'this workstation (local, podman)'
    : 'this workstation (local, libvirt)';
  return `mvm: chose ${route} at 0.0000 USD per hour in region this-workstation, no provider price list (priced ${pricedOn})`;
}

//endregion Answer lines
