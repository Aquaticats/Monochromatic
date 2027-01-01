/**
 Date formatting template.

 Renders a `<time>` element with a human-readable date string
 and machine-readable `datetime` attribute, and the run a date line is made of:
 a date, and the word naming it, that never breaks between them.

 A date broke inside itself at 320px, reading `Updated: Jul` and then `15, 2026`
 (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D10). The
 break went between the month and the day, which are one value, so a date line is
 rendered as a single non-breaking run and the rule that makes it one lives beside
 the template that writes it.
 */
import {
  escapeHtml,
  hCss as $,
  hHtml as h,
} from '@monochromatic-dev/hyperscript-core/ts';

//region CSS

/**
 The rule that keeps a date and its label on one line.

 @returns CSS string for the date run

 @example
 ```ts
 const styles = css(); // '.date-run{white-space:nowrap}'
 ```
 */
export function css(): string {
  return $({
    rule: '.date-run',
    decls: { 'white-space': 'nowrap', },
  },);
}

//endregion CSS

//region HTML

/**
 Renders a date as a `<time>` element with locale-formatted text.

 @param date - date to render

 @param lang - language code for locale-appropriate formatting

 @returns HTML string for the `<time>` element

 @example
 ```ts
 prettyDate({ date: new Date('2022-07-01'), lang: 'en' })
 // '<time datetime="...">Jul 01, 2022</time>'
 ```
 */
export function prettyDate(
  {
    date,
    lang,
  }: {
    readonly date: Date;
    readonly lang: string;
  },
): string {
  /**
   Locale-formatted display text rendered inside the `<time>` element.
   */
  const formatted = date.toLocaleDateString(
    lang,
    {
      year: 'numeric',
      month: 'short',
      day: '2-digit',
    },
  );

  return h({
    tag: 'time',
    attrs: { datetime: date.toISOString(), },
    text: formatted,
  },);
}

/**
 Renders a date, and optionally the word naming it, as one non-breaking run.

 @param date - date to render

 @param lang - language code for locale-appropriate formatting

 @param label - word naming the date, such as `Updated`; omitted on a card, where
 the date stands on its own

 @returns HTML string for the `<span class="date-run">` element

 @example
 ```ts
 prettyDateRun({ date: new Date('2022-07-01'), lang: 'en', label: 'Published' })
 // '<span class="date-run">Published: <time datetime="...">Jul 01, 2022</time></span>'
 ```
 */
export function prettyDateRun(
  {
    date,
    lang,
    label,
  }: {
    readonly date: Date;
    readonly lang: string;
    readonly label?: string;
  },
): string {
  return h({
    tag: 'span',
    class: 'date-run',
    html: `${label === undefined ? '' : `${escapeHtml(label,)}: `}${
      prettyDate({
        date,
        lang,
      },)
    }`,
  },);
}

//endregion HTML
