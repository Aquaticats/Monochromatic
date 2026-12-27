# monochromatic-pattern-for-the-whole-text

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A regular expression that has to fit a whole text,
from its first character to its last,
and the checks a program can make of one.

A pattern is read once and checked,
then asked whether a text fits.
`github[.]com` fits `github.com` and not `github.com.thief.example`,
because the pattern is wrapped in a start and an end before it is built.

The crate knows several kinds of text,
such as a site name,
a header name,
a program path,
a folder path and a field.
Capital letters count only where the kind says so,
and `~` stands for the home folder in a path.

`Pattern::read` refuses three things a caller may want refused:

- a dot that stands for any character,
  because `api.github.com` also fits `apixgithub.com`,
- a pattern for a site that would also fit a site anyone can register,
  such as `[^.]+[.]com`,
- a program or folder path that does not start at the top folder or at the home folder.

`Pattern::read_permissive` checks only that the text is a regular expression,
and a dot in it also fits a line break.
It still keeps the flags of the pattern:
whether a bare dot is inside,
what its meaning can end with,
and whether it fits every text.
A caller that only warns about those uses this one.

`any_fits` answers whether one of several patterns fits a text.
`strangers_could_match` asks the site question directly of a parsed pattern.

The crate was lifted from `package/secret-store/cli`
so that more than one program decides with the same rules.
