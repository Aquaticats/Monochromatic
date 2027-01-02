/**
 Which Google Cloud machine types give their guest a `/dev/kvm`, so a virtual
 machine can run inside the machine.

 Google Cloud takes `--enable-nested-virtualization` for every machine type and
 makes a machine without `/dev/kvm` where the type has no such feature, and no
 field of its machine-type listing says which have it. So the series that have it
 are named here, and a job that needs KVM is offered no other.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import {
  gcloudGraphicsCardHourUsd,
  type GcloudPriceListRead,
} from '../price-lists/gcloud-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import type { GcloudCreateAttempt, } from './create-size-types.ts';
import type { GcloudMachineType, } from './types.ts';

//region Series

/**
 Machine series whose guest had `/dev/kvm` when one machine of each was made with
 `--enable-nested-virtualization` on 2026-12-25. E2, N2D and C2D were made the
 same way and had none, which agrees with Google's page on nested virtualization.
 The readings are in
 `package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md`.
 */
const SERIES_WITH_NESTED_VIRTUALIZATION: ReadonlySet<string> = new Set([
  'c2',
  'c3',
  'c4',
  'n1',
  'n2',
  'n4',
  'n4d',
],);

/**
 Whether a machine type belongs to a series whose guest can have `/dev/kvm`.

 @param machineType - machine type name

 @returns whether virtual machines can run inside it

 @example
 ```ts
 hasNestedVirtualization('n2-standard-8'); // true
 hasNestedVirtualization('e2-standard-8'); // false
 ```
 */
export function hasNestedVirtualization(machineType: string,): boolean {
  return SERIES_WITH_NESTED_VIRTUALIZATION.has(machineType.split('-',)[0] ?? '',);
}

/**
 The accelerator type each Google Cloud machine series can attach, from Google's
 GPU platforms table: N1 takes Tesla T4, the only card attached to a machine in
 this project's measurement of 2026-12-25
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md` records the
 machine shape), and G2 takes L4.
 */
const GRAPHICS_CARD_BY_SERIES: ReadonlyMap<string, string> = new Map([
  [
    'n1',
    'nvidia-tesla-t4',
  ],
  [
    'g2',
    'nvidia-l4',
  ],
],);

/**
 Cards attached to one machine that needs a graphics card: one, because the
 account holds one card at a time.
 */
export const GRAPHICS_CARDS_PER_MACHINE: number = 1;

/**
 The accelerator type one machine type can attach.

 @param machineType - machine type name

 @returns accelerator type name, or empty text when the series cannot take one

 @example
 ```ts
 graphicsCardForMachineType('n1-standard-8'); // 'nvidia-tesla-t4'
 graphicsCardForMachineType('e2-standard-4'); // ''
 ```
 */
export function graphicsCardForMachineType(machineType: string,): string {
  return GRAPHICS_CARD_BY_SERIES.get(machineType.split('-',)[0] ?? '',) ?? '';
}

//endregion Series

//region Needs

/**
 Leaves out the machine types that cannot meet a job's needs, and every type
 with graphics cards built into it unless no card is needed and its price
 leaves those cards out.

 @param named - machine type the caller named, or `''`

 @param needs - needs the job declared

 @param types - machine types the selected zones offer

 @returns the types that meet the needs

 @throws Error when the job needs KVM and the named type has none, the job
 needs a card and the named type cannot attach one, or a type with cards built
 in is named without a card asked for

 @example
 ```ts
 machineTypesThatMeetTheNeeds({ named: '', needs: ['kvm'], types });
 ```
 */
export function machineTypesThatMeetTheNeeds({
  named,
  needs,
  types,
}: {
  readonly named: string;
  readonly needs: readonly VirtualMachineNeed[];
  readonly types: readonly GcloudMachineType[];
},): readonly GcloudMachineType[] {
  /**
   Whether the job asks for a graphics card.
   */
  const wantsCard = needs.includes('graphics-card',);
  if (wantsCard && (named !== '')
    && (graphicsCardForMachineType(named,) === '')) {
    throw new Error(
      `nothing was rented: the job needs a graphics card, and a Google Cloud machine of the type ${named} cannot attach one; name a type of one of the series ${
        [...GRAPHICS_CARD_BY_SERIES.keys(),].join(', ',)
      }, or name none and let the floors choose one`,
    );
  }
  /**
   Whether the named type is offered with graphics cards built into it.
   */
  const namedHasBuiltInCards = (!wantsCard) && (named !== '')
    && types.some(function hasBuiltInCards(type,) {
      /**
       Cards built into this machine type.
       */
      const builtInCards = type.accelerators;
      return (type.name === named) && (builtInCards.length > 0);
    },);
  if (namedHasBuiltInCards) {
    throw new Error(
      `nothing was rented: the Google Cloud machine type ${named} has graphics cards built in and its price does not include them; name another type or name none and let the floors choose one`,
    );
  }
  if ((named !== '') && needs.includes('kvm',)
    && (!hasNestedVirtualization(named,))) {
    throw new Error(
      `nothing was rented: the job needs KVM, and a Google Cloud machine of the type ${named} has no /dev/kvm; name a type of one of the series ${
        [...SERIES_WITH_NESTED_VIRTUALIZATION,].join(', ',)
      }, or name none and let the floors choose one`,
    );
  }
  return types.filter(function canMeetNeeds(type,) {
    /**
     Cards built into this machine type.
     */
    const builtInCards = type.accelerators;
    if ((!wantsCard) && (builtInCards.length > 0))
      return false;
    if (needs.includes('kvm',) && (!hasNestedVirtualization(type.name,)))
      return false;
    if (wantsCard && (graphicsCardForMachineType(type.name,) === ''))
      return false;
    return true;
  },);
}

/**
 Marks each attempt of a job that needs KVM to ask for nested virtualization.

 @param attempts - attempts in the order they are tried

 @param needs - needs the job declared

 @returns the attempts, marked when the job needs KVM

 @throws Error when the job needs KVM and an attempt's type has none, which is
 the custom type made when no predefined type meets the floors

 @example
 ```ts
 attemptsThatMeetTheNeeds({ attempts, needs: ['kvm'] });
 ```
 */
export function attemptsThatMeetTheNeeds({
  attempts,
  needs,
  prices,
}: {
  readonly attempts: readonly GcloudCreateAttempt[];
  readonly needs: readonly VirtualMachineNeed[];
  readonly prices?: GcloudPriceListRead;
},): readonly GcloudCreateAttempt[] {
  if ((!needs.includes('kvm',)) && (!needs.includes('graphics-card',)))
    return attempts;
  return attempts.map(function askForNested(attempt,): GcloudCreateAttempt {
    /**
     Whether the attempt asks for a guest that can run virtual machines inside.
     */
    const nested = needs.includes('kvm',);
    if (nested && (!hasNestedVirtualization(attempt.machineType,))) {
      throw new Error(
        `nothing was rented: the job needs KVM, and no Google Cloud machine type with /dev/kvm has ${String(attempt.vcpus,)} vCPUs and ${String(attempt.memoryGiB,)} GiB in the selected zones; ask for less or name other zones`,
      );
    }
    /**
     Accelerator type the attempt's machine type can attach, when a card is needed.
     */
    const card = needs.includes('graphics-card',)
      ? graphicsCardForMachineType(attempt.machineType,)
      : '';
    if (needs.includes('graphics-card',) && (card === '')) {
      throw new Error(
        `nothing was rented: the job needs a graphics card, and no Google Cloud machine type that can attach one has ${String(attempt.vcpus,)} vCPUs and ${String(attempt.memoryGiB,)} GiB in the selected zones; ask for less or name other zones`,
      );
    }
    if (card === '') {
      return {
        ...attempt,
        ...(nested ? { nestedVirtualization: true as const, } : {}),
      };
    }
    /**
     Spot rate of the card in this region, when the price list carries one.
     */
    const spot = (prices === undefined)
      ? NO_PRICE_RATE
      : gcloudGraphicsCardHourUsd({
        accelerator: card,
        prices,
        region: attempt.region,
        usage: 'Preemptible',
      },);
    /**
     Standard rate of the card in this region, when the price list carries one.
     */
    const standard = (prices === undefined)
      ? NO_PRICE_RATE
      : gcloudGraphicsCardHourUsd({
        accelerator: card,
        prices,
        region: attempt.region,
        usage: 'OnDemand',
      },);
    return {
      ...attempt,
      ...(nested ? { nestedVirtualization: true as const, } : {}),
      graphicsCard: {
        count: GRAPHICS_CARDS_PER_MACHINE,
        ...((spot === NO_PRICE_RATE) ? {} : { spotUsdPerHour: spot, }),
        ...((standard === NO_PRICE_RATE) ? {} : { standardUsdPerHour: standard, }),
        type: card,
      },
    };
  },);
}

//endregion Needs
