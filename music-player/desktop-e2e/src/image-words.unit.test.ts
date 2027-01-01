/**
 Tests for the text reduction shared by screenshot word checks.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { lettersOf, } from './image-words.ts';

await describe({
  name: lettersOf.name,
  children: [
    it({
      name: 'keeps letters and digits lowercase and drops punctuation and white space',
      fn: async ({ expect, }) => {
        expect(lettersOf('Reading the file…',),).toBe('readingthefile',);
        expect(lettersOf('A recording from the winter season, second half.wav',),).toBe('arecordingfromthewinterseasonsecondhalfwav',);
        expect(lettersOf('Track 02 — Live!',),).toBe('track02live',);
      },
    },),
    it({
      name: 'treats an empty text as empty',
      fn: async ({ expect, }) => {
        expect(lettersOf('',),).toBe('',);
      },
    },),
  ],
},);
