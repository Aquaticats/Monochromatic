import {
  findPngReferences,
  isSearchFilenameCaptureName
} from './evidence-text-scan.mjs';

// The review validators read which captures a page shows out of their own committed HTML, so a scan that reports one
// reference too many, drops one, or cuts one short admits a page that shows the wrong evidence.

/** Cases of the reference scan: what the markup carries, and the references it holds in document order. */
const referenceCases = [
  // Positive control: the scan can see a reference at all before its silence is trusted.
  ['one image', '<img src="render/a.png">', ['render/a.png']],
  [
    'both schemes of a picture',
    '<picture><source media="(prefers-color-scheme: dark)" srcset="../render/a-dark.png"><img src="../render/a-light.png" width="480"></picture>',
    ['../render/a-dark.png', '../render/a-light.png']
  ],
  ['an attribute on its own line', '<img\n  src="a.png">', ['a.png']],
  ['a repeated image', '<img src="a.png"><img src="a.png">', ['a.png', 'a.png']],
  ['a name after another attribute', '<img alt="x" src="a.png">', ['a.png']],
  ['an attribute that only ends in src', '<button data-preview-src="a.png">', []],
  ['a link to an image', '<a href="a.png">', []],
  ['an image of another kind', '<img src="a.webp">', []],
  ['a PNG embedded in the page', '<img src="data:image/png;base64,AAEC">', []],
  ['a file name in the text', 'a.png', []],
  ['a value that never closes', '<img src="a.png', []],
  ['an attribute at the very start', 'src="a.png"', []],
  ['nothing at all', '', []],
];
for (const [name, text, expected] of referenceCases) {
  const actual = findPngReferences({ text });
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`findPngReferences returned ${JSON.stringify(actual)} for ${name}, expected ${JSON.stringify(expected)}.`);
  }
}

console.log(`Evidence text scan: ${referenceCases.length} readings of the images a page names hold.`);

function expectSearchFilenameCaptureName({
  name,
  accepted
}) {
  const actual = isSearchFilenameCaptureName({ name });
  if (actual !== accepted) {
    throw new Error(
      `isSearchFilenameCaptureName returned ${String(actual)} for ${JSON.stringify(name)},`
        + ` expected ${String(accepted)}.`
    );
  }
}

// The review throws when a manifest names a capture outside this rule, so the rule is what keeps the review to
// committed evidence under `questions/evidence/`. Positive control: both source axes are accepted before any
// rejection is trusted.
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-inner-dark-s100.png',
  accepted: true
});
expectSearchFilenameCaptureName({
  name: 'search-filename-actual-player-cover-light-s200.png',
  accepted: true
});
expectSearchFilenameCaptureName({
  name: 'search-filename-actual-player-a-b-c.png',
  accepted: true
});

// An empty slug, a case-folded slug, a dot, an underscore, a space, a traversal segment and the wrong suffix tail are
// all outside the rule.
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-A-s100.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-a.PNG',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-a.b.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-a_b.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-a b.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-../etc.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-a.png.png',
  accepted: false
});

// The rule is anchored at both ends and names one of two source axes, so a name carrying neither axis, or text before
// or after it, is outside the rule.
expectSearchFilenameCaptureName({
  name: 'search-filename-single-a.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'xsearch-filename-comparison-a.png',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-comparison-actual-player-a.png',
  accepted: true
});
expectSearchFilenameCaptureName({
  name: '',
  accepted: false
});
expectSearchFilenameCaptureName({
  name: 'search-filename-',
  accepted: false
});

console.log(
  'Evidence text scan: the filename capture-name rule keeps both source axes, a lowercase-digit slug and the anchored suffix.'
);
