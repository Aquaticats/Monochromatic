/**
 Tests for the two orders the list of captures introduces its views in: each holds every view of its platform once, so a
 view added to the view list cannot lose its section of the list.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { ANDROID_VIEWS, } from './android/steps.ts';
import {
  ANDROID_VIEW_ORDER,
  DESKTOP_VIEW_ORDER,
} from './capture-list-views.ts';
import { VIEWS, } from './capture-plan.ts';

await describe({
  name: 'the view orders of the list of captures',
  children: [
    it({
      name: 'introduces every desktop view once',
      fn: async () => {
        expect([...DESKTOP_VIEW_ORDER,].toSorted(),).toEqual([...VIEWS,].toSorted(),);
      },
    },),
    it({
      name: 'introduces every Android view once',
      fn: async () => {
        expect([...ANDROID_VIEW_ORDER,].toSorted(),).toEqual([...ANDROID_VIEWS,].toSorted(),);
      },
    },),
  ],
},);
