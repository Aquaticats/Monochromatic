/**
 Unit tests for the OVHcloud resource reads that answer with one body: one
 instance, one instance as OVHcloud sent it, and one image. Each refuses an answer
 that is not the body this backend reads, rather than passing a body of another
 shape on to a caller that would act on fields it does not hold.

 Every body here is a stand-in written by hand from OVHcloud's schema
 (`cloud.instance.Instance`, `cloud.image.Image`), never a recording, so nothing
 in this file claims what OVHcloud really answers.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getImage,
  getInstance,
} from '../../../dist/final/node/index.mjs';
import * as ovhResources from '../../../dist/final/node/index.mjs';
import {
  AUTH_TIME_PATH,
  cloudPath,
  errorFrom,
  imageAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  jsonAnswer,
  matching,
} from './fixture.ovh-api-stand-in.ts';

await describe({
  name: 'ovh resource reads',
  concurrency: 1,
  children: [
    //region One instance

    it({
      name: 'getInstance answers with the instance body the read carried',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(instanceAnswer({
          id: 'instance-1',
          status: 'BUILD',
        },),),);
        const instance = await getInstance({ instanceId: 'instance-1', },);
        expect(instance.status,).toBe('BUILD',);
      },
    },),
    it({
      name: 'getInstance refuses an answer whose body is not the instance this backend reads',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer({ message: 'Internal server error', },),);
        const error = await errorFrom({ run: () => getInstance({ instanceId: 'instance-1', },) },);
        /**
         What the refusal says, which has to name what came back instead.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain("the instance's body is an object whose keys are message",);
        expect(message,).toContain('not the instance this backend reads',);
      },
    },),
    it({
      name: 'getInstance refuses a list where one instance belongs',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([instanceAnswer({},),],),);
        const error = await errorFrom({ run: () => getInstance({ instanceId: 'instance-1', },) },);
        expect(caughtValueText(error,),).toContain("the instance's body is a list",);
      },
    },),

    it({
      name: 'readInstanceAnswer hands back the answer it was sent, with no image and an empty imageId',
      fn: async () => {
        await using _env = await installEnv();
        /**
         The answer as the stand-in sends it: no `image` key at all, and `imageId`
         the empty string, which is the state issue 6889 records.
         */
        const body = instanceAnswer({
          imageId: '',
          withImage: false,
        },);
        using standIn = installStandIn(() => jsonAnswer(body,),);
        /**
         The read under test, taken from the built entry by name here rather than
         by an import statement: a function the build did not export yet would
         otherwise stop this file loading instead of failing this claim.
         */
        const readInstanceAnswer = ovhResources.readInstanceAnswer;
        expect(typeof readInstanceAnswer,).toBe('function',);
        /**
         What the read handed back, before any narrowing.
         */
        const answer = await readInstanceAnswer({ instanceId: 'instance-1', },);
        expect(answer,).toEqual(body,);
        expect(answer,).toHaveProperty('imageId', '',);
        expect(answer,).not.toHaveProperty('image',);
        /**
         Requests the read made that are not the clock read, which every request
         may make once per process.
         */
        const requests = standIn.calls.filter(function notTheClock(call,) {
          return call.path !== AUTH_TIME_PATH;
        },);
        expect(requests,).toHaveLength(1,);
        expect(
          matching({
            calls: requests,
            method: 'GET',
            path: cloudPath('/instance/instance-1'),
          },),
        ).toHaveLength(1,);
      },
    },),

    //endregion One instance

    //region One image

    it({
      name: 'getImage answers with the image body the read carried',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer(imageAnswer({
          id: 'snapshot-1',
          status: 'queued',
        },),),);
        const image = await getImage({ imageId: 'snapshot-1', },);
        expect(image.status,).toBe('queued',);
      },
    },),
    it({
      name: 'getImage refuses an answer whose body is not the image this backend reads',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer({ message: 'Internal server error', },),);
        const error = await errorFrom({ run: () => getImage({ imageId: 'snapshot-1', },) },);
        /**
         What the refusal says, which has to name what came back instead.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain("the image's body is an object whose keys are message",);
        expect(message,).toContain('not the image this backend reads',);
      },
    },),
    it({
      name: 'getImage refuses an empty identifier before it asks anything',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => jsonAnswer([imageAnswer(),],),);
        const error = await errorFrom({ run: () => getImage({ imageId: '', },) },);
        /**
         What the refusal says: the identifier it was given and that nothing was sent.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('empty image identifier',);
        expect(message,).toContain('names no image',);
        expect(message,).toContain('sent no request',);
        expect(standIn.calls,).toHaveLength(0,);
      },
    },),

    //endregion One image
  ],
},);
