/**
 Shadow DOM styles for the `<focus-dropdown>` web component.
 */
import {
  cssCalc,
  cssInt,
  cssPercent,
  cssRem,
  cssVar,
} from '@monochromatic-dev/hyperscript-core/ts';
import { $ as css, } from '../css.ts';
import { buttonOutlined, } from '../mixins-composed.ts';
import { focusOutline, } from '../mixins.ts';

/**
 Full percentage for width declarations.
 */
const FULL_PERCENT = 100;

/**
 Menu vertical padding in rem.
 */
const MENU_PADDING = 1 / 2
  / 2;

/**
 Option padding in rem.
 */
const OPTION_PADDING = 1 / 2;

/**
 Bold font weight marking the selected option alongside its checkmark.
 */
const FONT_WEIGHT_BOLD = 700;

/**
 Compiled CSS string for `<focus-dropdown>` Shadow DOM.
 */
export const FOCUS_DROPDOWN_STYLES: string = [
  css({
    rule: ':host',
    decls: {
      display: 'block',
      'inline-size': cssPercent(FULL_PERCENT,),
      position: 'relative',
    },
  },),
  css({
    rule: '.trigger',
    decls: {
      ...buttonOutlined(),
      'inline-size': cssPercent(FULL_PERCENT,),
      'text-align': 'start',
    },
    children: [
      css({
        rule: '&:focus-visible',
        decls: focusOutline(),
      },),
    ],
  },),
  css({
    rule: '.text',
    decls: {
      'flex-grow': 1,
      'text-align': 'start',
    },
  },),
  css({
    rule: '.divider',
    decls: {
      'inline-size': cssCalc(`${cssRem(1,)} / 16`,),
      'block-size': cssPercent(FULL_PERCENT,),
      'background-color': cssVar('fg-weaker',),
    },
  },),
  css({
    rule: '.menu',
    decls: {
      position: 'absolute',
      'inset-block-start': cssPercent(FULL_PERCENT,),
      'inset-inline-start': 0,
      'inline-size': cssPercent(FULL_PERCENT,),
      'border-width': cssCalc(`${cssRem(1,)} / 16`,),
      'border-style': 'solid',
      'border-color': cssVar('fg',),
      'background-color': cssVar('bg',),
      color: cssVar('fg',),
      'padding-block': cssRem(MENU_PADDING,),
      'padding-inline': 0,
      'margin-block': 0,
      'margin-inline': 0,
      'list-style-type': 'none',
      'z-index': cssInt(10,),
    },
    children: [
      css({
        rule: '&:not(:popover-open)',
        decls: { display: 'none', },
      },),
    ],
  },),
  css({
    rule: '.option',
    decls: {
      display: 'block',
      'inline-size': cssPercent(FULL_PERCENT,),
      'background-color': 'transparent',
      'border-style': 'none',
      'font-family': 'inherit',
      'font-size': 'inherit',
      'font-style': 'inherit',
      'font-weight': 'inherit',
      'line-height': 'inherit',
      color: 'inherit',
      'text-align': 'start',
      'padding-block': cssRem(OPTION_PADDING,),
      'padding-inline': cssRem(OPTION_PADDING,),
      cursor: 'pointer',
    },
    children: [
      css({
        rule: '&::before',
        decls: {
          content: '"\u2003"',
          display: 'inline-block',
          'inline-size': cssRem(1,),
        },
      },),
      css({
        rule: '&[aria-current="true"]',
        decls: { 'font-weight': FONT_WEIGHT_BOLD, },
      },),
      css({
        rule: '&[aria-current="true"]::before',
        decls: { content: '"\u2713"', },
      },),
      css({
        rule: '&:hover',
        decls: { 'background-color': cssVar('hover-bg',), },
      },),
      css({
        rule: '&:focus-visible',
        decls: focusOutline(),
      },),
    ],
  },),
]
  .join('',);
