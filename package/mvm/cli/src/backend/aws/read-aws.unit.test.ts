/**
 How a read falls back to the `aws` program, and why a refusal of Amazon's does
 not.

 Everything runs through the built `mvm` against the local Amazon server and the
 stand-in `aws`; no account is asked anything.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  NO_ANSWER_OVERRIDE,
} from './fixture.aws-direct-server.ts';
import {
  CREDENTIAL_CALL,
  directCase,
} from './fixture.read-aws-case.ts';
import { it, } from '../../fixture.test-limits.ts';

await describe({
  name: 'how an Amazon read goes',
  concurrency: 1,
  children: [
    //region Falling back to the program

    it({
      name: 'a call the direct path does not know falls back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase();
        /**
         What `leftovers` answered.
         */
        const result = await testCase.mvm(['leftovers',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-security-groups in us-east-1 cannot go over HTTPS (the direct Amazon path does not know this call), so aws runs it',);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-images in us-east-1 cannot go over HTTPS (the direct Amazon path does not know this call), so aws runs it',);
        expect((await testCase.programs()).some(function isCall(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-security-groups');
        },),).toBe(true,);
        expect(testCase.server.requests.some(function isCall(request,) {
          return request.action === 'DescribeSecurityGroups';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'an answer the direct path cannot read falls back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function unreadable(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: 'not an XML answer',
                headers: { 'content-type': 'text/xml', },
              }
              : NO_ANSWER_OVERRIDE;
          },
        },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-regions in us-east-1 cannot go over HTTPS (aws ec2 describe-regions in us-east-1 printed something that is not XML), so aws runs it',);
        /**
         Programs started.
         */
        const programs = await testCase.programs();
        expect(programs,).toHaveLength(2,);
        expect(programs[0],).toEqual(CREDENTIAL_CALL,);
        expect(programs[1]?.slice(
          0,
          2,
        ),).toEqual(['ec2', 'describe-regions',],);
      },
    },),

    it({
      name: 'no keys from the direct way fall back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase({
          credentialsFailure: {
            said: 'some credential failure',
            status: 255,
          },
        },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-regions in us-east-1 cannot go over HTTPS (aws configure export-credentials exited 255: some credential failure',);
        /**
         Programs started.
         */
        const programs = await testCase.programs();
        expect(programs[0],).toEqual(CREDENTIAL_CALL,);
        expect(programs[1]?.slice(
          0,
          2,
        ),).toEqual(['ec2', 'describe-regions',],);
      },
    },),

    //endregion Falling back to the program

    //region A refusal is the answer

    it({
      name: 'a refusal of Amazon\'s is thrown as today and not asked again through aws',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function refused(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: '<?xml version="1.0" encoding="UTF-8"?><Response><Errors><Error><Code>InvalidGroup.Duplicate</Code><Message>already there</Message></Error></Errors></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 403,
              }
              : NO_ANSWER_OVERRIDE;
          },
        },);
        /**
         What `list` ended with.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('(InvalidGroup.Duplicate)',);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(await testCase.programs(),).toEqual([CREDENTIAL_CALL,],);
      },
    },),

    it({
      name: 'a sign-in that ended reads as today and is not asked again through aws',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function ended(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: '<?xml version="1.0" encoding="UTF-8"?><Response><Errors><Error><Code>InvalidClientTokenId</Code><Message>the token is no good</Message></Error></Errors></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 403,
              }
              : NO_ANSWER_OVERRIDE;
          },
        },);
        /**
         What `list` ended with.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('the AWS sign-in has ended: type `aws sso login --profile mvm`',);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(await testCase.programs(),).toEqual([CREDENTIAL_CALL,],);
      },
    },),

    //endregion A refusal is the answer
  ],
},);
