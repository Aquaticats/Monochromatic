# @monochromatic-dev/pnpm-override-shim-katex

Not published (`private: true`);
it exists only as a `link:` target inside this workspace.

Throwing shim for [`katex`](https://www.npmjs.com/package/katex).
Reading a member of its default export never throws;
its function members throw `KatexNotInstalledError` when called,
constructing `ParseError` throws it,
`KatexNotInstalledError` is the error class,
and nothing ever renders.

## Why katex is not installed

`pnpm-workspace.yaml` overrides `'micromark-extension-math>katex'`
because every katex release that `micromark-extension-math@3` accepts (`^0.16.0`)
is affected by GHSA-238p-pmpm-9mq7 (CVE-2026-103923),
and the fixed release `0.18.2` lies outside that range;
[the audit trail](../../../doc/troubleshooting/dependencies.md#katex-dropped-for-ghsa-238p-pmpm-9mq7-substituted-via-a-throwing-workspace-shim)
names it and why the latest `micromark-extension-math` still cannot reach it.
The workspace uses only the syntax extension through `remark-math`;
it never renders math to HTML with katex.

## Why an import must still resolve

`micromark-extension-math`'s `lib/html.js` runs `import katex from 'katex'` and reads `katex.renderToString`
when the module loads,
so dropping katex altogether (`'-'`) made every unbundled load of `remark-math` throw `ERR_MODULE_NOT_FOUND`.
[The audit trail](../../../doc/troubleshooting/dependencies.md#why-removal-was-not-enough)
has the full message and why built bundles were unaffected.

This shim stands in so the import resolves,
the way `package/pnpm-override/shim-node-domexception` does for its package.
Unlike that shim,
it cannot be API-identical,
because the real katex is what the advisory rules out:
reading a member is allowed,
and calling or constructing one throws.

## Members

- `render`,
  `renderToString`,
  `__parse`,
  `__renderToDomTree`,
  `__renderToHTMLTree`,
  `__setFontMetrics`,
  `__defineSymbol`,
  `__defineFunction`,
  `__defineMacro`:
  functions that throw `KatexNotInstalledError` when called.
- `ParseError`:
  a class whose constructor throws `KatexNotInstalledError`.
- `KatexNotInstalledError`:
  the error class;
  its `member` field names the katex member that was reached.
- `KatexOptions` (type only):
  an open interface,
  because `micromark-extension-math`'s `HtmlOptions` extends it
  and,
  once `katex` resolves to this package,
  TypeScript no longer falls back to `@types/katex`.

## Using real katex

Do not point the override at a real katex until a release outside the advisory range exists in a version
that `micromark-extension-math` accepts,
or until `mathHtml` is needed and the advisory is judged against that use.
The message of `KatexNotInstalledError` repeats the override name and the advisory so a failure explains itself.

See `doc/troubleshooting/dependencies.md` for the audit trail
and `doc/dependency-blocklist.md` for when to reach for a shim package versus a generic stub or removal.
