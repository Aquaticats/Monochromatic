/**
 Tests that installProcessState removes its throwaway home and restores HOME
 when the scope ends.

 @module
 */

import { existsSync, } from 'node:fs';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { installProcessState, } from '../dist/final/node/index.mjs';

//region Tests

await describe({
  name: installProcessState.name,
  children: [
    it({
      name: 'removes the throwaway home and restores HOME when the scope ends',
      fn: async () => {
        /**
         HOME before the scope, absent when unset.
         */
        const previousHome = process.env.HOME;
        /**
         Throwaway home created for the scope.
         */
        let home = '';
        {
          await using state = await installProcessState({ prefix: 'extension-verification-state-test-', },);
          const { home: createdHome, } = state;
          home = createdHome;
          expect(process.env.HOME,).toBe(home,);
          expect(existsSync(home,),).toBe(true,);
        }
        expect(process.env.HOME,).toBe(previousHome,);
        expect(existsSync(home,),).toBe(false,);
      },
    },),
  ],
},);

//endregion Tests
