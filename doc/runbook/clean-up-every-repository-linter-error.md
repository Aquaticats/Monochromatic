# Clean up every error the repository linter reports

For whoever sees `monochromatic-lint` errors,
in a run of their own or in the `lint` part of GitHub's check of `main`.
All of them are cleaned up,
also those in files nobody is working on:
[the owner's answers of 2026-12-23](../decision/owner-answers-of-2026-12-23-on-the-repository-linter.md).

1.  Make a worktree and count what is there.
    One JSON line stands for one finding,
    and only `"severity":"error"` turns the check red.

    ```bash
    # in the worktree
    monochromatic-lint . > findings.jsonl
    ```

2.  Let the linter set the line breaks.
    `--fix` changes only whitespace,
    and the `>` of a quotation it breaks.

    ```bash
    # in the worktree, one folder or package at a time
    monochromatic-lint --fix <folder>
    ```

3.  Check that no word changed:
    the text of each changed Markdown file is the same as before
    when whitespace and `>` are left out,
    and in a Rust file every line that is no doc comment is the same.

4.  Look first for text that must not change:
    quoted code in a record,
    a program that measured something for one,
    a captured input of a test,
    a license,
    and an issue text that keeps the headings of another project's form.
    It is restored when a fixer or an agent touched it.

5.  Write what is left by hand.
    Most of it is a missing description in Rust code (`rust/require-rustdoc`):
    say what only this item is for,
    as the skill `dum-dum-non-ts` asks.
    Text that must not change gets a narrow block in `monochromatic-lint.config.jsonc` that names its files.
    That is the way the owner chose for such text on 2026-12-15
    ([record](../decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md));
    turning a rule off anywhere else needs the owner's approval.

6.  Run the tests of each package whose source changed,
    then commit package by package.

7.  Run the linter over the whole repository again and merge when it reports no error.

A file another branch changes is cleaned up like the rest.
That branch takes over the same line breaks
when `monochromatic-lint --fix` runs on its own copy before the merge.
