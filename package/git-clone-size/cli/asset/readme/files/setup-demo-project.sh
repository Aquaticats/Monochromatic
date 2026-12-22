#!/bin/sh
set -eu; cd .cache/demo-project
git init -q -b main; git config user.name demo; git config user.email demo@example.invalid
export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000' GIT_COMMITTER_DATE='2020-01-01T00:00:00 +0000'
git add README.md; git commit -q -m 'first draft'
printf 'second draft\n' >> README.md; git commit -q -am 'second draft'
printf 'prepare the release notes\n' > notes.txt; git add notes.txt; git commit -q -m 'add notes'
git switch -q -c feature
printf 'draft the welcome page\n' > welcome.txt; git add welcome.txt; git commit -q -m 'add welcome'
git switch -q main
