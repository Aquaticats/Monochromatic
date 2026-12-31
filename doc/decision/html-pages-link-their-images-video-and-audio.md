# HTML pages link their images, video and audio

## Status

Accepted.
The repository owner decided this on 2026-12-31:

> I made .html self-contained,
> even in repo,
> even with all the images.
>
> That was a mistake.
> Made under the assumption that browsers who load file:/// wouldn't load images just nearby.
>
> Fix them all.
> The new rule:
> Still self-contained,
> except multimedia.

## Decision

An HTML page keeps its styles,
scripts and fonts inside the file.
Its images,
video and audio are files beside it,
linked by relative path.

Two readings are **Written by Claude** and open to the owner's veto:

- An `<svg>` element written in the page is markup that the page's styles reach,
  so it stays in the page.
  A drawing shown through `<img>` is a file.
- An empty icon (`href="data:,"`) holds no picture,
  so it stays.

## Why

A browser loads an image next to a page opened through `file:///`,
so embedding bought nothing.
It cost a copy of every picture in each page that shows it,
again in every commit that rebuilds the page,
and as text that Git LFS does not take.

## What changed

The committed pages that embedded pictures went from 149 MB to under 1 MB together.
Nearly all of those pictures were already committed as files,
so most pages now name the file they had copied.
The rest were taken out of their pages into folders named after the page.

Each page was compared with its embedded form:
same markup,
and the same bytes behind every picture,
in the same places.
Committing then gave each new SVG file a final newline,
which draws nothing.
The exception is `package-deprecated/audit/oph-common-look-and-feel`,
whose screenshots were reduced copies;
it now shows the originals from its `screenshot/` folder.

A page with a `Content-Security-Policy` of `img-src data:` shows no linked picture.
Use `img-src 'self' file:`.

## What still embeds pictures

The two fixture pages in `package/ssg/aquati.cat/sweep/`.
One of them plants a broken picture as a data URL on purpose,
so that no file matching the Git LFS patterns enters the tree.

## Applications built as one page

Asked on 2026-12-31 whether the rule also covers two applications whose build output was one file,
the owner chose "Move the icon to files" for `package/wc/app`
and "Move the drawings to files" for `package-paused/webapp-edu/paper2vn`,
over the recommendation to leave both as they were.
Their builds now write the pictures beside the page,
so a page moved alone loses them.
