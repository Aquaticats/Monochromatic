/**
 Display names for the tags a post carries.

 A tag is one slug across every locale: `/en/tag/design` and `/ca/tag/design` are
 the same page address, and a tag's slug is the only thing the address holds. What
 a visitor reads beside a card's date, and what the tag page's heading says, is
 this table's entry for the page's language (owner decision, 2026-12-02, round
 six: "Tags get Catalan and Chinese display names; their URLs stay as they are").

 The table is complete by test rather than by type: a tag is written in content,
 not in code, so the test walks the content directory and fails when a tag any
 post carries has no entry for any locale. A name missing at render time throws,
 so a build cannot publish the raw English slug that this table replaces.
 */
import type { Locale, } from './index.ts';

/**
 Raised when a tag has no display name in a locale.

 Thrown rather than falling back to the slug: the slug is exactly what the
 Catalan and Chinese pages used to show, so a fallback would publish the defect
 this table exists to fix.
 */
export class MissingTagNameError extends Error {
  /**
   Slug the lookup could not name.
   */
  readonly tag: string;
  /**
   Locale the lookup ran in.
   */
  readonly lang: Locale;

  /**
   Builds the error naming the slug and locale a reader has to add.

   @param tag - the slug the lookup could not name

   @param lang - the locale whose table lacks that slug
   */
  constructor(
    {
      tag,
      lang,
    }: {
      readonly tag: string;
      readonly lang: Locale;
    },
  ) {
    super(
      `No display name for tag "${tag}" in locale "${lang}". Add it to src/i18n/tag-names.ts beside this table's other tags.`,
    );
    this.name = 'MissingTagNameError';
    this.tag = tag;
    this.lang = lang;
  }
}

/**
 Display name of each tag in each locale.

 The English column repeats each slug: an English page's tag label has always been
 the slug, so the table shows the whole vocabulary in one place instead of leaving
 one locale's column implicit.
 */
export const TAG_NAMES: Record<Locale, Readonly<Record<string, string>>> = {
  en: {
    about: 'about',
    accessibility: 'accessibility',
    color: 'color',
    contact: 'contact',
    design: 'design',
    development: 'development',
    guide: 'guide',
    html: 'html',
    icon: 'icon',
    imitation: 'imitation',
    interactive: 'interactive',
    marketing: 'marketing',
    meta: 'meta',
    'open-source': 'open-source',
    pattern: 'pattern',
    philosophy: 'philosophy',
    photography: 'photography',
    portfolio: 'portfolio',
    resources: 'resources',
    story: 'story',
    team: 'team',
    todo: 'todo',
  },
  ca: {
    about: 'sobre',
    accessibility: 'accessibilitat',
    color: 'color',
    contact: 'contacte',
    design: 'disseny',
    development: 'desenvolupament',
    guide: 'guia',
    html: 'html',
    icon: 'icona',
    imitation: 'imitació',
    interactive: 'interactiu',
    marketing: 'màrqueting',
    meta: 'meta',
    'open-source': 'codi obert',
    pattern: 'patró',
    philosophy: 'filosofia',
    photography: 'fotografia',
    portfolio: 'portafoli',
    resources: 'recursos',
    story: 'història',
    team: 'equip',
    todo: 'pendents',
  },
  zh: {
    about: '关于',
    accessibility: '无障碍',
    color: '色彩',
    contact: '联系',
    design: '设计',
    development: '开发',
    guide: '指南',
    html: 'HTML',
    icon: '图标',
    imitation: '模仿',
    interactive: '交互',
    marketing: '营销',
    meta: '元',
    'open-source': '开源',
    pattern: '图案',
    philosophy: '哲学',
    photography: '摄影',
    portfolio: '作品集',
    resources: '资源',
    story: '故事',
    team: '团队',
    todo: '待办',
  },
};

/**
 Names one tag for a reader of one locale.

 @param tag - the tag's slug, as it appears in a post's frontmatter

 @param lang - the locale reading the name

 @returns display name the locale's readers recognise

 @throws MissingTagNameError when the locale's table has no name for the slug

 @example
 ```ts
 tagName({ lang: 'ca', tag: 'design' }); // 'disseny'
 ```
 */
export function tagName(
  {
    lang,
    tag,
  }: {
    readonly lang: Locale;
    readonly tag: string;
  },
): string {
  /**
   The locale's entry for this slug, or `undefined` when the table lacks it.
   */
  const name = TAG_NAMES[lang][tag];
  if (name === undefined) {
    throw new MissingTagNameError({
      tag,
      lang,
    },);
  }

  return name;
}
