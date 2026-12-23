# A rule of Windows has no id, so wfwc gives its rules a name with one

## The problem

`wfwc` reads and writes rules through [`INetFwRule`](https://learn.microsoft.com/en-us/windows/win32/api/netfw/nn-netfw-inetfwrule),
the interface Windows offers to programs.
It has no property that names one rule and no other.
Its `Name` is the text that lists show,
Windows accepts any number of rules with the same one,
and `INetFwRules` finds and removes rules by that name only.

Windows does keep a real key:
PowerShell shows it as `Name`,
a GUID,
and calls the text `DisplayName`.
The interface does not hand it out.

## What was considered

- Reading through PowerShell gives the key,
  but starts a program for every look and gives text to take apart.
  Reading about 2000 rules takes 61 ms through the interface.
- Recognising a rule by its program,
  direction and action cannot tell a rule of `wfwc` from one a person made by hand,
  and that decides whether `wfwc` may remove it.

## What wfwc does

- Its rules are in the group `wfwc`,
  so everything else is recognised with one comparison.
- Their name is `wfwc <id>` and then what they are about in words.
  The id belongs to the decision,
  and all rules of one decision have the same name.
- The background service remembers the names it made.
  A rule in the group with another name is not touched;
  it comes from an older version or from somebody who renamed it.
- A single rule that shares its name with others is given a name that is used once,
  and is then removed by it.
- A rule somebody else made is recognised by all its properties together.
  When one of them is not what the person saw any more,
  nothing is changed and the command says so.
