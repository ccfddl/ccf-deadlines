# CLI changelog

## Upcoming deadlines in the terminal

2027-01-01 20:39 UTC

The plan was to verify the CLI against the current conference catalogue, fix inaccurate edition matches and make short-term submission planning easier.

The CLI now reads the HTTPS JSON catalogue and still accepts custom YAML feeds. It matches edition IDs before applying name aliases. Users can filter by time window and source time zone, limit the number of editions and display exact dates in another time zone. The RSS module and the standalone feed scripts now work from the repository root.

The CLI and feed tests passed on Python 3.13, along with Ruff and type checks for the query modules. A clean wheel installation returned no results for 2,303 inactive year-specific IDs in the January 1 catalogue snapshot.

## Terminal layout and deadline colors

2027-01-01 21:09 UTC

The plan was to make conference names and urgent dates easier to scan on wide and narrow terminals.

The CLI now groups each conference with its category and rank, highlights the final week and final day, and shows a shared UTC offset only when the dates agree. The `--no-color` option disables styling. Terminal checks covered seven widths between 40 and 160 columns, and the CLI and feed suites passed with 116 tests and 19 subtests.

## One next deadline per edition

2027-01-01 21:15 UTC

The plan was to make deadlines easier to compare without scanning between the abstract and paper columns. The default table now keeps one countdown and the next submission type in fixed columns. The `--details` option preserves both upcoming dates and the website. JSON output is unchanged.

The eight-result Shanghai query fit in eight data rows. The CLI and feed suites passed with 121 tests and 19 subtests.

## Light and dark terminal previews

2027-01-01 21:18 UTC

The plan was to show both terminal themes without shrinking the text. Both READMEs now use one vertically stacked preview of the same Shanghai query. Each half matches the corresponding terminal rendering pixel for pixel.

## Conference ID matching

2027-01-01 21:29 UTC

The plan was to prevent a search for an expired edition from returning another conference with the same name. The CLI now checks ID spellings against the catalogue before it matches names. If several IDs share a normalized spelling, the query must identify one of them exactly.

The CLI and feed suites passed with 135 tests and 19 subtests. The catalogue check found no false matches for 2,303 inactive edition IDs when queried with their original spelling or with punctuation and spacing changes.
