/**
 Types and provider constants of Google Cloud's Compute Engine price list.

 @module
 */

import type { PriceListRead, } from './price-list-types.ts';

//region Constants

/**
 Compute Engine's service identifier in the Cloud Billing Catalog API.
 */
export const GCLOUD_BILLING_SERVICE_ID: string = '6F81-5844-456A';

/**
 Base URL of the Cloud Billing Catalog SKU list for Compute Engine.
 */
export const GCLOUD_BILLING_CATALOG_URL: string =
  `https://cloudbilling.googleapis.com/v1/services/${GCLOUD_BILLING_SERVICE_ID}/skus`;

/**
 File name stem of Google Cloud's dated price copy.
 */
export const GCLOUD_PRICE_LIST_NAME: string = 'gcloud-compute';

//endregion Constants

//region Types

/**
 One normalized Compute Engine price rate: a machine family in one region, for
 one resource and usage type.

 @example
 ```ts
 const rate: GcloudRateEntry = { family: 'n4', region: 'northamerica-northeast1', resource: 'CPU', usage: 'Preemptible', usdPerHour: 0.00604 };
 ```
 */
export type GcloudRateEntry = {
  /**
   Lower-case machine family token, such as `n4` or `c4a`.
   */
  readonly family: string;
  /**
   Compute Engine region name.
   */
  readonly region: string;
  /**
   Resource the rate prices: one vCPU, one gibibyte of memory, or one graphics
  card named by `family` such as `nvidia-tesla-t4`.
   */
  readonly resource: 'CPU' | 'GPU' | 'RAM';
  /**
   Usage type the catalog calls this rate.
   */
  readonly usage: 'OnDemand' | 'Preemptible';
  /**
   USD per vCPU-hour or per GiB-hour, excluding tax.
   */
  readonly usdPerHour: number;
};

/**
 Normalized Compute Engine rates read from the catalog or dated copy.
 */
export type GcloudPriceEntries = readonly GcloudRateEntry[];

/**
 What Google Cloud's price list reader answers.
 */
export type GcloudPriceListRead = PriceListRead<GcloudPriceEntries>;

//endregion Types
