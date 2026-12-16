/**
 Client entry script for the Settings page.
 
 Same hydration pattern as inbox.ts: injectCSS → readPageData → build DOM into #app.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import { injectCSS, } from './lib/inject-css.ts';
import { readPageData, } from './lib/page-data.ts';
import { globalStyles, } from './styles.ts';
// oxlint-disable-next-line import/no-unassigned-import -- side-effect: register custom elements
import './component/side-drawer.ts';
// oxlint-disable-next-line import/no-unassigned-import -- side-effect: register custom elements
import './component/top-nav.ts';

/**
 Shape of the JSON blob embedded in the settings page by the server.
 */
type SettingsPageData = {
  message: string;
};

injectCSS(globalStyles,);

/**
 Deserialized page data carrying the unavailable message.
 */
const pageData = readPageData<SettingsPageData>();

/**
 Raw DOM element for the `#app` container.
 */
const appElement = document.querySelector<HTMLElement>('#app',);
if (!(appElement instanceof HTMLElement))
  throw new Error('Missing app element',);

/**
 Validated `#app` container element.
 */
const app = appElement;

//region Unavailable notice
app.append(
  h({
    tag: 'p',
    class: 'empty',
    text: pageData.message,
  },),
);
//endregion Unavailable notice
