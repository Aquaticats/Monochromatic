/**
 Real Compute Engine graphics-card SKU rows copied from Google's Cloud Billing
 Catalog response read on 2026-12-25, keeping only the fields the parser reads.

 They are the T4 and L4 rows for the Americas group that includes us-central1,
 spot and on demand, without anything of the account.

 @module
 */

/**
 The real T4 and L4 rows as the catalog answered on 2026-12-25.
 */
export const REAL_GRAPHICS_CARD_SKU_ROWS: readonly unknown[] = [
  {
    category: {
      resourceFamily: 'Compute',
      resourceGroup: 'GPU',
      serviceDisplayName: 'Compute Engine',
      usageType: 'Preemptible',
    },
    description: 'Nvidia Tesla T4 GPU attached to Spot Preemptible VMs running in Americas',
    pricingInfo: [{
      currencyConversionRate: 1,
      effectiveTime: '2026-12-25T08:00:00Z',
      pricingExpression: {
        baseUnit: 's',
        baseUnitConversionFactor: 3_600,
        baseUnitDescription: 'second',
        displayQuantity: 1,
        tieredRates: [{
          startUsageAmount: 0,
          unitPrice: {
            currencyCode: 'USD',
            nanos: 210_000_000,
            units: '0',
          },
        },],
        usageUnit: 'h',
        usageUnitDescription: 'hour',
      },
      summary: '',
    },],
    serviceRegions: [
      'us-central1',
      'us-east1',
      'us-west1',
    ],
  },
  {
    category: {
      resourceFamily: 'Compute',
      resourceGroup: 'GPU',
      serviceDisplayName: 'Compute Engine',
      usageType: 'OnDemand',
    },
    description: 'Nvidia Tesla T4 GPU running in Americas',
    pricingInfo: [{
      currencyConversionRate: 1,
      effectiveTime: '2026-12-25T08:00:00Z',
      pricingExpression: {
        baseUnit: 's',
        baseUnitConversionFactor: 3_600,
        baseUnitDescription: 'second',
        displayQuantity: 1,
        tieredRates: [{
          startUsageAmount: 0,
          unitPrice: {
            currencyCode: 'USD',
            nanos: 350_000_000,
            units: '0',
          },
        },],
        usageUnit: 'h',
        usageUnitDescription: 'hour',
      },
      summary: '',
    },],
    serviceRegions: [
      'us-central1',
      'us-east1',
      'us-west1',
    ],
  },
  {
    category: {
      resourceFamily: 'Compute',
      resourceGroup: 'GPU',
      serviceDisplayName: 'Compute Engine',
      usageType: 'OnDemand',
    },
    description: 'Nvidia L4 GPU running in Americas',
    pricingInfo: [{
      currencyConversionRate: 1,
      effectiveTime: '2026-12-25T08:00:00Z',
      pricingExpression: {
        baseUnit: 's',
        baseUnitConversionFactor: 3_600,
        baseUnitDescription: 'second',
        displayQuantity: 1,
        tieredRates: [{
          startUsageAmount: 0,
          unitPrice: {
            currencyCode: 'USD',
            nanos: 560_040_239,
            units: '0',
          },
        },],
        usageUnit: 'h',
        usageUnitDescription: 'hour',
      },
      summary: '',
    },],
    serviceRegions: [
      'us-central1',
      'us-east1',
      'us-west1',
    ],
  },
  {
    category: {
      resourceFamily: 'Compute',
      resourceGroup: 'GPU',
      serviceDisplayName: 'Compute Engine',
      usageType: 'Preemptible',
    },
    description: 'Nvidia L4 GPU attached to Spot Preemptible VMs running in Americas',
    pricingInfo: [{
      currencyConversionRate: 1,
      effectiveTime: '2026-12-25T08:00:00Z',
      pricingExpression: {
        baseUnit: 's',
        baseUnitConversionFactor: 3_600,
        baseUnitDescription: 'second',
        displayQuantity: 1,
        tieredRates: [{
          startUsageAmount: 0,
          unitPrice: {
            currencyCode: 'USD',
            nanos: 335_200_000,
            units: '0',
          },
        },],
        usageUnit: 'h',
        usageUnitDescription: 'hour',
      },
      summary: '',
    },],
    serviceRegions: [
      'us-central1',
      'us-east1',
      'us-west1',
    ],
  },
];

/**
 The T4 spot rate per hour the real catalog row carries.
 */
export const REAL_T4_SPOT_USD = 0.21;

/**
 The T4 on-demand rate per hour the real catalog row carries.
 */
export const REAL_T4_ON_DEMAND_USD = 0.35;

/**
 The L4 spot rate per hour the real catalog row carries.
 */
export const REAL_L4_SPOT_USD = 0.3352;

/**
 The L4 on-demand rate per hour the real catalog row carries.
 */
export const REAL_L4_ON_DEMAND_USD = 0.560040239;
