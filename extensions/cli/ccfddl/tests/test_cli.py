"""These tests exercise the command with a fixed clock and a simulated feed."""

import json
import os
import re
import runpy
from datetime import datetime, timedelta, timezone
from functools import partial
from unittest.mock import patch
from xml.etree import ElementTree

import pytest
import requests
from icalendar import Calendar
from termcolor import colored

from ccfddl.__main__ import main
from ccfddl.output import format_colored_duration
from ccfddl.utils import parse_datetime_with_tz


def conference(name, zone, paper, abstract=None):
    return {
        "title": name,
        "rank": {"ccf": "A"},
        "sub": "AI",
        "confs": [
            {
                "id": f"{name.lower()}27",
                "year": 2027,
                "link": f"https://example.org/{name}",
                "timezone": zone,
                "timeline": [{"abstract_deadline": abstract, "deadline": paper}],
            }
        ],
    }


@pytest.fixture
def feed():
    data = [
        conference("Later", "UTC", "2027-03-28 00:00:01"),
        conference("Both", "AoE", "2027-03-28 11:59:59", "2027-03-27 12:00:00"),
        conference("First", "UTC", "2027-03-27 00:00:01"),
        conference("Expired", "UTC", "2027-03-27 00:00:00"),
    ]
    with (
        patch("ccfddl.fetch.requests.get") as get,
        patch("ccfddl.__main__.datetime") as clock,
    ):
        clock.now.return_value = datetime(2027, 3, 27, tzinfo=timezone.utc)
        get.return_value.content = json.dumps(data).encode()
        yield get


def run_cli(*args):
    with patch("sys.argv", ["ccfddl", *args]):
        main()


def test_rolling_window_includes_exact_end_and_keeps_paired_paper(feed, capsys):
    run_cli("--days", "1", "--json")
    feed.assert_called_once_with(
        "https://ccfddl.com/conference/allconf.json", timeout=30, allow_redirects=True
    )
    results = json.loads(capsys.readouterr().out)
    assert [row["title"] for row in results] == ["First", "Both"]
    assert results[1]["deadline"] == "2027-03-28 11:59:59 UTC-12:00"
    assert results[1]["timezone"] == "AoE"
    assert "source_timezone" not in results[1]


def test_limit_follows_filtering_and_sorting(feed, capsys):
    run_cli("--source-tz", "aoe", "--limit", "1", "--tz", "Europe/Berlin", "--json")
    (result,) = json.loads(capsys.readouterr().out)
    assert result["source_timezone"] == "AoE"
    assert result["timezone"] == "Europe/Berlin"
    assert result["abstract_deadline"] == "2027-03-28T01:00:00+01:00"
    assert result["deadline"] == "2027-03-29T01:59:59+02:00"

    run_cli("--source-tz", "UTC", "AoE", "--limit", "1", "--json")
    (first,) = json.loads(capsys.readouterr().out)
    assert first["title"] == "First"
    assert first["abstract_deadline"] is None


@pytest.mark.parametrize("columns", [40, 72, 100, 160])
def test_details_show_exact_times_and_links_without_wrapping(feed, capsys, columns):
    with patch(
        "ccfddl.output.get_terminal_size", return_value=os.terminal_size((columns, 24))
    ):
        args = ["--conf", "Both", "--timezone", "UTC+8", "--details"]
        with patch("ccfddl.output.colored", partial(colored, force_color=True)):
            run_cli(*args)
            ansi = capsys.readouterr().out
            run_cli(*args, "--no-color")
            output = capsys.readouterr().out
    assert "\033[" in ansi and "\033[" not in output
    assert re.sub(r"\033\[[0-9;]*m", "", ansi) == output
    assert output.count("UTC+08:00") == 1
    assert "Abstract" in output and "2027-03-28 08:00:00" in output
    assert "Paper" in output and "2027-03-29 07:59:59" in output
    assert "https://example.org/Both" in output
    assert max(map(len, output.splitlines())) <= columns
    assert ("Conference" in output) == (columns >= 100)


def test_terminal_labels_each_offset_across_clock_changes(feed, capsys):
    run_cli("--conf", "Both", "--tz", "Europe/Berlin", "--details", "--no-color")
    output = capsys.readouterr().out
    assert "Europe/Berlin" in output
    assert "2027-03-28 01:00:00 +0100" in output
    assert "2027-03-29 01:59:59 +0200" in output


@pytest.mark.parametrize("columns", [40, 64, 80, 134])
def test_summary_keeps_one_countdown_per_edition(feed, capsys, columns):
    with patch(
        "ccfddl.output.get_terminal_size", return_value=os.terminal_size((columns, 24))
    ):
        args = ["--tz", "UTC+8", "--days", "1"]
        with patch("ccfddl.output.colored", partial(colored, force_color=True)):
            run_cli(*args)
            ansi = capsys.readouterr().out
            run_cli(*args, "--no-color")
            output = capsys.readouterr().out
    assert re.sub(r"\033\[[0-9;]*m", "", ansi) == output
    assert "https://" not in output and "2027-03-29" not in output
    assert output.count("UTC+08:00") == 1
    assert "1s" in output and "1d 00h" in output
    lines = output.splitlines()
    assert max(map(len, lines)) <= columns
    if columns == 40:
        assert len(lines) == 5
        assert "First 2027" in lines[1] and "Paper" in lines[2]
        assert "Both 2027" in lines[3] and "Abstract" in lines[4]
    else:
        assert len(lines) == 5
        assert "First 2027" in lines[3] and "Paper" in lines[3]
        assert "Both 2027" in lines[4] and "Abstract" in lines[4]
        assert lines[3].index("Paper") == lines[4].index("Abstract")
        assert lines[3].index("2027-03-27") == lines[4].index("2027-03-28")
        assert ("CCF" in lines[1]) == (columns >= 80)


def test_summary_labels_ties_and_preserves_distinct_offsets(feed, capsys):
    timestamp = "2027-03-27 18:00:00"
    records = [
        conference("Tie", "UTC", timestamp, timestamp),
        conference("After", "UTC", "2027-03-28 02:00:00"),
    ]
    feed.return_value.content = json.dumps(records).encode()
    run_cli("--tz", "Europe/Berlin", "--no-color")
    output = capsys.readouterr().out
    assert "Both" in output and output.count("2027-03-27 19:00:00 +0100") == 1
    assert "2027-03-28 04:00:00 +0200" in output


@pytest.mark.parametrize(
    "hours,color,attribute",
    [
        (23, "red", "bold"),
        (24, "yellow", "bold"),
        (167, "yellow", "bold"),
        (168, None, "dark"),
    ],
)
def test_urgency_colors(hours, color, attribute):
    now = datetime(2027, 1, 1, tzinfo=timezone.utc)
    deadline = now + timedelta(hours=hours)
    plain = format_colored_duration(deadline, now, no_color=True)
    with patch("ccfddl.output.colored", partial(colored, force_color=True)):
        actual = format_colored_duration(deadline, now)
    assert actual == colored(plain, color, attrs=[attribute], force_color=True)


def test_pacific_offsets_change_at_the_correct_hour():
    before = parse_datetime_with_tz("2027-03-14 01:59:59", "PT")
    after = parse_datetime_with_tz("2027-03-14 03:00:00", "PT")
    assert (after - before).total_seconds() == 1


@pytest.mark.parametrize(
    ("query", "expected"),
    [
        ("fse27", []),
        ("FSE-27", []),
        ("FSE 27", []),
        ("FSE 2027", []),
        ("FSE", ["iacr-fse27"]),
        ("IACR FSE 27", ["iacr-fse27"]),
    ],
)
def test_expired_id_does_not_match_another_conference_with_the_same_title(
    feed, capsys, query, expected
):
    expired = conference("FSE", "AoE", "2026-10-03 23:59:59")
    upcoming = conference("FSE", "AoE", "2027-04-01 23:59:59")
    upcoming["confs"][0]["id"] = "iacr-fse27"
    feed.return_value.content = json.dumps([expired, upcoming]).encode()
    run_cli("--conf", query, "--json")
    assert [row["id"] for row in json.loads(capsys.readouterr().out)] == expected


@pytest.mark.parametrize(
    "flag,value",
    [
        ("--limit", "0"),
        ("--days", "-1"),
        ("--days", "1.5"),
        ("--tz", "Wrong/City"),
        ("--tz", "UTC+24"),
    ],
)
def test_invalid_options_fail_before_fetching(feed, capsys, flag, value):
    with pytest.raises(SystemExit) as exc:
        run_cli(flag, value)
    assert exc.value.code == 2
    assert flag in capsys.readouterr().err
    feed.assert_not_called()


def test_category_json_is_available_offline(feed, capsys):
    run_cli("--list-categories", "--json")
    assert "NW" in [item["sub"] for item in json.loads(capsys.readouterr().out)]
    feed.assert_not_called()


def test_custom_yaml_feed_with_unquoted_timestamp(feed, capsys):
    feed.return_value.content = b"""
- title: Test
  confs:
    - year: 2027
      id: test27
      timezone: UTC
      date: 2027-09-10
      timeline:
        - deadline: 2027-03-27 10:00:00
"""
    run_cli("--url", "https://example.org/list.yml", "--tz", "AoE", "--json")
    assert feed.call_args.args[0] == "https://example.org/list.yml"
    (result,) = json.loads(capsys.readouterr().out)
    assert result["deadline"] == "2027-03-26T22:00:00-12:00"
    assert result["date"] == "2027-09-10"


@pytest.mark.parametrize(
    "content", [b"<html>not a feed</html>", b"confs: [", b"[null]", b""]
)
def test_invalid_feed_is_not_an_empty_search(feed, capsys, content):
    feed.return_value.content = content
    with pytest.raises(SystemExit) as exc:
        run_cli("--json")
    assert exc.value.code == 1
    output = capsys.readouterr()
    assert output.out == ""
    assert "Error parsing conference data" in output.err


def test_http_error_is_reported_on_stderr(feed, capsys):
    feed.return_value.raise_for_status.side_effect = requests.HTTPError("503")
    with pytest.raises(SystemExit) as exc:
        run_cli("--json")
    assert exc.value.code == 1
    output = capsys.readouterr()
    assert not output.out
    assert "503" in output.err


def test_feed_modules_write_both_languages_and_category_variants(tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    directory = tmp_path / "conference"
    (directory / "AI").mkdir(parents=True)
    (directory / "types.yml").write_text("- {sub: AI, name: AI}\n", encoding="utf-8")
    record = conference("Example", "UTC", "2027-03-28 00:00:00")
    record.update(description="Example conference", dblp="example")
    record["confs"][0].update(date="July 2027", place="Berlin")
    del record["confs"][0]["timeline"][0]["abstract_deadline"]
    (directory / "AI" / "example.yml").write_text(
        json.dumps([record]), encoding="utf-8"
    )
    for converter in ("convert_to_ical", "convert_to_rss"):
        with patch("sys.argv", [converter, "--output-dir", "feeds"]):
            runpy.run_module(f"ccfddl.{converter}", run_name="__main__")
    assert (tmp_path / "public/conference/deadline_events.json").is_file()
    for lang in ("zh", "en"):
        for suffix in ("", "_AI"):
            xml = ElementTree.parse(f"feeds/deadlines_{lang}{suffix}.xml")
            assert xml.findtext("channel/language").startswith(lang)
            assert len(xml.findall("channel/item")) == 1
            ics = tmp_path / f"feeds/deadlines_{lang}{suffix}.ics"
            assert len(Calendar.from_ical(ics.read_bytes()).walk("VEVENT")) == 1
