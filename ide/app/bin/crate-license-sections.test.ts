/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the crate license section reader behind the `crate-licenses` bundle check.
// What: each expected value is what the multiline pattern the reader replaced returned for the same printed text.
// Why: the check compares each printed section with the crate list the build embedded and requires the text in full,
// so a missed section reports a license text that is printed, and a section read from another line would match the
// wrong crate list or the wrong text.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { crateLicenseSections } from './crate-license-sections.ts';

// The rule line --licenses prints after each section's text line.
const rule = '='.repeat(78);

// One section as --licenses prints it, up to the blank line before the license text.
const section = ({ heading, usedBy, textLine }: { heading: string; usedBy: string; textLine: string }): string =>
  `${heading  }\n${  usedBy  }\n${  textLine  }\n${  rule  }\n\n`;

void test('reads a printed section and each field it states', () => {
  const printed = section({
    heading: 'Rust crates under Apache License 2.0 (Apache-2.0): 2 crates',
    usedBy: 'Used by: sonic-number 0.1.3, sonic-rs 0.5.10',
    textLine: 'Text from the crate file sonic-number-0.1.3/licenses/LICENSE-sonic_cpp',
  });
  assert.deepEqual(crateLicenseSections(printed), [{
    whole: printed,
    name: 'Apache License 2.0',
    id: 'Apache-2.0',
    count: '2',
    usedBy: 'Used by: sonic-number 0.1.3, sonic-rs 0.5.10\n',
  }]);
});

void test('reads a singular crate count and a section whose text is the standard text', () => {
  const printed = section({
    heading: 'Rust crates under MIT License (MIT): 1 crate',
    usedBy: 'Used by: leaf 1.0.0',
    textLine: 'Text: the standard text of this license (no crate file was recognized)',
  });
  assert.equal(crateLicenseSections(printed)[0]?.count, '1');
});

void test('reads a crate list wrapped onto continuation lines', () => {
  const printed = section({
    heading: 'Rust crates under Apache License 2.0 (Apache-2.0): 3 crates',
    usedBy: 'Used by: sonic-number 0.1.3,\n         sonic-rs 0.5.10,\n         syn 2.0.87',
    textLine: 'Text from the crate file sonic-number-0.1.3/licenses/LICENSE',
  });
  assert.equal(crateLicenseSections(printed)[0]?.usedBy, 'Used by: sonic-number 0.1.3,\n         sonic-rs 0.5.10,\n         syn 2.0.87\n');
});

void test('reads every section in order and takes each name from its last opening parenthesis', () => {
  const first = section({
    heading: 'Rust crates under Something (v1) (MIT): 1 crate',
    usedBy: '         one 1.0.0',
    textLine: 'Text from the crate file one-1.0.0/LICENSE',
  });
  const second = section({
    heading: 'Rust crates under Apache License 2.0 (Apache-2.0): 0 crates',
    usedBy: 'Used by: none 0.0.0',
    textLine: 'Text from the crate file none-0.0.0/LICENSE',
  });
  const sections = crateLicenseSections(`header text\n${  first  }between\n${  second  }tail\n`);
  assert.deepEqual(sections.map(item => [item.name, item.id, item.count]), [
    ['Something (v1)', 'MIT', '1'],
    ['Apache License 2.0', 'Apache-2.0', '0'],
  ]);
  assert.equal(sections[0]?.whole, first);
  assert.equal(sections[1]?.whole, second);
  assert.equal(sections[0]?.usedBy, '         one 1.0.0\n');
});

void test('reads a section that starts after a carriage return, line separator or paragraph separator', () => {
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) {
    const printed = `preamble${  terminator  }${section({
      heading: 'Rust crates under MIT License (MIT): 1 crate',
      usedBy: 'Used by: leaf 1.0.0',
      textLine: 'Text from the crate file leaf-1.0.0/LICENSE',
    })}`;
    assert.equal(crateLicenseSections(printed).length, 1, JSON.stringify(terminator));
  }
});

void test('reads no section from a header that stands inside a line', () => {
  const printed = `x${  section({
    heading: 'Rust crates under MIT License (MIT): 1 crate',
    usedBy: 'Used by: leaf 1.0.0',
    textLine: 'Text from the crate file leaf-1.0.0/LICENSE',
  })}`;
  assert.deepEqual(crateLicenseSections(printed), []);
});

void test('reads no section whose text line, rule or blank line is missing or another shape', () => {
  const base = {
    heading: 'Rust crates under MIT License (MIT): 1 crate',
    usedBy: 'Used by: leaf 1.0.0',
    textLine: 'Text from the crate file leaf-1.0.0/LICENSE',
  };
  const printed = section(base);
  assert.deepEqual(crateLicenseSections(printed.replace(`${rule  }\n\n`, `${rule  }\n`)), []);
  assert.deepEqual(crateLicenseSections(printed.replace(`${rule  }\n\n`, `${'='.repeat(77)  }\n\n`)), []);
  assert.deepEqual(crateLicenseSections(printed.replace(`${rule  }\n\n`, `${'='.repeat(79)  }\n\n`)), []);
  assert.deepEqual(crateLicenseSections(printed.replace('Text from the crate file leaf-1.0.0/LICENSE', 'Text from the crate file ')), []);
  assert.deepEqual(crateLicenseSections(printed.replace('Used by: leaf 1.0.0', 'Used: leaf 1.0.0')), []);
  assert.deepEqual(crateLicenseSections(printed.replace('Used by: leaf 1.0.0', 'Used by: leaf 1.0.0\r')), []);
  assert.deepEqual(crateLicenseSections(printed.replace(': 1 crate', ': crates')), []);
  assert.deepEqual(crateLicenseSections(printed.replace(': 1 crate', ': 1 cratex')), []);
  assert.equal(crateLicenseSections(printed.replace(': 1 crate', ': 1 crates'))[0]?.count, '1');
  assert.equal(crateLicenseSections(printed.replace('MIT License (MIT):', 'MIT License (M IT):'))[0]?.id, 'M IT');
  assert.equal(crateLicenseSections(printed.replace('MIT License (MIT):', 'MIT (License (MIT):'))[0]?.name, 'MIT (License');
  assert.deepEqual(crateLicenseSections(printed.replace('MIT License (MIT):', 'MIT License (MIT:')), []);
});
/* oxlint-enable test-import/require-eventual-artifact */
