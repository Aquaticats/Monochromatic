/**
 The page of other people's sites worth a visit, written once per locale.

 Not a post (the owner, 2026-12-06: "It probably shouldn't be a post."): it has no
 MDX source, no dates and no tags, so it appears in no post grid, tag page or feed.
 Nor is it framed as a page of friends (the owner, the same day: "it probably
 shouldn't be framed as \"friends\"? Maybe just \"interesting sites\""), so its
 heading and intro are the label table's `interestingSitesTitle` and
 `interestingSitesIntro`. An entry is the site's own name, one line on what the site
 is, and the host the link leads to.

 Every locale lists {@link INTERESTING_SITES} in the same order. The page lives at
 `/<lang>/<INTERESTING_SITES_PAGE_NAME>`, beside the posts, so a post with that
 name would be written over it; {@link refusePostNamedLikeTheSitesPage} stops such
 a build.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  i18n,
  locales,
  type Locale,
} from '../i18n/index.ts';

import {
  html as siteLinkListHtml,
  type LinkedSite,
} from '../component/site-link-list.ts';
import { INTERESTING_SITES_PAGE_NAME, } from '../lib/interesting-sites-page-name.ts';
import { pageLayout, } from '../template/layout.ts';

//region The sites

/**
 One site the page lists, with its line in every locale.
 */
export type InterestingSite = {
  /**
   Address the entry links to, as the site itself serves it.
   */
  readonly url: string;
  /**
   The site's own name, as its main heading writes it.
   */
  readonly name: string;
  /**
   Language tag of {@link InterestingSite.name}, from the site's own `<html lang>`.
   */
  readonly nameLang: string;
  /**
   One line on what the site is, per locale, drawn only from what the site says of
   itself (the owner, 2026-12-06, chose "Add the drafted lines" over name and host
   only, knowing a degree or an affiliation in a line can go out of date).
   */
  readonly descriptions: Readonly<Record<Locale, string>>;
};

/**
 The sites the page lists, in the order the owner gave them on 2026-12-06.

 Each name and language tag is read from the site itself: the name from its main
 heading, the language from its `<html lang>`. Each line was put to the owner in full,
 in all three languages, before it was written here.
 */
export const INTERESTING_SITES: readonly InterestingSite[] = [
  {
    url: 'https://kit0444.github.io/',
    name: '草莓奶油软糖',
    nameLang: 'zh-CN',
    descriptions: {
      en: "Kit0444's homepage, for passing the time and posting stray thoughts. In Chinese.",
      ca: "La pàgina personal de Kit0444, per passar l'estona i publicar pensaments solts. En xinès.",
      zh: 'Kit0444 的主页，用来消磨时间、发自己的瞎想。',
    },
  },
  {
    url: 'https://cathy-cai.page/',
    name: 'Zhizhen Cai',
    nameLang: 'en',
    descriptions: {
      en: 'Zhizhen (Cathy) Cai, a computer science PhD student at UIUC working on system verification.',
      ca: 'Zhizhen (Cathy) Cai, estudiant de doctorat en informàtica a la UIUC que treballa en verificació de sistemes.',
      zh: 'Zhizhen (Cathy) Cai，UIUC 计算机科学博士生，研究系统验证。',
    },
  },
];

//endregion The sites

//region The refusal

/**
 Raised when a post carries the name the sites page is written under.

 The build writes both to `<lang>/<name>.html`, so whichever is written second
 would replace the other without a word.
 */
export class PostNamedLikeTheSitesPageError extends Error {
  /**
   The post name both would be written under.
   */
  readonly postName: string;

  /**
   Builds the error naming the post and the two ways out.

   @param postName - name of the post that collides with the page
   */
  constructor(postName: string,) {
    super(
      `A post is named "${postName}", the name the interesting-sites page is written under, so the build would write both to <lang>/${postName}.html and one would replace the other. Rename the post's MDX file in every language, or change INTERESTING_SITES_PAGE_NAME in src/page/interesting-sites.ts.`,
    );
    this.name = 'PostNamedLikeTheSitesPageError';
    this.postName = postName;
  }
}

/**
 Stops a build whose posts include one named like the sites page.

 @param postNames - every post name the build writes, across all languages

 @throws PostNamedLikeTheSitesPageError when one of them is {@link INTERESTING_SITES_PAGE_NAME}

 @example
 ```ts
 refusePostNamedLikeTheSitesPage(['about', 'mdx']); // returns
 refusePostNamedLikeTheSitesPage(['links']); // throws
 ```
 */
export function refusePostNamedLikeTheSitesPage(postNames: readonly string[],): void {
  if (postNames.includes(INTERESTING_SITES_PAGE_NAME,)) {
    throw new PostNamedLikeTheSitesPageError(INTERESTING_SITES_PAGE_NAME,);
  }
}

//endregion The refusal

//region The page

/**
 Generates the sites page for one locale.

 The language switcher links each locale's own copy, because every locale has one.

 @param lang - locale the page is written in

 @param canonicalUrl - full canonical URL for this page

 @returns complete HTML document for `<lang>/links.html`

 @example
 ```ts
 const html = interestingSitesPage({ lang: 'en', canonicalUrl: 'https://aquati.cat/en/links' });
 ```
 */
export function interestingSitesPage(
  {
    lang,
    canonicalUrl,
  }: {
    readonly lang: Locale;
    readonly canonicalUrl: string;
  },
): string {
  /**
   Heading of the page, and its title.
   */
  const title = i18n.label(
    lang,
    'interestingSitesTitle',
  );

  /**
   Line under the heading, and the page's meta description.
   */
  const intro = i18n.label(
    lang,
    'interestingSitesIntro',
  );

  /**
   Main element tree composed before the page layout wraps it with `<head>` and friends.
   */
  const content = h({
    tag: 'main',
    children: [
      h({
        tag: 'h1',
        text: title,
      },),
      h({
        tag: 'p',
        text: intro,
      },),
      h({
        tag: 'section',
        html: siteLinkListHtml(INTERESTING_SITES.map(function inThisLocale(site,): LinkedSite {
          return {
            url: site.url,
            name: site.name,
            nameLang: site.nameLang,
            description: site.descriptions[lang],
          };
        },),),
      },),
    ],
  },);

  return pageLayout({
    title,
    lang,
    content,
    description: intro,
    canonicalUrl,
    currentName: INTERESTING_SITES_PAGE_NAME,
    availableInLangs: locales,
  },);
}

//endregion The page
