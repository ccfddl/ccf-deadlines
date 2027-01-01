"""Data fetching and processing for CCFDDL.

This module handles fetching conference data from remote sources
and processing deadlines.
"""

import json
import sys
from collections.abc import Iterable
from datetime import datetime
from typing import Any

import requests
import yaml

from ccfddl.models import Conference, get_category_by_sub
from ccfddl.utils import parse_datetime_with_tz

DEFAULT_URL = "https://ccfddl.com/conference/allconf.json"


def extract_alpha_id(with_digits: str) -> str:
    """Extract alphabetic characters from string, converted to lowercase."""
    return "".join(char for char in with_digits.lower() if char.isalpha())


def fetch_conferences(url: str = DEFAULT_URL) -> list[Conference]:
    """Fetch the complete conference list from a JSON or YAML feed."""
    try:
        response = requests.get(url, timeout=30, allow_redirects=True)
        response.raise_for_status()
    except requests.RequestException as e:
        print(f"Error fetching data: {e}", file=sys.stderr)
        sys.exit(1)

    try:
        try:
            data = json.loads(response.content)
        except json.JSONDecodeError:
            data = yaml.safe_load(response.content)
        if not isinstance(data, list) or not all(
            isinstance(item, dict) and isinstance(item.get("confs"), list)
            for item in data
        ):
            raise ValueError("Expected a list of conferences with a 'confs' array.")
        return [Conference.from_dict(item) for item in data]
    except (yaml.YAMLError, ValueError, TypeError, AttributeError) as e:
        print(f"Error parsing conference data: {e}", file=sys.stderr)
        sys.exit(1)


def _parse_upcoming(
    raw_deadline: str | None, timezone_str: str, now: datetime
) -> datetime | None:
    """Parse a deadline string and return it only if it is in the future."""
    if not raw_deadline or raw_deadline == "TBD":
        return None
    try:
        # YAML can decode an unquoted timestamp as a datetime.
        dt = parse_datetime_with_tz(str(raw_deadline), timezone_str)
        return dt if dt > now else None
    except ValueError:
        return None


def process_conference_deadlines(
    conferences: list[Conference], now: datetime
) -> list[dict[str, Any]]:
    """Process conferences and extract upcoming deadlines."""
    results: list[dict[str, Any]] = []

    for conf in conferences:
        base_info = {
            "title": conf.title,
            "description": conf.description,
            "sub": conf.sub,
            "rank": conf.rank.ccf,
            "dblp": conf.dblp,
        }

        for conf_year in conf.confs:
            best_next: datetime | None = None
            best_abs: datetime | None = None
            best_ddl: datetime | None = None
            best_comment: str | None = None

            for timeline in conf_year.timeline:
                cur_abs = _parse_upcoming(
                    timeline.abstract_deadline, conf_year.timezone, now
                )
                cur_ddl = _parse_upcoming(timeline.deadline, conf_year.timezone, now)

                candidates = [d for d in (cur_abs, cur_ddl) if d is not None]
                if not candidates:
                    continue

                round_next = min(candidates)
                if best_next is None or round_next < best_next:
                    best_next = round_next
                    best_abs = cur_abs
                    best_ddl = cur_ddl
                    best_comment = timeline.comment

            if best_next is not None:
                category = get_category_by_sub(conf.sub)
                result = {
                    **base_info,
                    "year": conf_year.year,
                    "id": conf_year.id,
                    "link": conf_year.link,
                    "abstract_deadline": best_abs,
                    "abstract_deadline_str": (
                        best_abs.strftime("%Y-%m-%d %H:%M:%S %Z")
                        if best_abs is not None
                        else None
                    ),
                    "deadline": best_ddl,
                    "deadline_str": (
                        best_ddl.strftime("%Y-%m-%d %H:%M:%S %Z")
                        if best_ddl is not None
                        else None
                    ),
                    "next_deadline": best_next,
                    "comment": best_comment,
                    "timezone": conf_year.timezone,
                    "date": str(conf_year.date),
                    "place": conf_year.place,
                    "subname": category.name if category else conf.sub,
                    "subname_en": category.name_en if category else conf.sub,
                }
                results.append(result)

    results.sort(key=lambda x: x["next_deadline"])
    return results


def _conf_key(value: str) -> str:
    return "".join(char for char in value.lower() if char.isalnum())


def _matches_conf(
    item: dict[str, Any],
    exact_ids: set[str],
    aliases: set[str],
) -> bool:
    if item["id"].strip().lower() in exact_ids:
        return True
    if not aliases:
        return False

    # Only the edition suffix is optional. Names like 3DV retain their digits.
    year = str(item["year"])
    short_year = year[-2:]
    conf_id = _conf_key(item["id"])
    suffix = year if conf_id.endswith(year) else short_year
    for name in (conf_id.removesuffix(suffix), _conf_key(item["title"])):
        if name in aliases or extract_alpha_id(name) in aliases:
            return True
        if name + year in aliases or name + short_year in aliases:
            return True
    return False


def filter_results(
    results: list[dict[str, Any]],
    conf_filter: list[str] | None,
    sub_filter: list[str] | None,
    rank_filter: list[str] | None,
    *,
    edition_ids: Iterable[str] = (),
) -> list[dict[str, Any]]:
    """Apply filters to results."""
    filtered = []

    if conf_filter:
        tokens = {token.strip().lower() for token in conf_filter if token.strip()}
        exact_ids = tokens.intersection(item["id"].strip().lower() for item in results)
        # An expired ID must not resolve to a different conference with the same title.
        exact_ids.update(
            tokens.intersection(key.strip().lower() for key in edition_ids)
        )
        aliases = {_conf_key(token) for token in tokens - exact_ids}
        aliases.discard("")
    sub_filter_lower = [f.lower() for f in sub_filter] if sub_filter else None
    rank_filter_lower = [f.lower() for f in rank_filter] if rank_filter else None

    for item in results:
        if conf_filter and not _matches_conf(item, exact_ids, aliases):
            continue
        if sub_filter_lower and extract_alpha_id(item["sub"]) not in sub_filter_lower:
            continue
        if rank_filter_lower and item["rank"].lower() not in rank_filter_lower:
            continue
        filtered.append(item)

    return filtered
