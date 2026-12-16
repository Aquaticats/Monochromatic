/**
 The master glyph strip parser reads one attribute by name and one glyph per cell.

 Attribute lookup locates a value by the attribute's name boundary. A raw
 substring search for `name=<quote>` also matches an attribute whose name merely
 ends with the sought one, and a `name=<quote>` sequence inside another
 attribute's value, so a path carrying `id` or `data-d` returned the wrong `d`
 and silently distorted glyph geometry.
 */
/* oxlint-disable test-import/require-eventual-artifact -- this package ships src/ (package.json `files`) and builds font binaries rather than a JS artifact, so the modules beside this test are the shipped ones; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  parseSvg,
  parseSvgPathD,
} from './parse-svg.ts';

//region Fixtures

/**
 Wraps element markup in the root element the parser ignores.
 
 @param elements - Self-closing `<rect>` and `<path>` markup
 
 @returns SVG document text
 */
function svgDocument({ elements, }: { readonly elements: string; },): string {
  return `<svg width='12860' height='1000'>${elements}</svg>`;
}

/**
 One cell rect at the given strip offset.
 
 @param xOffset - Horizontal offset of the cell, or an empty string for the first cell
 
 @returns Self-closing `<rect>` markup
 */
function cellRect({ xOffset, }: { readonly xOffset: string; },): string {
  const transform = xOffset === ''
    ? ''
    : ` transform='translate(${xOffset})'`;
  return `<rect width='605' height='1000'${transform} fill='white' />`;
}

/**
 SVG path command letters outside the M, L, H, V, Z set the parser supports.
 */
const UNSUPPORTED_PATH_COMMAND_LETTERS = [
  'm',
  'l',
  'h',
  'v',
  'z',
  'C',
  'S',
  'Q',
  'T',
  'A',
] as const;

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: parseSvg.name,
      children: [
        //region Attribute lookup

        it({
          name: 'reads the path data of a path whose attributes come before d',
          fn: async () => {
            /**
             Path data the element declares.
             */
            const d = 'M0 0 L10 0 L10 10Z';
            /**
             Parsed cells for one element declaring id before d.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path id='glyph-a' d='${d}' fill='black' />`,
            },),);

            expect(cell?.paths[0]?.d,).toBe(d,);
          },
        },),

        it({
          name: 'ignores an attribute whose name ends with the sought name',
          fn: async () => {
            /**
             Path data the element declares after the decoy attribute.
             */
            const d = 'M0 0 L20 0 L20 20Z';
            /**
             Parsed cells for one element declaring data-d before d.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path data-d='M99 99' d='${d}' fill='black' />`,
            },),);

            expect(cell?.paths[0]?.d,).toBe(d,);
          },
        },),

        it({
          name: 'ignores an attribute-shaped sequence inside another attribute value',
          fn: async () => {
            /**
             Path data the element declares after the decoy value.
             */
            const d = 'M0 0 L30 0 L30 30Z';
            /**
             Parsed cells for one element whose title mentions a d attribute.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path title="copied from d='M99 99'" d='${d}' fill='black' />`,
            },),);

            expect(cell?.paths[0]?.d,).toBe(d,);
          },
        },),

        it({
          name: 'reads a double-quoted attribute value',
          fn: async () => {
            /**
             Path data the element declares in double quotes.
             */
            const d = 'M0 0 L40 0 L40 40Z';
            /**
             Parsed cells for one element declaring d in double quotes.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path d="${d}" fill="black" />`,
            },),);

            expect(cell?.paths[0]?.d,).toBe(d,);
          },
        },),

        it({
          name: 'skips a path that declares no d attribute',
          fn: async () => {
            /**
             Parsed cells for one cell holding a d-less path.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path fill='black' />`,
            },),);

            expect(cell?.paths,).toStrictEqual([],);
          },
        },),

        //endregion Attribute lookup

        //region Fill rule

        it({
          name: 'reads an even-odd fill rule from a path',
          fn: async () => {
            /**
             Parsed cells for one path declaring the even-odd fill rule.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path d='M0 0 L10 0 L10 10Z' fill-rule='evenodd' fill='black' />`,
            },),);

            expect(cell?.paths[0]?.fillRule,).toBe('evenodd',);
          },
        },),

        it({
          name: 'defaults the fill rule to nonzero when the path declares none',
          fn: async () => {
            /**
             Parsed cells for one path with no fill-rule attribute.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path d='M0 0 L10 0 L10 10Z' fill='black' />`,
            },),);

            expect(cell?.paths[0]?.fillRule,).toBe('nonzero',);
          },
        },),

        //endregion Fill rule

        //region Cells

        it({
          name: 'reads the strip offset from the cell transform',
          fn: async () => {
            /**
             Strip offset the rect declares.
             */
            const xOffset = 645;
            /**
             Parsed cells for a strip holding one cell at that offset.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: cellRect({ xOffset: String(xOffset,), },),
            },),);

            expect(cell?.xOffset,).toBe(xOffset,);
          },
        },),

        it({
          name: 'gives the first cell offset zero when its rect carries no transform',
          fn: async () => {
            /**
             Parsed cells for a strip whose only rect has no transform.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: cellRect({ xOffset: '', },),
            },),);

            expect(cell?.xOffset,).toBe(0,);
          },
        },),

        //endregion Cells

        //region Transforms

        it({
          name: 'reads a fractional strip offset from the transform',
          fn: async () => {
            /**
             Parsed cells for one cell whose rect translates by a fraction of a unit.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(645.5)' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(645.5,);
          },
        },),

        it({
          name: 'reads a negative strip offset from the transform',
          fn: async () => {
            /**
             Negative strip offset the rect declares.
             */
            const xOffset = -5;
            /**
             Parsed cells for one cell translated to the left of the origin.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(${xOffset})' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(xOffset,);
          },
        },),

        it({
          name: 'reads the X offset of a two-argument translate',
          fn: async () => {
            /**
             Horizontal strip offset the two-argument transform declares.
             */
            const xOffset = 10;
            /**
             Parsed cells for one cell whose transform also translates vertically.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(${xOffset} 20)' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(xOffset,);
          },
        },),

        it({
          name: 'reads the offset when whitespace surrounds the translate argument',
          fn: async () => {
            /**
             Strip offset the padded transform declares.
             */
            const xOffset = 10;
            /**
             Parsed cells for one cell whose translate has spaces inside its parentheses.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate( ${xOffset} )' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(xOffset,);
          },
        },),

        it({
          name: 'reads the offset of a canonical transform that follows a malformed one',
          fn: async () => {
            /**
             Strip offset the canonical transform declares, after one the parser must skip.
             */
            const xOffset = 12;
            /**
             Parsed cells for one cell whose transform opens with an unparsable candidate.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(x) translate(${xOffset})' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(xOffset,);
          },
        },),

        it({
          name: 'falls back to offset zero without a canonical translate',
          fn: async () => {
            /**
             Parsed cells for one cell whose transform holds a second point rather than a closing parenthesis.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(645.5.5)' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(0,);
          },
        },),

        it({
          name: 'reads a leading-point strip offset from the transform',
          fn: async () => {
            /**
             Parsed cells for one cell whose transform writes the fraction without an integer digit.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `<rect width='605' height='1000' transform='translate(.5)' fill='white' />`,
            },),);

            expect(cell?.xOffset,).toBe(0.5,);
          },
        },),

        //endregion Transforms

        //region Stroke detection

        it({
          name: 'marks a path stroked when it has a stroke and no fill',
          fn: async () => {
            /**
             Stroke width the element declares.
             */
            const strokeWidth = 80;
            /**
             Parsed cells for one stroked hexagon.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path d='M0 0 L10 0Z' stroke='black' stroke-width='${strokeWidth}' />`,
            },),);

            expect(cell?.paths[0]?.isStroked,).toBe(true,);
            expect(cell?.paths[0]?.strokeWidth,).toBe(strokeWidth,);
          },
        },),

        it({
          name: 'marks a path filled when it declares both fill and stroke',
          fn: async () => {
            /**
             Parsed cells for one filled path that also declares a stroke.
             */
            const [cell,] = parseSvg(svgDocument({
              elements: `${cellRect({ xOffset: '', },)}<path d='M0 0 L10 0Z' fill='black' stroke='black' stroke-width='80' />`,
            },),);

            expect(cell?.paths[0]?.isStroked,).toBe(false,);
            expect(cell?.paths[0]?.strokeWidth,).toBe(0,);
          },
        },),

        //endregion Stroke detection

        //region Element boundaries

        it({
          name: 'needs whitespace between the element name and its attributes',
          fn: async () => {
            /**
             Parsed cells for a rect whose name runs straight into its attributes, beside one real cell.
             */
            const cells = parseSvg(svgDocument({
              elements: `<rectwidth='605' height='1000' fill='white' />${cellRect({ xOffset: '', },)}`,
            },),);

            expect(cells.length,).toBe(1,);
          },
        },),

        it({
          name: 'reads no cell from an element whose attribute value holds a closing angle bracket',
          fn: async () => {
            /**
             Parsed cells for one rect whose title holds the `>` the terminator search must not cross.
             */
            const cells = parseSvg(svgDocument({
              elements: `<rect title='a>b' width='605' height='1000' fill='white' />`,
            },),);

            expect(cells,).toStrictEqual([],);
          },
        },),

        it({
          name: 'reads a cell whose attributes start on the following line',
          fn: async () => {
            /**
             Parsed cells for a rect the export wrapped across three lines.
             */
            const cells = parseSvg(svgDocument({
              elements: `<rect\n  width='605' height='1000'\n  fill='white' />`,
            },),);

            expect(cells.length,).toBe(1,);
          },
        },),

        it({
          name: 'reads no cell from an export truncated before any element terminates',
          fn: async () => {
            /**
             Opener repeated the way a truncated Figma export ends, with no `>` anywhere after it.
             */
            const truncated = '<rect '.repeat(2_000,);

            expect(parseSvg(truncated,),).toStrictEqual([],);
          },
        },),

        //endregion Element boundaries

        //region Unexpected input

        it({
          name: 'throws when a path arrives before the first cell rect',
          fn: async () => {
            expect(function callParse(): void {
              parseSvg(svgDocument({
                elements: `<path d='M0 0 L10 0' fill='black' />${cellRect({ xOffset: '', },)}`,
              },),);
            },).toThrow('before the first cell rect',);
          },
        },),

        //endregion Unexpected input
      ],
    },),

    describe({
      name: parseSvgPathD.name,
      children: [
        it({
          name: 'tokenizes move, line, and close commands in path order',
          fn: async () => {
            expect(parseSvgPathD('M0 0 L10 10 Z',),).toStrictEqual([
              {
                type: 'M',
                x: 0,
                y: 0,
              },
              {
                type: 'L',
                x: 10,
                y: 10,
              },
              { type: 'Z', },
            ],);
          },
        },),

        it({
          name: 'expands extra coordinate pairs after M into line commands',
          fn: async () => {
            expect(parseSvgPathD('M10 10 20 20 30 30',),).toStrictEqual([
              {
                type: 'M',
                x: 10,
                y: 10,
              },
              {
                type: 'L',
                x: 20,
                y: 20,
              },
              {
                type: 'L',
                x: 30,
                y: 30,
              },
            ],);
          },
        },),

        it({
          name: 'keeps horizontal and vertical commands as single-axis commands',
          fn: async () => {
            expect(parseSvgPathD('M10 20 H30 V40',),).toStrictEqual([
              {
                type: 'M',
                x: 10,
                y: 20,
              },
              {
                type: 'H',
                x: 30,
              },
              {
                type: 'V',
                y: 40,
              },
            ],);
          },
        },),

        it({
          name: 'tokenizes commands written without separating spaces',
          fn: async () => {
            expect(parseSvgPathD('M0 0L10 0Z',),).toStrictEqual([
              {
                type: 'M',
                x: 0,
                y: 0,
              },
              {
                type: 'L',
                x: 10,
                y: 0,
              },
              { type: 'Z', },
            ],);
          },
        },),

        it({
          name: 'tokenizes negative and fractional coordinates',
          fn: async () => {
            expect(parseSvgPathD('M-5 2.5 L-10 -20.25',),).toStrictEqual([
              {
                type: 'M',
                x: -5,
                y: 2.5,
              },
              {
                type: 'L',
                x: -10,
                y: -20.25,
              },
            ],);
          },
        },),

        it({
          name: 'tokenizes leading-point, signed, and exponent SVG numbers',
          fn: async () => {
            expect(parseSvgPathD('M.5 -.5 L1e3 +2 L1E-1 3',),).toStrictEqual([
              {
                type: 'M',
                x: 0.5,
                y: -0.5,
              },
              {
                type: 'L',
                x: 1_000,
                y: 2,
              },
              {
                type: 'L',
                x: 0.1,
                y: 3,
              },
            ],);
          },
        },),

        it({
          name: 'throws when the path data ends after an X coordinate',
          fn: async () => {
            expect(function callTokenize(): void {
              parseSvgPathD('M10',);
            },).toThrow('Y coordinate',);
          },
        },),

        it({
          name: 'throws when a command letter sits where a Y coordinate belongs',
          fn: async () => {
            expect(function callTokenize(): void {
              parseSvgPathD('M10 Z',);
            },).toThrow('Y coordinate',);
          },
        },),
        it({
          name: 'reads a second point as a leading-point decimal',
          fn: async () => {
            expect(parseSvgPathD('M0 0 H1.5.5',),).toStrictEqual([
              {
                type: 'M',
                x: 0,
                y: 0,
              },
              {
                type: 'H',
                x: 1.5,
              },
              {
                type: 'H',
                x: 0.5,
              },
            ],);
          },
        },),

        it({
          name: 'skips a sign that no digit follows',
          fn: async () => {
            expect(parseSvgPathD('M0 0 H-',),).toStrictEqual([
              {
                type: 'M',
                x: 0,
                y: 0,
              },
            ],);
          },
        },),

        ...UNSUPPORTED_PATH_COMMAND_LETTERS.map(function mapUnsupported(letter,) {
          return it({
            name: `throws on unsupported command letter ${letter}`,
            fn: async () => {
              expect(function callTokenize(): void {
                parseSvgPathD(`M0 0 L10 10 ${letter}1 2`,);
              },).toThrow('unsupported command letter',);
            },
          },);
        },),

        it({
          name: 'throws on a curve command instead of consuming its numbers as the last command',
          fn: async () => {
            expect(function callTokenize(): void {
              parseSvgPathD('M0 0 C10 20 30 40 50 60',);
            },).toThrow('unsupported command letter C',);
          },
        },),
      ],
    },),

    describe({
      name: 'tokenizer loops',
      children: [
        it({
          name: 'drive no loop with RegExp.exec',
          fn: async () => {
            /**
             Source of the parser module holding both tokenizers.
             */
            const source = await readFile(
              join(
                import.meta.dirname,
                'parse-svg.ts',
              ),
              'utf8',
            );
            /**
             Number of `RegExp.prototype.exec` calls the module makes.
             
             Both tokenizers read tokens from their own cursor, so a call here
             means a loop is back on shared regex state.
             */
            const execCalls = source.split('.exec(',).length - 1;

            expect(execCalls,).toBe(0,);
          },
        },),
      ],
    },),
  ],
},);
