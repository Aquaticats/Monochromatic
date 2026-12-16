/**
 Cell bounds refuse a cell that resolves no points, and filled contours honour the
 even-odd fill rule.

 An empty cell left `minX` at `+Infinity` and `maxX` at `-Infinity`, so glyph
 assembly produced an infinite advance width and a corrupt font. A same-winding hole
 authored with `fill-rule='evenodd'` stayed same-winding after tracing, so the
 nonzero OpenType fill rendered it solid.
 */
/* oxlint-disable test-import/require-eventual-artifact -- this package ships src/ (package.json `files`) and builds font binaries rather than a JS artifact, so the modules beside this test are the shipped ones; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */
/* oxlint-disable import/no-named-as-default-member -- opentype.js's UMD bundle defeats cjs-module-lexer's named-export detection under Node's CJS/ESM interop, so the default import's .Path member is the only one that resolves at runtime; see doc/troubleshooting/opentype-js-cjs-esm-interop.md */
import opentype from 'opentype.js';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  addFilledPath,
  computeLocalXBounds,
} from './build-font-paths.ts';
import { parseSvgPathD, } from './parse-svg.ts';

await describe({
  name: '',
  children: [
    describe({
      name: computeLocalXBounds.name,
      children: [
        it({
          name: 'measures the X bounds of a filled path',
          fn: async () => {
            expect(computeLocalXBounds({
              paths: [{
                d: 'M10 0 L110 0 L110 10 L10 10 Z',
                isStroked: false,
                strokeWidth: 0,
                fillRule: 'nonzero',
              },],
              cellX: 0,
            },),).toStrictEqual({
              minX: 10,
              maxX: 110,
            },);
          },
        },),

        it({
          name: 'throws when the cell has no paths to bound',
          fn: async () => {
            expect(function callBounds(): void {
              computeLocalXBounds({
                paths: [],
                cellX: 0,
              },);
            },).toThrow('no path points',);
          },
        },),

        it({
          name: 'throws when the cell paths resolve no points',
          fn: async () => {
            expect(function callBounds(): void {
              computeLocalXBounds({
                paths: [{
                  d: 'Z',
                  isStroked: false,
                  strokeWidth: 0,
                  fillRule: 'nonzero',
                },],
                cellX: 0,
              },);
            },).toThrow('no path points',);
          },
        },),
      ],
    },),

    describe({
      name: addFilledPath.name,
      children: [
        it({
          name: 'reverses the inner contour of a same-winding even-odd hole',
          fn: async () => {
            /**
             OpenType path the filled contours are written into.
             */
            const otPath = new opentype.Path();

            addFilledPath({
              otPath,
              commands: parseSvgPathD(
                'M0 0 L100 0 L100 100 L0 100 Z M25 25 L75 25 L75 75 L25 75 Z',
              ),
              cellX: 0,
              xShift: 0,
              fillRule: 'evenodd',
            },);

            expect(otPath.toPathData(6,),).toBe(
              'M0 750L100 750L100 650L0 650ZM25 725L25 675L75 675L75 725Z',
            );
          },
        },),

        it({
          name: 'keeps an even-odd hole already wound opposite its parent',
          fn: async () => {
            /**
             OpenType path the filled contours are written into.
             */
            const otPath = new opentype.Path();

            addFilledPath({
              otPath,
              commands: parseSvgPathD(
                'M0 0 L100 0 L100 100 L0 100 Z M25 25 L25 75 L75 75 L75 25 Z',
              ),
              cellX: 0,
              xShift: 0,
              fillRule: 'evenodd',
            },);

            expect(otPath.toPathData(6,),).toBe(
              'M0 750L100 750L100 650L0 650ZM25 725L25 675L75 675L75 725Z',
            );
          },
        },),

        it({
          name: 'alternates winding through a contour nested two levels deep',
          fn: async () => {
            /**
             OpenType path the filled contours are written into.
             */
            const otPath = new opentype.Path();

            addFilledPath({
              otPath,
              commands: parseSvgPathD(
                'M0 0 L100 0 L100 100 L0 100 Z M20 20 L80 20 L80 80 L20 80 Z M35 35 L65 35 L65 65 L35 65 Z',
              ),
              cellX: 0,
              xShift: 0,
              fillRule: 'evenodd',
            },);

            expect(otPath.toPathData(6,),).toBe(
              'M0 750L100 750L100 650L0 650ZM20 730L20 670L80 670L80 730ZM35 715L65 715L65 685L35 685Z',
            );
          },
        },),

        it({
          name: 'keeps disjoint even-odd contours in source order',
          fn: async () => {
            /**
             OpenType path the filled contours are written into.
             */
            const otPath = new opentype.Path();

            addFilledPath({
              otPath,
              commands: parseSvgPathD(
                'M0 0 L10 0 L10 10 L0 10 Z M20 0 L30 0 L30 10 L20 10 Z',
              ),
              cellX: 0,
              xShift: 0,
              fillRule: 'evenodd',
            },);

            expect(otPath.toPathData(6,),).toBe(
              'M0 750L10 750L10 740L0 740ZM20 750L30 750L30 740L20 740Z',
            );
          },
        },),

        it({
          name: 'keeps same-winding contours under the nonzero fill rule',
          fn: async () => {
            /**
             OpenType path the filled contours are written into.
             */
            const otPath = new opentype.Path();

            addFilledPath({
              otPath,
              commands: parseSvgPathD(
                'M0 0 L100 0 L100 100 L0 100 Z M25 25 L75 25 L75 75 L25 75 Z',
              ),
              cellX: 0,
              xShift: 0,
              fillRule: 'nonzero',
            },);

            expect(otPath.toPathData(6,),).toBe(
              'M0 750L100 750L100 650L0 650ZM25 725L75 725L75 675L25 675Z',
            );
          },
        },),
      ],
    },),
  ],
},);
