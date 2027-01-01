/**
 Tests for the `about.toml` and `Cargo.toml` readers.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  aboutTargets,
  acceptedLicenses,
  versionFromCargoToml,
} from '../dist/final/neutral/index.mjs';

await describe({
  name: acceptedLicenses.name,
  children: [
    it({
      name: 'reads only the accepted array, not the targets array',
      fn: async () => {
        /**
         Configuration with both arrays at the same indentation.
         */
        const about = 'targets = [\n  "x86_64-unknown-linux-gnu",\n]\n'
          + 'accepted = [\n  "MIT",\n  "LicenseRef-Slint-Royalty-free-2.0",\n]\n';
        expect(acceptedLicenses(about,),).toEqual([
          'MIT',
          'LicenseRef-Slint-Royalty-free-2.0',
        ],);
      },
    },),
    it({
      name: 'accepts spaces, tabs and a trailing comma',
      fn: async () => {
        /**
         Configuration with different whitespace around the accepted values.
         */
        const about = 'accepted = [\t"Apache-2.0" ,"MIT", ]\n';
        expect(acceptedLicenses(about,),).toEqual([
          'Apache-2.0',
          'MIT',
        ],);
      },
    },),
    it({
      name: 'fails when the accepted list is missing',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          acceptedLicenses('targets = ["x86_64-unknown-linux-gnu"]\n',);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('about.toml has no accepted list',);
      },
    },),
    it({
      name: 'fails when the accepted list is not closed',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          acceptedLicenses('accepted = ["MIT"\n',);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('about.toml accepted list is not closed',);
      },
    },),
    it({
      name: 'fails when the accepted list is empty',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          acceptedLicenses('accepted = [\n]\n',);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('about.toml accepted list is empty',);
      },
    },),
  ],
},);

await describe({
  name: aboutTargets.name,
  children: [
    it({
      name: 'reads the targets array',
      fn: async () => {
        /**
         Configuration with two target triples.
         */
        const about = 'targets = [\n  "x86_64-unknown-linux-gnu",\n  "aarch64-unknown-linux-gnu",\n]\n';
        expect(aboutTargets(about,),).toEqual([
          'x86_64-unknown-linux-gnu',
          'aarch64-unknown-linux-gnu',
        ],);
      },
    },),
  ],
},);

await describe({
  name: versionFromCargoToml.name,
  children: [
    it({
      name: 'reads the version in the package table',
      fn: async () => {
        /**
         Manifest with package metadata and another table before the version.
         */
        const manifest = '[package]\nname = "example"\nversion = "0.1.0"\n\n[dependencies]\nfoo = "1"\n';
        expect(versionFromCargoToml(manifest,),).toBe('0.1.0',);
      },
    },),
    it({
      name: 'fails when no package version exists',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          versionFromCargoToml('[workspace]\nversion = "1.0.0"\n',);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('No [package] version in Cargo.toml',);
      },
    },),
  ],
},);
