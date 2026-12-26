/**
 One cold `sizes` asks each answer once, follows a paged price list one page at a
 time, and pauses once after a throttled page.

 The local server counts every request and records when each arrived; no account
 is asked anything.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  THROTTLING_JSON,
} from './fixture.aws-direct-answers.ts';
import {
  NO_ANSWER_OVERRIDE,
  type DirectServerAnswer,
  type DirectServerRequest,
} from './fixture.aws-direct-server.ts';
import {
  CREDENTIAL_CALL,
  WORLD,
  directCase,
} from './fixture.read-aws-case.ts';
import { it, } from '../../fixture.test-limits.ts';

/**
 The next page token of the made-up price list.
 */
const SECOND_PAGE_TOKEN = 'price-page-2';

/**
 One priced product of the made-up price list.

 @param instanceType - type the product prices

 @returns the product JSON text
 */
function pricedProduct(instanceType: string,): string {
  return JSON.stringify({
    product: { attributes: { instanceType, }, },
    serviceCode: 'AmazonEC2',
    terms: {
      OnDemand: {
        'SKU.TERM': {
          priceDimensions: {
            'SKU.TERM.RATE': {
              pricePerUnit: { USD: '0.2016000000', },
              unit: 'Hrs',
            },
          },
        },
      },
    },
  },);
}

/**
 The one priced product of an answer page.

 @param token - next page token, when this page has one

 @returns the answer
 */
function pricePage(token?: string,): DirectServerAnswer {
  return {
    body: JSON.stringify({
      FormatVersion: 'aws_v1',
      ...((token === undefined) ? {} : { NextToken: token, }),
      PriceList: [pricedProduct('m7i.xlarge',),],
    },),
    headers: { 'content-type': 'application/x-amz-json-1.1', },
  };
}

/**
 Counts one kind of the recorded requests.

 @param requests - recorded requests

 @param action - action or operation asked

 @returns how many there were
 */
function countOf({
  action,
  requests,
}: {
  readonly action: string;
  readonly requests: readonly DirectServerRequest[];
},): number {
  return requests.filter(function same(request,) {
    return request.action === action;
  },).length;
}

await describe({
  name: 'a cold sizes asks each page once',
  children: [
    it({
      name: 'follows the price list pages, asks each other answer once and starts only the credential program',
      fn: async () => {
        /**
         Moment each price list request arrived.
         */
        const priceTimes: number[] = [];
        /**
         Requests of the price list answered so far.
         */
        let priceAsked = 0;
        await using testCase = await directCase({
          answerOverride: function paged(request,) {
            if (request.action !== 'GetProducts')
              return NO_ANSWER_OVERRIDE;
            priceTimes.push(Date.now(),);
            priceAsked += 1;
            if (priceAsked === 1) {
              return {
                body: THROTTLING_JSON,
                headers: { 'content-type': 'application/x-amz-json-1.1', },
                status: 400,
              };
            }
            if (priceAsked === 2)
              return pricePage(SECOND_PAGE_TOKEN,);
            return pricePage();
          },
        },);
        /**
         What the listing answered.
         */
        const result = await testCase.mvm(['sizes',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(await testCase.programs(),).toEqual([CREDENTIAL_CALL,],);
        /**
         Recorded requests.
         */
        const {requests} = testCase.server;
        expect(countOf({ action: 'DescribeRegions', requests, },),).toBe(1,);
        expect(countOf({ action: 'DescribeInstanceTypes', requests, },),).toBe(1,);
        expect(countOf({ action: 'ListServiceQuotas', requests, },),).toBe(Object.keys(WORLD.regions[`us-east-1`]?.quotas ?? {},).length,);
        expect(countOf({ action: 'DescribeSpotPriceHistory', requests, },),).toBe(1,);
        expect(countOf({ action: 'GetProducts', requests, },),).toBe(3,);
        expect(priceTimes,).toHaveLength(3,);
        expect((priceTimes[1] ?? 0) - (priceTimes[0] ?? 0),).toBeGreaterThanOrEqual(900,);
      },
    },),
  ],
},);
