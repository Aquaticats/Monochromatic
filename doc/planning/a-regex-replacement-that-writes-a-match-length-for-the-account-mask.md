# A regex replacement that writes a match length for the account mask

Status:
unapproved and non-final research,
written on 2026-12-21,
with nothing built.
The owner wants the Google Cloud account to read like `b*(x20)m`
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `What the prompt says for each shell, the clock and durations, and how the masked account reads`).
The question is whether a regular-expression engine can write that count
inside its replacement syntax,
without a callback in a host language.
Checked so far:
engine documentation and source for every engine the brief named,
plus several host wrappers,
and the installed Google Cloud CLI source and a scratch probe.
Open:
the owner's choice among the options at the end,
the edge forms for one- and two-character accounts,
the counting unit if a template token is added,
and whether the template token belongs in `before-enter` too.

## The short answer

No replacement template I read in the required engines has a token
that writes the length of a match or a capture group as decimal digits.
The Rust `regex` crate,
`fancy-regex`,
PCRE2,
Oniguruma,
Onigmo,
ICU,
Boost.Regex,
.NET,
ECMAScript,
Python `re` and `regex`,
RE2,
GNU sed,
and Vim all expose only literal text and captured text in their
replacement strings.
Perl's replacement is interpolated host code or `/e` code,
Vim's `\=` is a host expression,
GNU sed's `e` flag runs a shell command,
and the other engines offer a host callback that can compute a length.
Those routes write a count by executing host-language code,
not by a replacement-template token.
A chain in the current engine can do it with one rule per hidden length,
but it needs a rule list and hundreds of rules.
A single template token such as `${len:middle}` is the smallest
configuration-only change,
and it stays inside the linear-time Rust `regex` engine.

## Engines and what their replacement text can write

For each engine,
"found" means I read the named documentation or source section.
"Not found" means my search of that documentation or source did not find it;
it is not a claim that no unread feature exists.

### Rust `regex` crate (`Captures::expand`)

Docs:
[docs.rs `Captures::expand`](https://docs.rs/regex/latest/regex/struct.Captures.html#method.expand),
section `Format`;
[docs.rs `Regex::replace_all`](https://docs.rs/regex/latest/regex/struct.Regex.html#method.replace_all).

- The documented template syntax is `$ref` and `${ref}`,
  where `ref` is a capture group index or name,
  plus `$$` for a literal dollar sign.
  An unknown or unmatched reference expands to the empty string.
- The listed forms put captured text and literal text into the output.
  I found no token for a match or group length.
  The crate's own `replace_all` docs show a Rust closure
  that writes `caps[0].len().to_string()` in host Rust code,
  which is a callback,
  not template syntax.
- The current `async-prompt` template parser is a local equivalent
  (`package/async-prompt/cli/src/reading_the_configuration/filling_matched_text_into_a_rewrite.rs`,
  `parse_template`,
  `TemplatePart`,
  `expand_resolved_template`);
  it supports `$1`,
  `${name}`,
  `${1}` and `$$`,
  and has no length part.
  `CompiledRewrite::apply` in
  `package/async-prompt/cli/src/reading_the_configuration/configuration_ready_to_use.rs`
  walks `captures_iter` and expands its own template.
- Rust binding:
  this crate itself is the engine used by both programs.

### `fancy-regex`

Docs:
[docs.rs `fancy-regex` replace](https://docs.rs/fancy-regex/latest/fancy_regex/struct.Regex.html#method.replace),
section `Replacement string syntax`.

- The documented replacement string uses `$name` for a group index or name,
  `${name}` for the braced form,
  and `$$` for a literal dollar sign;
  unknown names expand to the empty string.
- The same method also accepts a `Replacer` closure that receives the
  `Captures` and returns a string.
  The listed template forms contain no length token;
  a closure is a host callback.
- Rust binding:
  the `fancy-regex` crate itself.

### PCRE2 (`pcre2_substitute`, with and without `PCRE2_SUBSTITUTE_EXTENDED`)

Docs:
[`pcre2api`](https://www.pcre.org/current/doc/html/pcre2api.html),
sections `PCRE2_SUBSTITUTE_EXTENDED`,
`Substitution callouts` and `Substitution case callouts`.

- Without `PCRE2_SUBSTITUTE_EXTENDED`,
  the replacement string recognizes `$`,
  and the listed forms are `$$`,
  `$n` or `${n}`,
  `$<name>`,
  `$0` or `$&`,
  `$`` (prefix), `$'` (suffix), `$_` (entire input),
  `$+` (highest-numbered matched group),
  and `$*MARK` or `${*MARK}`.
  I found no length token in that list.
- With `PCRE2_SUBSTITUTE_EXTENDED`,
  the docs add backslash escapes such as `\x{ddd}` and `\Q...\E`,
  `\g<n>`,
  case forcing (`\U`,
  `\L`,
  `\E`,
  `\u`,
  `\l`),
  and Bash-like conditional defaults `${n:-string}` and
  `${n:+string1:string2}`.
  The condition is whether group `n` is set or unset.
  The listed extended forms still contain no length token.
- `pcre2_set_substitute_callout` and
  `pcre2_set_substitute_case_callout` register C callbacks.
  The substitution callout runs after replacement processing and can
  accept or reject a substitution;
  the case callout transforms case.
  Neither makes a template token,
  and both are host callbacks.
- Rust binding:
  crates.io lists `pcre2` 0.2.11 (high-level wrapper)
  and `pcre2-sys` 0.2.10 (low-level C bindings).
  `pcre2`'s documented methods I read expose matching and captures;
  `pcre2-sys` exposes the C API and therefore `pcre2_substitute`.
  A Rust program can use PCRE2 through these crates,
  but the template still has no length token.

### Oniguruma

Docs:
[`doc/API`](https://github.com/kkos/oniguruma/blob/master/doc/API),
sections `onig_search`,
`onig_scan` and `onig_regset_replace`;
[`doc/RE`](https://github.com/kkos/oniguruma/blob/master/doc/RE).

- I found no text-substitution function in `doc/API`.
  `onig_scan` takes a host callback and calls it with each matching
  region;
  `onig_search` and `onig_match` return match regions.
  `onig_regset_replace` replaces a compiled pattern in a registry,
  not text in a subject.
- `doc/RE` documents pattern syntax (groups,
  backreferences,
  subexpression calls,
  `\K`,
  callouts and so on);
  I found no replacement template syntax there.
  A host layer defines replacement tokens.
- Rust binding:
  `onig` 6.5.3 (safe wrapper) and `onig_sys` (raw bindings) exist.
  `onig::Regex::replace` accepts either a replacement string or a
  `Replacer` closure,
  so host Rust code can compute a length.

### Onigmo

Docs:
[`doc/API`](https://github.com/k-takata/Onigmo/blob/master/doc/API),
section `onig_scan`;
[`doc/RE`](https://github.com/k-takata/Onigmo/blob/master/doc/RE).

- The Onigmo library API has matching,
  searching and scanning with a
  callback;
  I found no text-substitution function in `doc/API`.
  The `doc/RE` pattern document has no replacement template section.
- Ruby is the common host:
  [Ruby `String#gsub`](https://docs.ruby-lang.org/en/master/String.html#method-i-gsub),
  section `Substitution Methods`,
  documents replacement strings with `\&` or `\0` for the whole match,
  `\1` through `\9` (and `\n` for `$n`),
  `\k<name>`,
  `\'`,
  `` \` `` and `\+`,
  plus a block form that computes each replacement in Ruby.
  I found no length token in the replacement string list;
  the block is a host callback.
- Rust binding:
  `onigmo` 0.0.1 (wrapper of `onigmo-sys`) and `onigmo-sys` exist.
  The `onigmo` docs.rs pages I read had no rendered API text;
  I did not verify a replacement helper there.
  `magnus` and `rutie` embed Ruby,
  which is another route,
  but not a standalone Onigmo template binding.

### ICU

Docs:
[ICU User Guide, Regular Expressions](https://unicode-org.github.io/icu/userguide/strings/regexp.html),
section `Find and Replace`.

- Replacement text uses `$n` for capture group `n`,
  `${name}` for a named capture group,
  and `\` to quote the next character.
  The table lists no length token.
  `replaceFirst`,
  `replaceAll`,
  `appendReplacement` and `appendTail`
  are the named operations.
- Rust binding:
  I found no published Rust binding to ICU regex on crates.io.
  A crates.io API search for `uregex` returned no crates,
  and the `rust_icu` crate line I checked did not provide a regex crate.
  ICU4X searches returned no regex engine.
  This is recorded as not found,
  not as absent.

### Boost.Regex format strings

Docs:
[Boost.Regex `format_syntax.qbk`](https://github.com/boostorg/regex/blob/develop/doc/format_syntax.qbk),
section `Search and Replace Format String Syntax`,
and its included
[`format_perl_syntax.qbk`](https://github.com/boostorg/regex/blob/develop/doc/format_perl_syntax.qbk),
[`format_sed_syntax.qbk`](https://github.com/boostorg/regex/blob/develop/doc/format_sed_syntax.qbk),
[`format_boost_syntax.qbk`](https://github.com/boostorg/regex/blob/develop/doc/format_boost_syntax.qbk).

- The docs define sed,
  perl and Boost-extended format strings,
  plus a literal mode and formatter objects or expressions.
- Perl format strings include `$1`,
  `$&`,
  `` $` ``,
  `$'`,
  `$$`,
  `\1`,
  `\g<name>`,
  `$MATCH`,
  `${^MATCH}`,
  `${^PREMATCH}`,
  `${^POSTMATCH}`,
  `${n}`,
  case conversion escapes and character escapes.
  Sed format strings include `&`,
  `\1`,
  and escapes.
  Boost-extended format strings add conditional expressions
  `(?Ntrue:false)`.
  I found no length token in any of these listed format sequences.
- A formatter object or formatter expression is a C++ callable
  that computes replacement text and can compute a length.
- Rust binding:
  crates.io lists `boost_regex` 0.1.0,
  described as Boost.Regex packaged with Zanbil.
  Its docs.rs site showed no rendered API,
  and I did not find a safe Rust replacement API.
  Linking Boost.Regex through `cxx` or `cc` would be manual work.

### .NET `Regex.Replace` substitutions

Docs:
[.NET substitution](https://learn.microsoft.com/en-us/dotnet/standard/base-types/substitutions-in-regular-expressions),
section `Substitution Elements and Replacement Patterns`;
[`MatchEvaluator`](https://learn.microsoft.com/en-us/dotnet/api/system.text.regularexpressions.matchevaluator),
section `Remarks`.

- The documented substitution table is `$number`,
  `${name}`,
  `$$`,
  `$&`,
  `` $` ``,
  `$'`,
  `$+` and `$_`.
  The page says substitutions are the only special constructs recognized
  in a replacement pattern,
  and that regular-expression language elements are not supported there.
  I found no length substitution.
- `Regex.Replace(String, MatchEvaluator)` calls a host delegate for each
  match and uses its returned string;
  that is a host callback.
- Rust binding:
  I found no dedicated Rust binding to .NET `Regex`.
  Crates `rustclr` and `clroxide` host the CLR from Rust,
  which could call .NET code,
  but neither is a regex binding.
  This is recorded as not found.

### ECMAScript `String.prototype.replace`

Docs:
[ECMAScript `GetSubstitution`](https://tc39.es/ecma262/multipage/text-processing.html#sec-getsubstitution),
section `22.1.3.19.1 GetSubstitution`,
and `22.1.3.19 String.prototype.replace`.

- The replacement template recognizes `$$`,
  `` $` ``,
  `$&`,
  `$'`,
  `$` followed by one or two decimal digits,
  and `$<name>` for named groups.
  An unmatched group becomes empty,
  and an out-of-range or malformed sequence stays literal.
  I found no length token.
  The algorithm computes `matchLength` internally for `$'`,
  but it does not append that number as text.
- A callable `replaceValue` receives the match,
  offset and input string
  (and named captures in the match result);
  a function can compute `matched.length`,
  which is a host callback.
- Rust binding:
  `boa_engine` 0.22.0 is a Rust JavaScript engine and implements
  `String.prototype.replace`;
  `regress` 0.12.0 targets ECMAScript regex syntax and offers
  `replace`,
  `replace_all`,
  and closure forms `replace_with` and
  `replace_all_with`.
  Both keep the same templates and offer callbacks;
  neither documents a length token.

### Python `re` and the `regex` module

Docs:
[`re.sub`](https://docs.python.org/3/library/re.html#re.sub),
section `re.sub(pattern, repl, string, count=0, flags=0)`,
and [`Match.expand`](https://docs.python.org/3/library/re.html#re.Match.expand);
for the third-party module,
[PyPI `regex`](https://pypi.org/project/regex/) release notes
and the [`regex.py`](https://github.com/mrabarnett/mrab-regex/blob/main/regex_3/regex.py)
source docstring for `sub`,
`subf`,
`subn` and `subfn`.

- Python `re.sub` replacement templates process backslash escapes and
  numeric or named group references such as `\1`,
  `\g<name>`,
  `\g<number>` and `\g<0>`.
  The `repl` argument may be a function receiving the match object.
  I found no length token in the replacement string documentation.
- The `regex` module's `sub` accepts a string or callable in the same way;
  `subf` and `subfn` treat the replacement as a format string with
  fields such as `{0}` and `{word}`.
  The docs I read list no length field;
  a callable can compute `len(...)` in host Python.
- Rust binding:
  I found no Rust reimplementation binding for Python `re` or `regex`.
  A Rust program can embed CPython with `pyo3` or `cpython` and call
  those functions,
  or run a Python process.
  Those are host runtimes,
  not a Rust regex binding.

### Perl `s///` with and without `/e`

Docs:
[perlop `s/PATTERN/REPLACEMENT/msixpodualngcer`](https://perldoc.perl.org/perlop#s/PATTERN/REPLACEMENT/msixpodualngcer)
and the surrounding double-quoted string interpolation rules.

- Without `/e`,
  the docs say the replacement is evaluated as a
  double-quoted string (unless single quotes delimit it),
  so variables such as `$1` and `$&` interpolate.
  A double-quoted string can also interpolate `@{[length($2)]}`,
  which runs Perl code during interpolation.
  With `/e`,
  the right side is a block of Perl code;
  `/ee` evaluates the resulting string again.
  The replacement syntax itself has no length token.
- A local Perl 5.44.0 run produced `b*(x5)o` for `b12345o`
  in both forms:
  `s/^(.)(.*)(.)$/$1 . "*(x" . length($2) . ")" . $3/e`
  and `s/^(.)(.*)(.)$/$1*(x@{[length($2)]})$3/`.
  That is host Perl code doing the count.
- Rust binding:
  `libperl-rs` 0.4.6 and `libperl-sys` exist and embed Perl 5 in Rust.
  The crate named `perl` was not found on crates.io.
  Embedding libperl is possible but adds a Perl runtime and language.

### RE2

Docs:
[`re2.h`](https://github.com/google/re2/blob/main/re2/re2.h),
comments for `RE2::Replace` and `RE2::GlobalReplace`.

- The header says `\1` through `\9` insert the corresponding
  parenthesized group and `\0` inserts the whole match.
  I found no length token in that replacement syntax.
  `GlobalReplace` replaces non-overlapping matches and does not
  re-match replacements.
- Rust binding:
  crates.io lists `re2` 0.0.11 (wrapper for the RE2 C++ library)
  and `re2-sys` 0.0.9 (bindings).
  The Rust `regex` crate is a separate engine,
  not an RE2 binding.

### GNU sed

Docs:
[GNU sed manual](https://www.gnu.org/software/sed/manual/sed.html),
section `3.3 The s Command`,
and the `e (command execution)` and `s///[we]` entries.

- The `s` command replacement can contain `\n` for capture group `n`
  (`n` from 1 to 9),
  `&` for the whole match,
  escaped literal characters,
  and GNU case conversions `\L`,
  `\l`,
  `\U`,
  `\u`,
  `\E`.
  I found no length token.
- The `e` flag executes the substitution result as a shell command;
  the `e` command does the same for pattern space.
  Shell code can compute a count,
  but that is host shell execution,
  not a replacement token.
- Rust binding:
  I found no binding to the GNU sed engine.
  Crates `sed`,
  `sed-rs`,
  `ripgsed` and `sedes-sed` are Rust
  implementations or utilities,
  not bindings to GNU sed.
  Spawning `sed` is possible through `std::process`.

### Vim `:substitute` with and without `\=`

Docs:
[Vim `change.txt`](https://vimhelp.org/change.txt.html#:substitute),
sections `:substitute`,
`sub-replace-special` and `sub-replace-expression`.

- Without `\=`,
  replacement uses `&` or `\0` for the whole match,
  `\1` through `\9` for groups,
  `~`,
  case conversions `\u`,
  `\U`,
  `\l`,
  `\L`,
  `\E`,
  and line or control escapes.
  I found no length token in that list.
- With `\=`,
  the replacement is a Vimscript expression.
  The docs say `submatch(0)` and `submatch(1)` give matched text,
  so an expression can call `strlen()` or `strchars()` and build
  `b*(xN)m`.
  That is a host expression evaluated per match.
- Rust binding:
  I found no Rust binding to Vim's regex or substitute engine.
  The `nvim` crate on crates.io is marked discontinued;
  an editor could be driven over RPC or spawned as a process.

### Other engines and host wrappers checked

These were checked for any claim of a length token.
None of the docs I read listed one;
each has a host callback or host expression.

- Ruby `String#gsub`,
  [docs](https://docs.ruby-lang.org/en/master/String.html#method-i-gsub),
  supports `\0`,
  `\1` to `\9`,
  `\k<name>`,
  `\'`,
  `` \` ``,
  `\+` and a block form.
- Java `Matcher`,
  [docs](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/regex/Matcher.html),
  `appendReplacement` and `replaceAll(String)` support `$1`,
  `${name}` and escapes;
  `replaceAll(Function<MatchResult,String>)` is the host callback.
  Rust can call Java through `jni` or `rjava`.
- Go `regexp`,
  [source](https://github.com/golang/go/blob/master/src/regexp/regexp.go),
  `ReplaceAllString` interprets `$name` and `${name}` through
  `Regexp.Expand`;
  `ReplaceAllStringFunc` is the callback form.
  I found no Rust binding to Go's `regexp`.
- PHP `preg_replace`,
  [docs](https://www.php.net/manual/en/function.preg-replace.php),
  replacement uses `\n` or `$n` and `${n}`;
  named groups require `preg_replace_callback` according to the page.
  `ext-php-rs` builds PHP extensions and is not a standalone
  Rust regex binding.
- Tcl `regsub`,
  [docs](https://www.tcl-lang.org/man/tcl8.6/TclCmd/regsub.htm),
  uses `&` or `\0` and `\n` for groups 1 to 9.
  The `tcl` crate 0.1.9 embeds Tcl;
  a Tcl script can compute a length,
  but no template token does.
- Lua `string.gsub`,
  [manual](https://www.lua.org/manual/5.4/manual.html#pdf-string.gsub),
  uses `%d` for group `d`,
  `%0` for the whole match and `%%` for `%`.
  A table or function replacement receives matches and can compute
  a length in Lua.
  The `mlua` crate embeds Lua.
- C++ `std::regex_replace`,
  [cppreference](https://en.cppreference.com/w/cpp/regex/regex_replace),
  formats via `match_results::format`,
  whose tokens depend on flags and include `$&`,
  `$1`,
  `` $` ``
  and `$'` in ECMAScript form.
  I found no length token.
  No Rust binding exists;
  a C++ bridge would be manual.

## A chain of rewrites in the current engine

### What the current configuration can hold

The current parser has one `rewrite` per segment:

- `package/async-prompt/cli/src/reading_the_configuration/configuration_as_written.rs`
  defines `WrittenRewrite { value, replace, with }`,
  and `WrittenSegment.rewrite` is `Option<WrittenRewrite>`.
- `package/async-prompt/cli/src/reading_the_configuration/preparing_the_configuration.rs`
  compiles that one rewrite;
  `AccountMasking::Rewrite` in
  `package/async-prompt/cli/src/reading_the_configuration/configuration_ready_to_use.rs`
  holds one `CompiledRewrite`.
- `CompiledRewrite::apply` expands every match of that one pattern
  in one pass.
  A list would need a schema field and an apply loop over the list items
  in order,
  each item's output feeding the next.

### The longest account address

The brief says to find the longest address `gcloud` accepts.
The installed Google Cloud CLI 596.0.1 source I read has no limit:

- `gcloud/core/properties/sections/core.py` in
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/sections/core.py`
  defines `core.account` with only help text,
  no validator and no choices.
- `_Property.Validate` in
  `/opt/google-cloud-cli/lib/googlecloudsdk/core/properties/types.py`
  runs a validator or checks choices only when one is configured.
- A scratch `gcloud config set account` with 300 `a` characters
  and another with 1000 `a` characters both printed
  `Updated property [core/account].` and exited 0,
  writing the property to a scratch `CLOUDSDK_CONFIG`.
  So `gcloud` itself accepts an arbitrarily long configuration string.

I found no maximum in the `gcloud` source.
For a finite worked rule set,
I used Google's documented email bound in the
[Identity Platform lookup](https://cloud.google.com/identity-platform/docs/reference/rest/v1/accounts/lookup),
section `Request body`,
field `email[]`:
"The length of email should be less than 256 characters".
That allows at most 255 characters.
RFC 5321's path limit is 254 characters,
so 255 covers both bounds for ordinary email addresses.
A string longer than 255,
or any string outside that bound,
needs the fallback rule below.

### Worked rule set up to 255 characters

Let `S` be the literal control character U+0001,
written as `\u0001` in JSON and matching `\x01` in a pattern.
It is not in a Google account email,
so it marks text that already went through a rule.
Every rule below uses one `rewrite` item;
a list applies them in order from top to bottom.
The `{N}` in a pattern is a replacement for the decimal integer `N`,
and `(xN)` in the `with` text is literal text with that integer written out.
The rules are:

- One-character account:
  `replace` is `^([^()\x01])$`,
  `with` is `\x01*`.
  After the final cleanup rule this is `*`.
- Hidden length `N` from 0 to 253,
  one rule for each `N`,
  covering account lengths 2 through 255:
  `replace` is
  `^([^()\x01])([^()\x01]{N})([^()\x01])$`,
  `with` is
  `${1}\x01*(xN)${3}`.
  For `N = 0`,
  the pattern matches a two-character account
  and writes `${1}\x01*(x0)${3}`.
  For `N = 253`,
  it matches a 255-character account.
  The parentheses in the pattern exclude already masked outputs,
  which contain `(` and `)`.
- Fallback for any remaining account:
  `replace` is `^([^\x01])([^\x01]*)([^\x01])$`,
  `with` is `${1}*\x01${3}`.
  It matches any string of at least two characters that still has no
  sentinel,
  including accounts longer than 255 and accounts containing parentheses.
  After cleanup it shows the first character,
  one star and the last,
  without a count.
  It does not match an output from the earlier rules because those outputs
  contain the sentinel.
- Cleanup:
  `replace` is `\x01`,
  `with` is the empty string.
  This removes the sentinel and leaves the visible mask.

The rule count is 257:

- 255 address rules:
  one length-1 rule plus 254 middle rules for hidden lengths 0 through 253.
- One fallback rule.
- One cleanup rule.

The address rules have no required order among themselves because
their patterns exclude both the sentinel and parentheses;
the fallback must come after all address rules,
and cleanup must be last.
Examples:

- `b12345o` (length 7) matches hidden length 5
  and becomes `b*(x5)o`.
- A two-character account `bm` matches hidden length 0
  and becomes `b*(x0)m`.
- A one-character account `b` becomes `*`.
- A 255-character account with first `a`,
  253 middle characters and
  last `z` matches `N = 253` and becomes `a*(x253)z`.
- A 256-character account falls to the fallback and becomes
  first character,
  `*`,
  last character,
  losing the count because 256 is beyond the bound.

### Are ordered rewrite lists enough?

Yes,
an ordered list of rewrites per segment,
applied in order,
is enough to run this rule set.
The list must apply each item to the previous item's whole output,
and a segment must be allowed to hold a list rather than one rewrite.
With only the current single `rewrite` object,
the chain cannot be expressed,
so the configuration type,
`prepare` code,
`AccountMasking`,
`CompiledRewrite` application and README all need a list form.
For `gcloud`,
every item that masks the account must name
`value: "account"` under the current schema,
or the list form must choose one value for the whole list.
The list route also keeps the current fail-closed notice behavior:
if any item fails to compile,
the account should still fall back to one star per character.

## One template token that writes a group's length

A token such as `${len:middle}` would extend the `with` template
rather than the regex engine or a host callback.
What it adds:

- The template parser recognizes the reserved `len:` prefix inside the
  braced form `${...}`,
  so `${len:middle}` names group `middle` and asks for its length.
  The remainder is resolved with the same `resolve_group` lookup as
  `${middle}`,
  so an unknown group is still a configuration notice before drawing.
  A bare `${middle}` and `$1` keep their current meaning.
  The parser and part types in
  `filling_matched_text_into_a_rewrite.rs` get new
  `TemplatePart::GroupLength` and `ResolvedTemplatePart::GroupLength`
  variants,
  and a branch in the template parser.
- `expand_resolved_template` appends the decimal length of that
  group's matched text.
  The natural counting unit is Unicode scalar values
  (`matched.as_str().chars().count()`),
  because Rust `regex` `.` matches one scalar value and the count is
  what the pattern saw.
  If the account can contain combining marks or emoji,
  terminal width or grapheme count is a separate open choice.
  For an unmatched optional group,
  the choice is empty text (like the group itself currently expands)
  or `0`;
  the doc should state the choice once.
- A rewrite for an ordinary account becomes one object,
  for example:

```jsonc
// configuration example using the proposed token
{
  "rewrite": {
    "value": "account",
    "replace": "^(?<first>.)(?<middle>.*)(?<last>.)$",
    "with": "${first}*(x${len:middle})${last}",
  },
}
```

The pattern above covers accounts of two or more characters.
A one-character account needs its own rule or a fallback,
because this pattern matches at least two characters.
A template token does not add pattern branches or conditionals.
- The token does not add arithmetic,
  a programming language,
  a callback,
  or a new engine.
  It is a read-only property of one capture group,
  available to every rewrite in `async-prompt`
  and,
  if kept in parity,
  to `before-enter`,
  which has its own copy of the template parser in
  `package/before-enter/cli/src/preparing_rules/filling_matched_text_into_a_rewrite.rs`.
- Tests would need to cover ASCII and multibyte lengths,
  an unset optional group,
  an unknown group notice,
  escaped `$`,
  and both programs' template expansion.
  The default `gcloud` config and the README section
  `The account mask and how to change it` would document the new token.

## Options

### Option 1: Add `${len:<group>}` to the template syntax

How it works:
the parser and expander gain one braced token that writes a selected
group's length as decimal digits;
the account mask becomes one rewrite,
for example
`with: "${first}*(x${len:middle})${last}"`,
with a short edge rule for a one-character account.

Pros:

- One readable rewrite instead of hundreds of rules.
- Works for every account length with no ceiling and no count loss.
- Stays inside the Rust `regex` crate and its linear-time matching.
- No callback,
  no subprocess,
  no programming language in configuration.
- General to every segment and to `before-enter` if shared.
- Keeps the current fail-closed account masking path.

Cons:

- Adds a new construct to the template language,
  its parser,
  its tests and its docs.
- Reserves the `len:` prefix,
  so any future capture group name starting with it needs a rule.
- Requires a decision on character count versus grapheme or byte count,
  and on an unset group's output.
- Does not by itself handle one-character patterns;
  the rewrite still needs an edge rule or a fallback.

### Option 2: Make a dedicated Google Cloud account mask setting

How it works:
a segment-specific setting such as `account-mask: "b*(xN)m"` or a
built-in computed mask replaces the account rewrite for `gcloud`,
and Rust code computes the first character,
length and last character directly.

Pros:

- No new template syntax and no rewrite-list expansion.
- Exact edge behavior for one- and two-character accounts.
- Works for any length and cannot be misconfigured by a long rule list.
- Fits the existing special `unmask-account` setting for `gcloud`.

Cons:

- Special-cases one segment instead of solving the general
  replacement-template question.
- Adds another configuration field and another code path beside
  `rewrite`.
- Does not let any other segment or `before-enter` use the count.
- The owner still has to choose a mask format or a fixed form.

### Option 3: Add ordered rewrite lists and ship one rule per length

How it works:
`rewrite` accepts a list of objects applied in order,
and the shipped `gcloud` default contains the 257-rule set above,
or a generator writes that default.

Pros:

- Uses only the current pattern and template semantics.
- No new template token and no new engine.
- Each rule is transparent to read and check.
- A fallback can keep the account hidden beyond the bound.

Cons:

- 257 rules in the shipped default,
  most of them near-duplicates,
  and a mistake in one pattern can corrupt or unmask an account.
- Needs list support in the config schema,
  merge logic,
  compile logic,
  account masking and docs anyway.
- Has a 255-character ceiling for the counted form,
  with a fallback that drops the count.
- Conflicts with the owner's rejection of a large language or machinery
  for masking one email address.

### Option 4: Use an engine or host with expression replacement

How it works:
move the rewrite to Perl `s///e`,
Vim `\=`,
GNU sed `e`,
PCRE2 with a Rust callback,
or another host's callback or expression form;
the expression computes `length(submatch)` and formats the mask.

Pros:

- A single rewrite and a single computation.
- Computes counts for arbitrary length.
- Many existing engines and bindings support the callback form.

Cons:

- The count comes from host code,
  not the replacement syntax,
  so it does not avoid a programming language or callback.
- Adds a Perl,
  Vim,
  shell,
  PCRE2 or other runtime dependency to a
  prompt that currently depends on the Rust `regex` crate.
- Some engines backtrack and lack the Rust `regex` crate's linear-time
  guarantee.
- Per-prompt subprocess or embedding cost is much larger than a native
  rewrite.
- Rust binding availability varies:
  PCRE2,
  Oniguruma,
  Onigmo,
  Perl and RE2 have bindings;
  Boost.Regex,
  ICU,
  .NET,
  GNU sed and Vim have no ready safe binding
  found in this search.

### Option 5: Keep the current star-per-character mask

How it works:
leave the shipped `(?<first>^.)?(?<middle>.)(?<last>.$)?` rewrite
with `${first}*${last}` unchanged.

Pros:

- No code or configuration change.
- Preserves the account length and the current fallback behavior.
- Uses the existing single rewrite and Rust `regex`.

Cons:

- Does not provide the `b*(x20)m` form the owner chose.
- Does not answer the owner's question about writing a count.

### Ranking

Ranking:
Option 1 > Option 2 > Option 3 > Option 4 > Option 5.

- Option 1 ranks above Option 2 because it fixes the general template
  once and turns the account mask into one ordinary rewrite that any
  segment can use,
  while Option 2 adds a one-segment special case and
  leaves templates unable to count.
- Option 2 ranks above Option 3 because Option 2 is one short setting
  that handles every length and the edge cases directly,
  while Option 3 needs list support plus 257 near-duplicate rules and
  a length ceiling with a count-losing fallback.
- Option 3 ranks above Option 4 because Option 3 stays inside the
  current Rust `regex` engine and safe linear-time matching,
  while Option 4 adds a programming language,
  callback or runtime
  dependency and several of its engines lack a ready Rust binding.
- Option 4 ranks above Option 5 only because Option 4 at least produces
  the requested `b*(xN)m` shape,
  while Option 5 leaves the current mask
  unchanged and fails the chosen look.
