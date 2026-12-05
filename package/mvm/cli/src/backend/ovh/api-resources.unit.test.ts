/**
 Unit tests for the two OVHcloud resource reads that answer with one body: one
 instance and one image. Each refuses an answer that is not the body this backend
 reads, rather than passing a body of another shape on to a caller that would act
 on fields it does not hold.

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
import {
  errorFrom,
  imageAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  jsonAnswer,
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
