/**
 Direct Service Quotas and Price List reads answered in the CLI's JSON shape.

 @module
 */

import { AWS_ACCOUNT_REGION, } from './config.ts';
import type {
  AwsDirectReadOptions,
  AwsPriceFilter,
} from './aws-direct-read-types.ts';
import {
  askJson,
  followPages,
} from './aws-direct-read-helpers.ts';

//region Constants

/**
 Service code of EC2 in Service Quotas.
 */
const EC2_SERVICE_CODE = 'ec2';

/**
 Service code of EC2 in the Price List Query API.
 */
const EC2_PRICE_SERVICE_CODE = 'AmazonEC2';

/**
 Target prefix of Service Quotas.
 */
const SERVICE_QUOTAS_TARGET_PREFIX = 'ServiceQuotasV20190624';

/**
 Target prefix of the Price List Query API.
 */
const PRICING_TARGET_PREFIX = 'AWSPriceListService';

//endregion Constants

//region JSON reads

/**
 What `aws service-quotas list-service-quotas --service-code ec2 --quota-code <code> --output json`
 prints, every page followed.

 @param options - bounds, region, quota code and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await listAwsServiceQuotas({ quotaCode: 'L-1216C47A', region: 'us-east-1' });
 ```
 */
export async function listAwsServiceQuotas(
  options: AwsDirectReadOptions & {
    readonly quotaCode: string;
    readonly region: string;
    readonly serviceCode?: string;
  },
): Promise<unknown> {
  /**
   Service code asked.
   */
  const serviceCode = options.serviceCode ?? EC2_SERVICE_CODE;
  /**
   The call as messages name it.
   */
  const what = `service-quotas list-service-quotas in ${options.region}`;
  /**
   AWS operation name.
   */
  const operation = 'ListServiceQuotas';
  return await followPages({
    ask: async function askPage(request,) {
      return await askJson({
        bodyObject: {
          ...((request.token === undefined) ? {} : { NextToken: request.token, }),
          QuotaCode: options.quotaCode,
          ServiceCode: serviceCode,
        },
        operation,
        options,
        protocol: 'json',
        region: options.region,
        service: 'servicequotas',
        target: `${SERVICE_QUOTAS_TARGET_PREFIX}.${operation}`,
        what,
      },);
    },
    firstPageKeys: [],
    resultKeys: ['Quotas',],
    what,
  },);
}

/**
 What `aws service-quotas get-aws-default-service-quota --service-code ec2 --quota-code <code> --output json`
 prints.

 @param options - bounds, region, quota code and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await getAwsDefaultServiceQuota({ quotaCode: 'L-1216C47A', region: 'us-east-1' });
 ```
 */
export async function getAwsDefaultServiceQuota(
  options: AwsDirectReadOptions & {
    readonly quotaCode: string;
    readonly region: string;
    readonly serviceCode?: string;
  },
): Promise<unknown> {
  /**
   Service code asked.
   */
  const serviceCode = options.serviceCode ?? EC2_SERVICE_CODE;
  /**
   The call as messages name it.
   */
  const what = `service-quotas get-aws-default-service-quota in ${options.region}`;
  /**
   AWS operation name.
   */
  const operation = 'GetAWSDefaultServiceQuota';
  return await askJson({
    bodyObject: {
      QuotaCode: options.quotaCode,
      ServiceCode: serviceCode,
    },
    operation,
    options,
    protocol: 'json',
    region: options.region,
    service: 'servicequotas',
    target: `${SERVICE_QUOTAS_TARGET_PREFIX}.${operation}`,
    what,
  },);
}

/**
 What `aws pricing get-products --service-code AmazonEC2 --filters ... --output json`
 prints, every page followed and its product strings merged.

 @param options - bounds, region, filters and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const answer = await getAwsProducts({ filters: [{ field: 'regionCode', value: 'us-east-1' }], region: 'us-east-1' });
 ```
 */
export async function getAwsProducts(
  options: AwsDirectReadOptions & {
    readonly filters: readonly AwsPriceFilter[];
    readonly region?: string;
    readonly serviceCode?: string;
  },
): Promise<unknown> {
  /**
   Region whose endpoint is asked.
   */
  const region = options.region ?? AWS_ACCOUNT_REGION;
  /**
   Service code asked.
   */
  const serviceCode = options.serviceCode ?? EC2_PRICE_SERVICE_CODE;
  /**
   The call as messages name it.
   */
  const what = `pricing get-products in ${region}`;
  /**
   AWS operation name.
   */
  const operation = 'GetProducts';
  return await followPages({
    ask: async function askPage(request,) {
      return await askJson({
        bodyObject: {
          Filters: options.filters
            .map(function wireFilter(filter,) {
              return {
                Field: filter.field,
                Type: filter.type ?? 'TERM_MATCH',
                Value: filter.value,
              };
            },),
          ...((request.token === undefined) ? {} : { NextToken: request.token, }),
          ServiceCode: serviceCode,
        },
        operation,
        options,
        protocol: 'json',
        region,
        service: 'pricing',
        target: `${PRICING_TARGET_PREFIX}.${operation}`,
        what,
      },);
    },
    firstPageKeys: ['FormatVersion',],
    resultKeys: ['PriceList',],
    what,
  },);
}

//endregion JSON reads
