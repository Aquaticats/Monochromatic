// Regex-free scans over the text of a generated design review.
//
// The review builders in `package/music-player/design` validate their own output before it is committed. Every check
// here answers `package/config/oxlint`'s `no-restricted-syntax/no-regex`: that rule asks for an index scan, a parser or
// a string API instead of a pattern, and these functions are the index scans the validators share.
//
// Each scan walks its input once from left to right and keeps no backtracking state, so its cost is linear in the
// document length for any input.
//
// This module is `.mjs` rather than `.ts` because the package's fixture harnesses run copies of a builder from
// `node_modules/.monochromatic`, and Node refuses to strip types for any file under `node_modules`
// (`ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING`). A `.ts` sibling of a copied builder cannot load there.
// `doc/troubleshooting/node-type-stripping-under-node-modules.md` records the probe.

//region Constants

// Opens a double-quoted attribute value.
const ATTRIBUTE_VALUE_OPEN = '="';

// Attributes a review names an image in.
const IMAGE_ATTRIBUTES = [
  'src',
  'srcset'
];

// Ending of every PNG file name.
const PNG_FILE_SUFFIX = '.png';

// Fixed head every search-filename capture name starts with.
const SEARCH_FILENAME_CAPTURE_PREFIX = 'search-filename-';

// Fixed tail every search-filename capture name ends with.
const SEARCH_FILENAME_CAPTURE_SUFFIX = '.png';

// Source axes the filename study captured, each naming one side of its comparison.
const SEARCH_FILENAME_CAPTURE_SOURCES = [
  'comparison',
  'actual-player'
];

//endregion Constants

//region ASCII case folding

// Lower-cases one ASCII letter and leaves every other code unit alone.
//
// A Unicode `toLowerCase()` would fold code points the validators never wrote, and the `i` flag these scans replace
// only ever decided ASCII letters in the literals they matched.
function asciiLoweredCharacter({ character }) {
  if ((character >= 'A') && (character <= 'Z'))
    return String.fromCharCode((character.charCodeAt(0) + ('a'.charCodeAt(0) - 'A'.charCodeAt(0))));
  return character;
}

// Whether `needle` sits at `at` in `haystack` under the requested ASCII case folding.
export function matchesAtWithin({ haystack, needle, at, ignoreAsciiCase }) {
  if ((at < 0) || ((at + needle.length) > haystack.length))
    return false;
  for (let offset = 0; offset < needle.length; offset += 1) {
    const haystackCharacter = haystack.charAt(at + offset);
    const needleCharacter = needle.charAt(offset);
    if (needleCharacter === haystackCharacter)
      continue;
    if (!ignoreAsciiCase)
      return false;
    if (asciiLoweredCharacter({ character: haystackCharacter })
      !== asciiLoweredCharacter({ character: needleCharacter }))
      return false;
  }
  return true;
}

// First position in `[from, to - needle.length]` where `needle` occurs, or -1 when it occurs nowhere in that range.
export function findWithin({ haystack, needle, from, to, ignoreAsciiCase }) {
  for (let at = from; (at + needle.length) <= to; at += 1) {
    if (matchesAtWithin({
      haystack,
      needle,
      at,
      ignoreAsciiCase
    }))
      return at;
  }
  return -1;
}

// Whether the document holds any of `candidates`.
//
// The pattern an alternation of literals wrote becomes a list of those literals: one left-to-right pass per candidate
// over the same text, which is the order the alternation tried them in and keeps the cost linear.
export function containsAnyLiteral({ text, candidates, ignoreAsciiCase }) {
  for (const candidate of candidates) {
    if (candidate.length === 0)
      return true;
    if (findWithin({
      haystack: text,
      needle: candidate,
      from: 0,
      to: text.length,
      ignoreAsciiCase
    })
    !== -1)
      return true;
  }
  return false;
}

//endregion ASCII case folding

//region Image references

// Whether the attribute whose `="` starts at `at` is named `name`: the name ends there and whitespace starts it, so
// `data-src` is not `src`.
function isAttributeNamed({ text, at, name }) {
  const nameAt = at - name.length;
  return (nameAt > 0)
    && text.startsWith(
      name,
      nameAt
    )
    && (text.charAt(nameAt - 1)
      .trim()
      === '');
}

// Every PNG a document names in a double-quoted `src` or `srcset`, in document order.
//
// A review names its captures relative to itself and never carries their bytes, so what a reader sees is the named
// file. Each `="` is visited once and the search resumes past its closing quote, so the cost is linear.
export function findPngReferences({ text }) {
  const references = [];
  for (let at = text.indexOf(ATTRIBUTE_VALUE_OPEN); at !== (-1);) {
    const valueStart = at + ATTRIBUTE_VALUE_OPEN.length;
    const valueEnd = text.indexOf(
      '"',
      valueStart
    );
    if (valueEnd === (-1))
      break;
    const value = text.slice(
      valueStart,
      valueEnd
    );
    if (value.endsWith(PNG_FILE_SUFFIX) && IMAGE_ATTRIBUTES.some(name => isAttributeNamed({
      text,
      at,
      name
    })))
      references.push(value);
    at = text.indexOf(
      ATTRIBUTE_VALUE_OPEN,
      valueEnd + 1
    );
  }
  return references;
}

//endregion Image references

//region Capture names

// Whether one UTF-16 code unit can appear in the slug of a search-filename capture name.
//
// The slug class is `[a-z0-9-]`: lowercase ASCII letters, digits and the hyphen the study uses between a panel and its
// scene.
function isSearchFilenameSlugCharacter({ character }) {
  if ((character >= 'a') && (character <= 'z'))
    return true;
  if ((character >= '0') && (character <= '9'))
    return true;
  return character === '-';
}

// Whether `text` is a non-empty slug whose every code unit the caller's predicate accepts.
//
// Both capture-name grammars end in a `+` character class, so an empty run and one stray code unit are the same
// rejection: the pattern needed at least one character and nothing outside the class.
function isNonEmptyNamedSlug({
  text,
  isSlugCharacter
}) {
  if (text.length === 0)
    return false;
  for (let index = 0; index < text.length; index += 1) {
    if (!isSlugCharacter({ character: text.charAt(index) }))
      return false;
  }
  return true;
}

// Whether a name is one the filename review may show.
//
// The regular expression this replaced, `/^search-filename-(?:comparison|actual-player)-[a-z0-9-]+\.png$/`, accepted
// one of two fixed source axes, then a non-empty slug from `[a-z0-9-]`, then the `.png` suffix, anchored at both ends.
// The suffix is stripped before the slug is read, so a dot inside the slug cannot pass as the suffix; both axes are
// tried, which is how the alternation committed when the first axis left no valid slug.
export function isSearchFilenameCaptureName({ name }) {
  if (!name.startsWith(SEARCH_FILENAME_CAPTURE_PREFIX))
    return false;
  if (!name.endsWith(SEARCH_FILENAME_CAPTURE_SUFFIX))
    return false;
  // Name text between the fixed prefix and the `.png` suffix, which holds the axis and the slug.
  const body = name.slice(
    SEARCH_FILENAME_CAPTURE_PREFIX.length,
    name.length - SEARCH_FILENAME_CAPTURE_SUFFIX.length
  );
  for (const source of SEARCH_FILENAME_CAPTURE_SOURCES) {
    if (!body.startsWith(`${source}-`))
      continue;
    if (isNonEmptyNamedSlug({
      text: body.slice(source.length + 1),
      isSlugCharacter: isSearchFilenameSlugCharacter
    }))
      return true;
  }
  return false;
}

//endregion Capture names
