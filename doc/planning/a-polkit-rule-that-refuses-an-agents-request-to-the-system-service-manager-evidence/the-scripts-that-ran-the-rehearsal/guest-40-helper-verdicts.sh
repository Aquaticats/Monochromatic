#!/bin/bash
# What the two helpers answer, run by hand, for a pid that has no control group.
set -u
out=/var/tmp/za/results/helper-verdicts.log
{
  echo "at=$(date --iso-8601=seconds)"
  echo "-- the mended helper, for a pid that has no control group:"
  /var/tmp/za/helper-mended.sh 999999; echo "exit=$?"
  echo "-- the mended helper, for a live process in the agent slice:"
  /var/tmp/za/helper-mended.sh 1; echo "exit=$?"
  echo "-- the page's earlier helper, for a pid that has no control group:"
  /var/tmp/za/helper-as-the-page-states-it.sh 999999; echo "exit=$?"
  echo "-- a control group the helper cannot open (a directory):"
  /var/tmp/za/helper-mended.sh .; echo "exit=$?"
} >"$out" 2>&1
cat "$out"
