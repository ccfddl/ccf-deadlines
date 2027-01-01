"""CCFDDL CLI - Conference Deadline Tracker.

A command-line tool for viewing and filtering conference deadlines.
"""

import argparse
from datetime import datetime, timezone, tzinfo
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from ccfddl import __version__
from ccfddl.fetch import (
    DEFAULT_URL,
    fetch_conferences,
    filter_results,
    process_conference_deadlines,
)
from ccfddl.output import list_categories, output_json, output_summary, output_table
from ccfddl.utils import get_timezone


def positive_int(value: str) -> int:
    if not value.isdecimal() or int(value) < 1:
        raise argparse.ArgumentTypeError("The value must be a positive integer.")
    return int(value)


def display_timezone(value: str) -> tzinfo:
    """Resolve a time zone before making any network request."""
    try:
        if value.upper() == "AOE":
            return get_timezone("AoE")
        if value.upper().startswith("UTC"):
            return get_timezone(value.upper())
        return ZoneInfo("America/Los_Angeles" if value.upper() == "PT" else value)
    except (ZoneInfoNotFoundError, ValueError) as exc:
        raise argparse.ArgumentTypeError(
            f"Unknown time zone {value!r}. Try Europe/Berlin, UTC+8 or AoE."
        ) from exc


def parse_args() -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(
        description="CCFDDL CLI - Conference Deadline Tracker",
        epilog="Try ccfddl --sub AI NW --days 30 --limit 10 --tz Europe/Berlin.",
    )
    parser.add_argument(
        "--version",
        action="version",
        version=f"%(prog)s {__version__}",
    )
    parser.add_argument(
        "--conf",
        type=str,
        nargs="+",
        help="Match conference names or edition IDs (e.g., ICML or icml27).",
    )
    parser.add_argument(
        "--sub",
        type=str,
        nargs="+",
        help="Filter by category codes (e.g., --sub AI CG).",
    )
    parser.add_argument(
        "--rank",
        type=str,
        nargs="+",
        help="Filter by CCF ranks (e.g., --rank A B).",
    )
    parser.add_argument(
        "--days",
        type=positive_int,
        metavar="N",
        help="Show editions with an abstract or paper deadline in the next N days.",
    )
    parser.add_argument(
        "--limit",
        type=positive_int,
        metavar="N",
        help="Show the first N matching editions, soonest first.",
    )
    parser.add_argument(
        "--tz",
        "--timezone",
        type=display_timezone,
        metavar="ZONE",
        help="Display dates in a zone such as Europe/Berlin, UTC+8 or AoE. "
        "Tables default to local time and JSON keeps the source time.",
    )
    parser.add_argument(
        "--source-tz",
        nargs="+",
        metavar="ZONE",
        help="Match the original time zone labels (e.g., AoE PT UTC-12).",
    )
    display = parser.add_mutually_exclusive_group()
    display.add_argument(
        "--details",
        action="store_true",
        help="Show both deadlines in the selected round and the conference website.",
    )
    display.add_argument(
        "--json",
        action="store_true",
        help="Print the results as JSON.",
    )
    parser.add_argument(
        "--no-color",
        action="store_true",
        help="Disable terminal colors and styling.",
    )
    parser.add_argument(
        "--list-categories",
        action="store_true",
        help="List all categories without accessing the network.",
    )
    parser.add_argument(
        "--url",
        type=str,
        default=DEFAULT_URL,
        help="Read JSON or YAML conference data from a URL (default: %(default)s).",
    )
    return parser.parse_args()


def main() -> None:
    """Main entry point."""
    args = parse_args()

    if args.list_categories:
        list_categories(as_json=args.json)
        return

    conferences = fetch_conferences(args.url)
    now = datetime.now(tz=timezone.utc)
    results = process_conference_deadlines(conferences, now)

    filtered = filter_results(
        results,
        args.conf,
        args.sub,
        args.rank,
        edition_ids=(
            edition.id
            for conference in conferences
            for edition in conference.confs
            if edition.id.endswith(str(edition.year)[-2:])
        ),
    )
    if args.source_tz:
        labels = {zone.casefold() for zone in args.source_tz}
        filtered = [row for row in filtered if row["timezone"].casefold() in labels]
    if args.days is not None:
        filtered = [
            row
            for row in filtered
            if (row["next_deadline"] - now).total_seconds() <= args.days * 86_400
        ]
    filtered = filtered[: args.limit]

    if args.json:
        output_json(filtered, args.tz)
    elif args.details:
        output_table(filtered, now, args.tz, no_color=args.no_color)
    else:
        output_summary(filtered, now, args.tz, no_color=args.no_color)


if __name__ == "__main__":
    main()
