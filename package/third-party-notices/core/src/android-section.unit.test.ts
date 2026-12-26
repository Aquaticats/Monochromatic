/**
 Tests for the Android libraries notice section.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { renderAndroidLibrariesSection, } from '../dist/final/neutral/index.mjs';

/**
 License texts used by the Android section tests.
 */
const LICENSE_TEXTS = { 'Apache-2.0': 'Apache text', };

await describe({
  name: renderAndroidLibrariesSection.name,
  children: [
    it({
      name: 'groups artifacts by license and prints the NOTICE text',
      fn: async () => {
        /**
         Rendered Android section.
         */
        const text = renderAndroidLibrariesSection({
          artifacts: [
            { groupId: 'a', artifactId: 'one', version: '1.0.0', spdxLicenses: [{ identifier: 'Apache-2.0', },], },
            { groupId: 'b', artifactId: 'two', version: '2.0.0', spdxLicenses: [{ identifier: 'Apache-2.0', },], },
          ],
          noticesText: 'Notice text\r\n',
          licenseTexts: LICENSE_TEXTS,
        },);
        expect(text,).toContain('Android libraries (2 artifacts)',);
        expect(text,).toContain('Under Apache-2.0: 2 artifacts',);
        expect(text,).toContain('a:one:1.0.0',);
        expect(text,).toContain('b:two:2.0.0',);
        expect(text,).toContain('NOTICE files carried by the Android libraries',);
        expect(text,).toContain('Notice text',);
      },
    },),
    it({
      name: 'says when none of the libraries carries a NOTICE file',
      fn: async () => {
        /**
         Rendered Android section with empty NOTICE text.
         */
        const text = renderAndroidLibrariesSection({
          artifacts: [
            { groupId: 'a', artifactId: 'one', version: '1.0.0', spdxLicenses: [{ identifier: 'Apache-2.0', },], },
          ],
          noticesText: '',
          licenseTexts: LICENSE_TEXTS,
        },);
        expect(text,).toContain('None of the Android libraries carries a NOTICE file.',);
      },
    },),
    it({
      name: 'rejects an empty artifact list',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          renderAndroidLibrariesSection({
            artifacts: [],
            noticesText: '',
            licenseTexts: LICENSE_TEXTS,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('No Android library in artifacts.json',);
      },
    },),
    it({
      name: 'rejects a library without an SPDX license',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          renderAndroidLibrariesSection({
            artifacts: [{ groupId: 'a', artifactId: 'one', version: '1.0.0', unknownLicenses: ['custom',], },],
            noticesText: '',
            licenseTexts: LICENSE_TEXTS,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('has no SPDX license',);
      },
    },),
    it({
      name: 'rejects a license with no text in the table',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          renderAndroidLibrariesSection({
            artifacts: [{ groupId: 'a', artifactId: 'one', version: '1.0.0', spdxLicenses: [{ identifier: 'MIT', },], },],
            noticesText: '',
            licenseTexts: LICENSE_TEXTS,
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('No license text for the Android library license MIT',);
      },
    },),
  ],
},);
