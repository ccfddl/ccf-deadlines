"""These helpers format conference results for the terminal and JSON consumers."""

import json
from datetime import datetime, timedelta, tzinfo
from functools import partial
from shutil import get_terminal_size
from typing import Any

from tabulate import tabulate
from termcolor import colored

from ccfddl.models import CATEGORIES
from ccfddl.utils import format_duration


def _urgency(text: str, days: int, no_color: bool) -> str:
    if days < 1:
        return colored(text, "red", attrs=["bold"], no_color=no_color)
    if days < 7:
        return colored(text, "yellow", attrs=["bold"], no_color=no_color)
    return colored(text, attrs=["dark"], no_color=no_color)


def format_colored_duration(
    ddl_time: datetime, now: datetime, *, no_color: bool = False
) -> str:
    """Reserve warning colors for the final week before a deadline."""
    duration = format_duration(ddl_time, now)
    days = (ddl_time - now).days
    return _urgency(duration.lstrip("0") if days else duration, days, no_color)


def _time_left(delta: timedelta) -> str:
    hours, seconds = divmod(delta.seconds, 3600)
    minutes, seconds = divmod(seconds, 60)
    if delta.days:
        return f"{delta.days}d {hours:02}h"
    if hours:
        return f"{hours}h {minutes:02}m"
    if minutes:
        return f"{minutes}m {seconds:02}s"
    return f"{seconds}s" if seconds else "<1s"


def _zone_label(
    results: list[dict[str, Any]], tz: tzinfo | None, fields: tuple[str, ...]
) -> tuple[str, bool]:
    # A single query may include deadlines on both sides of a clock change.
    offsets = {
        dt.astimezone(tz).strftime("%z")
        for item in results
        for key in fields
        if (dt := item.get(key)) is not None
    }
    zone = str(tz or "Local time")
    if len(offsets) == 1:
        raw = next(iter(offsets))
        offset = "UTC" if raw == "+0000" else f"UTC{raw[:3]}:{raw[3:]}"
        if offset != zone:
            zone += f" ({offset})"
    return zone, len(offsets) > 1


def _print_if_fits(
    rows: list[list[str]], headers: list[str], width: int, no_color: bool
) -> bool:
    table = tabulate(rows, headers=headers, tablefmt="simple", disable_numparse=True)
    # The unstyled rule gives the display width even when cells contain ANSI codes.
    heading, rule, body = table.split("\n", 2)
    if len(rule) > width:
        return False
    print(colored(heading, attrs=["bold"], no_color=no_color))
    print(colored("─" * len(rule), attrs=["dark"], no_color=no_color))
    print(body)
    return True


def output_summary(
    results: list[dict[str, Any]],
    now: datetime,
    tz: tzinfo | None = None,
    *,
    no_color: bool = False,
) -> None:
    """Keep the next submission and its countdown in fixed columns."""
    if not results:
        print("No upcoming deadlines found.")
        return

    width = get_terminal_size().columns
    style = partial(colored, no_color=no_color)
    muted = partial(style, attrs=["dark"])
    zone, show_offset = _zone_label(results, tz, ("next_deadline",))
    rows = []
    for item in results:
        deadline = item["next_deadline"]
        if deadline == item["abstract_deadline"] == item["deadline"]:
            kind = "Both"
        elif deadline == item["abstract_deadline"]:
            kind = "Abstract"
        else:
            kind = "Paper"
        delta = deadline - now
        local = deadline.astimezone(tz)
        stamp = f"{local:%Y-%m-%d %H:%M:%S}"
        if show_offset:
            stamp += muted(f" {local:%z}")
        rows.append(
            [
                style(item["title"], "cyan", attrs=["bold"])
                + " "
                + muted(item["year"]),
                _urgency(_time_left(delta), delta.days, no_color),
                kind,
                stamp,
                muted(item["rank"]),
                muted(item["sub"]),
            ]
        )

    headers = ["Conference", "Time left", "Next", "Deadline", "CCF", "Area"]
    print(muted(zone))
    if _print_if_fits(rows, headers, width, no_color):
        return
    if _print_if_fits([row[:4] for row in rows], headers[:4], width, no_color):
        return

    for title, remaining, kind, stamp, _, _ in rows:
        print(f"{title}   {remaining} left")
        print(f"  {kind:8}  {stamp}")


def output_table(
    results: list[dict[str, Any]],
    now: datetime,
    tz: tzinfo | None = None,
    *,
    no_color: bool = False,
) -> None:
    """Show exact deadlines and countdowns for each selected submission round."""
    if not results:
        print("No upcoming deadlines found.")
        return

    width = get_terminal_size().columns
    style = partial(colored, no_color=no_color)
    muted = partial(style, attrs=["dark"])
    zone, show_offset = _zone_label(results, tz, ("abstract_deadline", "deadline"))

    count = f"{len(results)} upcoming edition{'s' if len(results) != 1 else ''}"
    badge = " CCFDDL "
    brand = style(badge, "cyan", attrs=["reverse", "bold"])
    separator = "  ·  " if len(f"{badge}  {count}  ·  {zone}") <= width else "\n"
    print(f"{brand}  {style(count, attrs=['bold'])}{separator}{zone}\n")

    def deadline_cell(deadline: datetime | None, missing: str) -> str:
        if deadline is None:
            return muted(missing)
        local = deadline.astimezone(tz)
        stamp = f"{local:%Y-%m-%d %H:%M:%S}"
        if show_offset:
            stamp += muted(f" {local:%z}")
        remaining = format_colored_duration(deadline, now, no_color=no_color)
        return f"{stamp}\n{remaining} {muted('left')}"

    rows = []
    for item in results:
        title = style(item["title"], "cyan", attrs=["bold"]) + f" {item['year']}"
        rank = f"CCF {item['rank']}"
        if item["rank"] == "A":
            rank = style(rank, "green")
        elif item["rank"] == "N":
            rank = muted(rank)
        meta = f"{item['sub']}{muted(' · ')}{rank}"
        rows.append(
            [
                f"{title}\n{meta}",
                deadline_cell(item.get("abstract_deadline"), "-"),
                deadline_cell(item.get("deadline"), "TBD"),
                muted(item["link"]),
            ]
        )

    headers = ["Conference", "Abstract", "Paper", "Website"]
    if _print_if_fits(rows, headers, width, no_color):
        return

    gap = "  " if width >= 60 else "\n            "
    for index, (conference, abstract, paper, link) in enumerate(rows):
        if index:
            print()
        print(conference.replace("\n", "   "))
        for label, cell in (("Abstract", abstract), ("Paper", paper)):
            if label == "Abstract" and "\n" not in cell:
                continue
            value = cell.replace("\n", gap)
            print(f"  {muted(label.ljust(8))}  {value}")
        print(f"  {link}")


def output_json(results: list[dict[str, Any]], tz: tzinfo | None = None) -> None:
    """Keep the original JSON timestamps unless a display zone was requested."""
    output = []
    for item in results:
        record = {
            "title": item["title"],
            "year": item["year"],
            "id": item["id"],
            "sub": item["sub"],
            "subname": item["subname"],
            "subname_en": item["subname_en"],
            "rank": item["rank"],
            "abstract_deadline": item.get("abstract_deadline_str"),
            "deadline": item.get("deadline_str"),
            "comment": item.get("comment"),
            "timezone": item["timezone"],
            "date": item["date"],
            "place": item["place"],
            "link": item["link"],
            "dblp": item["dblp"],
        }
        if tz is not None:
            record["source_timezone"] = item["timezone"]
            record["timezone"] = str(tz)
            for key in ("abstract_deadline", "deadline"):
                if deadline := item.get(key):
                    record[key] = deadline.astimezone(tz).isoformat()
        output.append(record)
    print(json.dumps(output, indent=2, ensure_ascii=False))


def list_categories(*, as_json: bool = False) -> None:
    """Print all available categories."""
    if as_json:
        print(
            json.dumps(
                [cat.to_dict() for cat in CATEGORIES], indent=2, ensure_ascii=False
            )
        )
        return
    print("Available Categories:")
    print("-" * 60)
    for cat in CATEGORIES:
        print(f"  {cat.sub:4s} | {cat.name_en:30s} | {cat.name}")
    print("-" * 60)
    print(f"Total: {len(CATEGORIES)} categories")
