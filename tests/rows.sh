#!/usr/bin/env bash
# Checks that the tests of each suite name the rows of the test inventory that tests/rows.tsv lists.
#
# A pgTAP description starts with its rows, as in 'T131 T132 T133 let two weighings inherit a tube'.
# A string holding a row alone, as in 'T608', names the row of a description the test puts together.
# The first line of an isolation spec names its rows, as in '# T224'.
# The doc comment of a replica test ends with its rows, as in '/// Rows T250, T252 and T255.'
#
# In tests/rows.tsv a suite shows a row whole (shown), in part (part) or not at all (none), and a dash
# means the row asks nothing of that suite. With --list the script prints each row with its tests instead.
set -euo pipefail
export LC_ALL=C
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

# Prints row, suite, file and test, one line per row a test names.
named() {
  {
    grep -HoE "'T[0-9]+([, ]([^']|'')*)?'" tests/behaviour/*.sql \
      | sed -E "s/^([^:]*):'(.*)'\$/pgtap\t\1\t\2\t\2/; s/''/'/g"
    awk 'FNR == 1 && /^# T[0-9]/ { print "isolation\t" FILENAME "\t" substr($0, 3) "\t" FILENAME }' \
      tests/isolation/specs/*.spec
    awk '
      /^ *\/\/\/ Rows? T[0-9]/ { rows = ""; reading = 1 }
      reading { rows = rows " " $0; if (/\.$/) { reading = 0; waiting = 1 }; next }
      waiting && match($0, /^( *|.*fn )[a-z_][a-z0-9_]*[,(]/) {
        name = substr($0, RSTART, RLENGTH - 1)
        sub(/.* /, "", name)
        gsub(/\/\/\/|Rows?/, "", rows)
        sub(/^ +/, "", rows)
        print "replica\t" FILENAME "\t" rows "\t" name
        waiting = 0
      }' crates/aps-test-utils/tests/replica.rs
  } | awk -F '\t' -v OFS='\t' '{
      rest = $3
      while (match(rest, /^(, | and | )*T[0-9]+/)) {
        row = substr(rest, RSTART, RLENGTH)
        sub(/.*T/, "T", row)
        print row, $1, $2, $4
        rest = substr(rest, RLENGTH + 1)
      }
    }'
}

if [[ ${1-} == --list ]]; then
  named | sort -t $'\t' -k1.2,1n -k2 -u
  exit
fi

named | awk -F '\t' '
  source == "tests" { tests[$1, $2]++; next }
  FNR == 1 { for (column = 3; column <= NF; column++) suite[column] = $column; next }
  { rows++ }
  seen[$1]++ { print $1 " is listed twice"; failed = 1 }
  {
    for (column = 3; column <= 5; column++) {
      if ($column !~ /^(shown|part|none|-)$/) {
        print $1 " has the unknown state \"" $column "\" for " suite[column]
        failed = 1
      } else if ($column ~ /^(shown|part)$/ && !(($1, suite[column]) in tests)) {
        print $1 " of step " $2 " is named by no " suite[column] " test"
        failed = 1
      } else if ($column == "none" && (($1, suite[column]) in tests)) {
        print $1 " of step " $2 " is named by a " suite[column] " test, and tests/rows.tsv says none shows it"
        failed = 1
      }
    }
  }
  END {
    if (!rows) { print "tests/rows.tsv lists no row"; failed = 1 }
    if (failed) exit 1
    print "The tests name the " rows " rows of tests/rows.tsv"
  }' source=tests - source=list tests/rows.tsv >&2
