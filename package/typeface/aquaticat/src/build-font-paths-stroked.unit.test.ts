/**
 Stroked path expansion refuses an open centreline.

 `offsetPolygon` closes the last vertex ring back to the first, so an open
 centreline that never returned to its start still got a spurious closing edge
 in the expanded outline. `addStrokedPath` now refuses that input by name.
 */
/* oxlint-disable test-import/require-eventual-artifact -- this package ships src/ (package.json `files`) and builds font binaries rather than a JS artifact, so the modules beside this test are the shipped ones; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */
/* oxlint-disable import/no-named-as-default-member -- opentype.js's UMD bundle defeats cjs-module-lexer's named-export detection under Node's CJS/ESM interop, so the default import's .Path member is the only one that resolves at runtime; see doc/troubleshooting/opentype-js-cjs-esm-interop.md */
import opentype from 'opentype.js';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { addStrokedPath, } from './build-font-paths-stroked.ts';
import { parseSvgPathD, } from './parse-svg.ts';

await describe({
  name: '',
  children: [
    describe({
      name: addStrokedPath.name,
      children: [
        it({
          name: 'throws when the stroked centreline is not closed',
          fn: async () => {
            /**
             OpenType path the expansion would write into.
             */
            const otPath = new opentype.Path();

            expect(function callExpand(): void {
              addStrokedPath({
                otPath,
                commands: parseSvgPathD('M0 0 L10 0 L10 10',),
                strokeWidth: 2,
                cellX: 0,
                xShift: 0,
              },);
            },).toThrow('not closed',);
            expect(otPath.toPathData(6,),).toBe('',);
          },
        },),

        it({
          name: 'traces outer and inner contours for a closed centreline',
          fn: async () => {
            /**
             Number of contours the expansion writes: one outer and one inner.
             */
            const contourCount = 2;
            /**
             OpenType path the expansion writes into.
             */
            const otPath = new opentype.Path();

            addStrokedPath({
              otPath,
              commands: parseSvgPathD('M0 0 L10 0 L10 10 L0 10 Z',),
              strokeWidth: 2,
              cellX: 0,
              xShift: 0,
            },);

            /**
             Serialized path data the expansion wrote.
             */
            const pathData = otPath.toPathData(6,);

            expect(pathData.split('M',).length - 1,).toBe(contourCount,);
          },
        },),
      ],
    },),
  ],
},);
