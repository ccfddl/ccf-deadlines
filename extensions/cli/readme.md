# CCFDDL CLI

The CLI lists the next submission for each conference edition, with a countdown and an exact deadline. It reads the [complete CCFDDL catalogue](https://ccfddl.com/conference/allconf.json) on each query.

## Install and run

Use Python 3.10 or later. From the repository root, create a virtual environment and install the CLI.

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install ./extensions/cli
ccfddl --days 30 --limit 5
```

You can also run `python -m ccfddl`. Use `ccfddl --help` for all options or `ccfddl --version` to check the installed version.

## Find a deadline

To find the next eight CCF A or B editions, use a 30-day window and display the results in Shanghai time.

```bash
ccfddl --rank A B --days 30 --limit 8 --tz Asia/Shanghai
```

The CLI sorts editions by the next deadline. Each row has one countdown. The **Next** column shows whether the abstract, the paper or both are due at that time. The **Deadline** column gives the exact time down to the second.

On narrower screens, the CLI drops the CCF rank and area columns first. It splits a result across two lines only when the four main columns no longer fit. When the results span a clock change, each date shows its own UTC offset.

Countdowns turn yellow with less than seven days left and red with less than 24 hours left. The colors follow your terminal theme. Use `--no-color` or set `NO_COLOR=1` for plain text.

![The light and dark terminal previews show the same eight conferences in Shanghai time, with the most urgent deadline first.](../../.readme_assets/screenshot_pycli.png)

Use `--details` to see the conference website and both upcoming deadlines from the selected round. If the abstract is due within the window, this view also shows the paper deadline when it falls later. An unknown paper deadline appears as `TBD`.

```bash
ccfddl --conf IJCAI --tz Asia/Shanghai --details
```

| Option | How it works |
| --- | --- |
| `--days N` | The window starts now and includes the instant exactly N × 24 hours from now. |
| `--limit N` | The CLI returns at most N editions after filtering and sorting. |
| `--details` | The terminal shows the full submission dates and website for each match. |
| `--tz ZONE` or `--timezone ZONE` | The CLI converts each deadline to the requested zone. The terminal defaults to local time and shows the UTC offset. |
| `--source-tz AoE PT` | The CLI matches the original labels. For example, `AoE` and `UTC-12` are separate labels with the same offset. |
| `--conf ICML "USENIX Security"` | Names match across editions. An edition ID selects only that edition, so an expired ID returns no results. |
| `--sub AI NW` | The CLI matches either category. Run `ccfddl --list-categories` to see the available codes offline. |
| `--rank A B` | The CLI matches either CCF rank. The code `N` selects unranked conferences. |
| `--url URL` | The CLI reads a custom JSON or YAML list in the same format as the conference catalogue. |

Both `--days` and `--limit` require positive integers. Without them, the CLI shows all matching upcoming editions. Values within a filter are alternatives, and separate filters must all match.

The CLI checks edition IDs before conference names. For example, `--conf fse27`, `--conf FSE-27` and `--conf "FSE 27"` select the same edition. If two IDs differ only in punctuation or spacing, use the spelling from the catalogue.

The following command finds deadlines labelled AoE and displays them in Shanghai time. Named zones such as `Europe/Berlin` use the daylight saving rules in effect at each deadline. The CLI also accepts fixed offsets such as `UTC+8` and interprets `PT` as US Pacific time.

```bash
ccfddl --source-tz AoE --tz Asia/Shanghai --limit 5
```

## Use JSON in scripts

```bash
ccfddl --conf ICML "USENIX Security" --json
ccfddl --days 14 --tz UTC --json
ccfddl --list-categories --json
```

By default, JSON retains the original timestamps and `timezone` field. With `--tz`, the CLI writes ISO 8601 timestamps with numeric offsets, sets `timezone` to the display zone and preserves the original label in `source_timezone`. Missing or expired deadlines are `null`. A successful search with no matches returns `[]`. Fetch and parsing errors go to standard error and exit with status 1.

## Generate iCal and RSS feeds

Run these commands from the repository root so the converters can read `conference/types.yml` and the local conference files.

```bash
python -m ccfddl.convert_to_ical --output-dir feeds
python -m ccfddl.convert_to_rss --output-dir feeds
```

The calendar generator also writes `public/conference/deadline_events.json`. To include an RSS self link for each language and filter variant, supply the public directory URL. Omit it for local exports.

```bash
python extensions/cli/ccfddl/convert_to_rss.py --output-dir feeds --feed-base-url https://example.com/feeds/
```

## Development

From the repository root, activate your virtual environment and install the editable package with its development dependencies.

```bash
cd extensions/cli
python -m pip install -e ".[dev]"
python -m pytest
python -m pytest --cov=ccfddl --cov-report=html
ruff check ccfddl
mypy ccfddl/__main__.py ccfddl/fetch.py ccfddl/models.py ccfddl/output.py ccfddl/utils.py
```

## Python API

The package exports its conference models, category helpers and query functions. This example fetches the catalogue and prints the next five CCF A editions in networking.

```python
from datetime import datetime, timezone

from ccfddl import fetch_conferences, filter_results, output_table, process_conference_deadlines

conferences = fetch_conferences()
now = datetime.now(timezone.utc)
results = process_conference_deadlines(conferences, now)
matches = filter_results(results, None, ["NW"], ["A"])
output_table(matches[:5], now)
```
