/**
 Last part of the address of the page of other people's sites, `/<lang>/links`.

 Its own module because two sides need it and neither may import the other: the
 page (`src/page/interesting-sites.ts`) renders through the layout, and the layout's
 header (`src/component/site-header.ts`) links to the page.
 */

/**
 Last part of the page's address.

 A word that names the page's kind rather than its heading, so a reworded heading
 leaves every address that points here working (the owner, 2026-12-06, chose
 "/en/links" over "/en/interesting-sites").
 */
export const INTERESTING_SITES_PAGE_NAME = 'links';
