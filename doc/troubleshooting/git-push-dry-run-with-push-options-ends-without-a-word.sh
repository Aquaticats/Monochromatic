#!/bin/sh
# Shows whether the `git` found in PATH has this defect:
# a `git push` that carries a push option and has no ref to update
# dies of SIGPIPE and prints nothing.
#
# Run it from anywhere:
#   sh git-push-dry-run-with-push-options-ends-without-a-word.sh
# To ask another Git, put its folder first:
#   PATH=/folder/of/that/git:$PATH sh git-push-dry-run-with-push-options-ends-without-a-word.sh
#
# It makes a new empty folder with `mktemp -d`, does everything inside it,
# reads none of your Git configuration and uses no network.
# The folder is left in place and named at the end.
#
# Exit status: 1 the defect was met, 0 it was not met, 2 the test could not be run.
#
# The options of 60000 bytes make the defect happen every time:
# three of them are more than a pipe of 64 KiB holds,
# so the client is still writing when the other side has already left.
# Where a pipe holds more than 180000 bytes, only the small option can show it, now and then.

tries=${TRIES:-200}

cannot() {
  echo "CANNOT RUN: $*"
  exit 2
}

command -v git >/dev/null 2>&1 || cannot 'no git in PATH'
place=$(mktemp -d) || cannot 'mktemp -d failed'
cd "$place" || cannot "cannot enter $place"

# Nothing of the caller's Git settings reaches the test.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_NAMESPACE
unset GIT_CONFIG GIT_CONFIG_PARAMETERS GIT_CONFIG_COUNT
export HOME="$place" XDG_CONFIG_HOME="$place" LC_ALL=C
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=a GIT_AUTHOR_EMAIL=a@example.invalid
export GIT_COMMITTER_NAME=a GIT_COMMITTER_EMAIL=a@example.invalid

git --version
git init --quiet --bare destination.git &&
  git -C destination.git symbolic-ref HEAD refs/heads/topic &&
  git -C destination.git config receive.advertisePushOptions true &&
  git init --quiet work &&
  cd work &&
  git symbolic-ref HEAD refs/heads/topic &&
  git commit --quiet --allow-empty -m first &&
  git commit --quiet --allow-empty -m second &&
  git push --quiet ../destination.git topic ||
  cannot "setup failed in $place"

big=$(printf '%060000d' 0)
[ ${#big} -eq 60000 ] || cannot 'this shell cannot make an option of 60000 bytes'

met=0

# push_and_judge <status of a sound Git> <label> <arguments of git push>...
push_and_judge() {
  sound=$1
  label=$2
  shift 2
  git push "$@" >../output 2>&1
  status=$?
  # 128 + SIGPIPE (13) in most shells, 256 + 13 in ksh93
  if [ "$status" -eq 141 ] || [ "$status" -eq 269 ]; then
    met=$((met + 1))
    echo "  DIED OF SIGPIPE, $(($(wc -c <../output))) bytes of output: $label"
  elif [ "$status" -eq "$sound" ]; then
    echo "  status $status as expected: $label"
  else
    cat ../output
    cannot "status $status where $sound or SIGPIPE was expected: $label"
  fi
}

echo 'Controls, without a push option:'
push_and_judge 0 'push of an up-to-date branch' ../destination.git topic
push_and_judge 0 'dry run' --dry-run ../destination.git topic

echo 'Control, the large options on a push that updates a ref:'
git commit --quiet --allow-empty -m third || cannot 'commit failed'
push_and_judge 0 'push that updates the branch' -o "$big" -o "$big" -o "$big" ../destination.git topic

echo 'Large push options and no ref to update:'
push_and_judge 0 'push of an up-to-date branch' -o "$big" -o "$big" -o "$big" ../destination.git topic
push_and_judge 0 'dry run' --dry-run -o "$big" -o "$big" -o "$big" ../destination.git topic
push_and_judge 1 'refused non-fast-forward' -o "$big" -o "$big" -o "$big" ../destination.git HEAD~1:topic

echo "A small push option, $tries dry runs (chance decides how many die):"
died=0
other=0
done_tries=0
while [ "$done_tries" -lt "$tries" ]; do
  git push --dry-run -o ci.skip ../destination.git topic >../output 2>&1
  status=$?
  case $status in
    0) ;;
    141 | 269) died=$((died + 1)) ;;
    *) other=$((other + 1)) ;;
  esac
  done_tries=$((done_tries + 1))
done
echo "  died of SIGPIPE: $died; other failures: $other"
[ "$other" -eq 0 ] || cannot 'a dry run failed for another reason'

echo
echo "The test folder is $place"
if [ $((met + died)) -gt 0 ]; then
  echo "RESULT: the defect was MET: $((met + died)) pushes died of SIGPIPE ($met with large options, $died with a small one)."
  exit 1
fi
echo 'RESULT: the defect was NOT met.'
exit 0
