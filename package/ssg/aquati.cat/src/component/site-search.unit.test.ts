/**
 Tests for the site-search component styles and markup.
 
 @module
 */

import { escapeHtml, } from '@monochromatic-dev/hyperscript-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  i18n,
  resetStyles,
  siteSearchHtml,
  siteSearchStyles,
  tokenStyles,
} from '../../dist/final/node/index.mjs';

/**
 Marker prefixing every emitted outline declaration.
 */
const OUTLINE_MARKER = 'outline-';

/**
 Fragments that spell a colour literal instead of referencing a token.
 */
const COLOUR_LITERALS = [
  'rgb(',
  'hsl(',
  '#',
] as const;

/**
 Stylesheet that declares the shared colour tokens.
 */
const TOKEN_STYLES = tokenStyles();

/**
 Stylesheet that declares the body's own typography.
 */
const RESET_STYLES = resetStyles();

/**
 Token name the dropdown shadow reads its colour from.
 */
const SHADOW_TOKEN = '--color-shadow';

/**
 Token name carrying the body typeface stack; form controls do not inherit
 `font-family` from the body, so the search input has to name it.
 */
const BODY_FONT_TOKEN = '--font-body';

/**
 Width below which the open field takes the whole header row, in rem. The
 component's own comment carries the measurement it rests on.
 */
const DOCK_BREAKPOINT_REM = 32;

/**
 Selector of the rule the phone-width dock emits.
 */
const DOCK_SELECTOR = 'site-search search:has(.search-input:focus)';

/**
 Stylesheet the component emits, read once for the structural assertions.
 */
const STYLES = siteSearchStyles();

/**
 Reads the declarations of one rule out of an emitted stylesheet.
 
 The rule's own body ends at its first closing brace; declared rules in this
 package hold no nested block a test reads through. A stylesheet that holds no
 such rule is a missing-behaviour defect, so it throws rather than returning a
 stand-in the caller could compare against.
 
 @param styles - emitted stylesheet
 
 @param selector - selector whose rule body is wanted
 
 @returns the text between the selector and its first closing brace
 */
function ruleBody({
  styles,
  selector,
}: {
  readonly styles: string;
  readonly selector: string;
},): string {
  const start = styles.indexOf(`${selector}{`,);
  if (start === (-1))
    throw new Error(`the emitted stylesheet holds no rule for ${selector}`,);

  const bodyStart = start + selector.length + 1;
  const bodyEnd = styles.indexOf('}', bodyStart,);
  if (bodyEnd === (-1))
    throw new Error(`the rule for ${selector} never closes`,);

  return styles.slice(
    bodyStart,
    bodyEnd,
  );
}

await describe({
  name: 'site-search styles',
  children: [
    it({
      name: 'leaves the focus ring to the site-wide :focus-visible rule',
      fn: async function leavesFocusRingToGlobalRule(): Promise<void> {
        /**
         Generated search stylesheet.
         */
        const styles = siteSearchStyles();

        expect(styles,).not.toContain(OUTLINE_MARKER,);
      },
    },),
    it({
      name: 'takes the dropdown shadow colour from a token',
      fn: async function takesShadowColourFromToken(): Promise<void> {
        /**
         Generated search stylesheet.
         */
        const styles = siteSearchStyles();

        expect(styles,).toContain(`var(${SHADOW_TOKEN})`,);
        expect(TOKEN_STYLES,).toContain(`${SHADOW_TOKEN}:`,);
      },
    },),
    it({
      name: 'spells no raw colour literal',
      fn: async function spellsNoRawColour(): Promise<void> {
        /**
         Generated search stylesheet.
         */
        const styles = siteSearchStyles();

        for (const literal of COLOUR_LITERALS)
          expect(styles,).not.toContain(literal,);
      },
    },),
  ],
},);

await describe({
  name: 'site-search body font',
  children: [
    it({
      name: 'declares the body stack as a token',
      fn: async function declaresToken(): Promise<void> {
        expect(TOKEN_STYLES,).toContain(`${BODY_FONT_TOKEN}:`,);
      },
    },),
    it({
      name: 'has the body rule read that token',
      fn: async function bodyReadsToken(): Promise<void> {
        expect(RESET_STYLES,).toContain(`font-family:var(${BODY_FONT_TOKEN})`,);
      },
    },),
    it({
      name: 'has the input read that token instead of a user-agent default',
      fn: async function inputReadsToken(): Promise<void> {
        /**
         Declarations of the input's own rule.
         */
        const body = ruleBody({
          styles: STYLES,
          selector: 'site-search .search-input',
        },);

        expect(body,).toContain(`font-family:var(${BODY_FONT_TOKEN})`,);
      },
    },),
  ],
},);

await describe({
  name: 'site-search phone-width dock',
  children: [
    it({
      name: 'docks the open field below the breakpoint',
      fn: async function docksBelowBreakpoint(): Promise<void> {
        expect(STYLES,).toContain(`@media (width < ${String(DOCK_BREAKPOINT_REM,)}rem){`,);
        expect(STYLES,).toContain(`${DOCK_SELECTOR}{`,);
      },
    },),
    it({
      name: 'spans the header row the header pads',
      fn: async function spansHeaderRow(): Promise<void> {
        /**
         Declarations of the dock rule.
         */
        const body = ruleBody({
          styles: STYLES,
          selector: DOCK_SELECTOR,
        },);

        expect(body,).toContain('position:absolute',);
        expect(body,).toContain('inset-inline-start:1rem',);
        expect(body,).toContain('inset-inline-end:1rem',);
      },
    },),
    it({
      name: 'fills the docked field to the dock',
      fn: async function fieldFillsDock(): Promise<void> {
        expect(STYLES,).toContain('& .search-input{inline-size:100%}',);
      },
    },),
    it({
      name: 'drops the dropdown width floor so the docked panel fits a phone',
      fn: async function dropsDropdownFloor(): Promise<void> {
        expect(
          STYLES,
        ).toContain(
          '& .search-results, & .search-status{inset-inline-start:0;min-inline-size:0}',
        );
      },
    },),
  ],
},);

await describe({
  name: 'site-search markup',
  children: [
    it({
      name: 'carries the no-results line in the visitor\'s language',
      fn: async function carriesNoResults(): Promise<void> {
        for (const lang of ['en', 'ca', 'zh'] as const) {
          /**
           The label this locale's page carries, as the markup escapes it.
           */
          const line = escapeHtml(i18n.label(
            lang,
            'searchNoResults',
          ),);
          expect(siteSearchHtml(lang,),).toContain(line,);
        }
      },
    },),
    it({
      name: 'carries the failure line in the visitor\'s language',
      fn: async function carriesFailure(): Promise<void> {
        for (const lang of ['en', 'ca', 'zh'] as const) {
          /**
           The label this locale's page carries, as the markup escapes it.
           */
          const line = escapeHtml(i18n.label(
            lang,
            'searchFailed',
          ),);
          expect(siteSearchHtml(lang,),).toContain(line,);
        }
      },
    },),
    it({
      name: 'renders the status element as a live region',
      fn: async function rendersLiveRegion(): Promise<void> {
        /**
         Markup for the English locale.
         */
        const markup = siteSearchHtml('en',);

        expect(markup,).toContain('<p class="search-status"',);
        expect(markup,).toContain('role="status"',);
      },
    },),
  ],
},);
