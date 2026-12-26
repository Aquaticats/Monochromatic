/**
 That `MVM_AWS_COMMAND` decides how every read goes in one place, and that the
 kept offers file keeps its form across the direct reads.

 Everything runs through the built `mvm` against the local Amazon server and the
 stand-in `aws`; no account is asked anything.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_OWN_PROFILE,
  keptOffersPath,
  readKeptOffers,
} from '../../../dist/final/node/index.mjs';
import {
  directCase,
} from './fixture.read-aws-case.ts';
import { it, } from '../../fixture.test-limits.ts';

await describe({
  name: 'how an Amazon read goes and keeps its files',
  concurrency: 1,
  children: [
    //region MVM_AWS_COMMAND

    it({
      name: 'with MVM_AWS_COMMAND set every read goes through that command and nothing is asked over HTTPS',
      fn: async () => {
        await using testCase = await directCase({ commandIsStandIn: true, },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(testCase.server.requests,).toEqual([],);
        /**
         Calls the command answered.
         */
        const calls = await testCase.programs();
        expect(calls.some(function isRegions(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-regions');
        },),).toBe(true,);
        expect(calls.some(function isInstances(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-instances');
        },),).toBe(true,);
        expect(calls.some(function isCredentials(args,) {
          return (args[0] === 'configure') && (args[1] === 'export-credentials');
        },),).toBe(false,);
      },
    },),

    //endregion MVM_AWS_COMMAND

    //region The kept files keep their form

    it({
      name: 'a kept file written before this change is read, and the file this change writes keeps the old form',
      fn: async () => {
        await using testCase = await directCase();
        /**
         Moment the kept answers name.
         */
        const readAt = new Date()
          .toISOString();
        /**
         Kept file in the shape and spelling written before this change.
         */
        const oldForm = {
          instanceTypes: {
            readAt,
            types: [{
              architectures: ['x86_64',],
              burstable: false,
              memoryGiB: 16,
              name: 'm7i.xlarge',
              usageClasses: ['on-demand', 'spot',],
              vcpus: 4,
              virtualization: ['hvm',],
            },],
          },
          onDemandPrices: {
            'us-east-1': {
              prices: [{ instanceType: 'm7i.xlarge', usdPerHour: 0.2016, },],
              readAt,
            },
          },
          quotas: {
            'us-east-1': {
              onDemand: 32,
              readAt,
              spot: 32,
            },
          },
          spotPrices: {
            'us-east-1': {
              asked: ['m7i.xlarge',],
              prices: [{
                instanceType: 'm7i.xlarge',
                since: '2026-12-25T05:00:00+00:00',
                usdPerHour: 0.08,
                zone: 'us-east-1a',
              },],
              readAt,
            },
          },
        };
        /**
         Path of the kept file.
         */
        const path = keptOffersPath({
          dir: testCase.dataDir,
          profile: AWS_OWN_PROFILE,
        },);
        await writeFile(
          path,
          JSON.stringify(oldForm,),
          'utf8',
        );
        /**
         What `sizes` answered from the old kept file.
         */
        const fromKept = await testCase.mvm(['sizes',],);
        expect(fromKept.exitCode,).toBe(0,);
        expect(fromKept.stdout,).toContain('m7i.xlarge',);
        expect(testCase.server.requests.map(function actionOf(request,) {
          return request.action;
        },),).toEqual(['DescribeRegions',],);
        // A kept spot price whose time used the direct XML spelling is read too.
        /**
         Old kept file with the other time spelling.
         */
        const otherSpelling = {
          ...oldForm,
          spotPrices: {
            'us-east-1': {
              asked: ['m7i.xlarge',],
              prices: [{
                instanceType: 'm7i.xlarge',
                since: '2026-12-25T05:00:00.000Z',
                usdPerHour: 0.08,
                zone: 'us-east-1a',
              },],
              readAt,
            },
          },
        };
        await writeFile(
          path,
          JSON.stringify(otherSpelling,),
          'utf8',
        );
        /**
         What the reader makes of the file holding the direct spelling.
         */
        const keptWithOtherSpelling = await readKeptOffers(path,);
        expect(keptWithOtherSpelling.spotPrices?.['us-east-1']?.prices[0]?.since,).toBe('2026-12-25T05:00:00.000Z',);
        // A cold listing writes the kept file in the form the old code reads.
        /**
         Fresh folder for cold kept files.
         */
        const coldDir = join(
          testCase.sandbox.home,
          'aws-cold-data',
        );
        await mkdir(
          coldDir,
          { recursive: true, },
        );
        /**
         What a cold `sizes` answered.
         */
        const cold = await testCase.mvm(
          ['sizes',],
          { MVM_AWS_DATA_DIR: coldDir, },
        );
        expect(cold.exitCode,).toBe(0,);
        /**
         Kept file the cold listing wrote.
         */
        const written = await readKeptOffers(keptOffersPath({
          dir: coldDir,
          profile: AWS_OWN_PROFILE,
        },),);
        expect(written.instanceTypes?.types[0]?.name,).toBe('m7i.xlarge',);
        expect(written.quotas?.['us-east-1']?.spot,).toBe(32,);
        expect(written.spotPrices?.['us-east-1']?.prices[0]?.since.endsWith('+00:00',),).toBe(true,);
        expect(written.onDemandPrices?.['us-east-1']?.prices[0]?.instanceType,).toBe('m7i.xlarge',);
      },
    },),

    //endregion The kept files keep their form
  ],
},);
