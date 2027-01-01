import json
import re
import uuid
from collections import defaultdict
from datetime import date, datetime, timedelta, timezone
from itertools import combinations
from pathlib import Path

import yaml
from icalendar import Calendar, Event, Timezone, TimezoneStandard


# 中英类别映射表
def load_mapping(path: str = "conference/types.yml"):
    with open(path, encoding="utf-8") as f:
        types = yaml.safe_load(f)
    if types is None:
        return {}
    SUB_MAPPING = {}
    for types_data in types:
        SUB_MAPPING[types_data["sub"]] = types_data["name"]
    return SUB_MAPPING


def nth_sunday(year: int, month: int, n: int) -> date:
    """返回该年月的第n个星期日"""
    first = date(year, month, 1)
    # date.weekday(): Monday=0 ... Sunday=6
    return first + timedelta(days=(6 - first.weekday()) % 7 + 7 * (n - 1))


def is_us_dst(day: date) -> bool:
    """美国夏令时区间: 3月第2个星期日 至 11月第1个星期日"""
    return nth_sunday(day.year, 3, 2) <= day < nth_sunday(day.year, 11, 1)


def get_timezone(tz_str: str, on_date: date | None = None) -> timezone:
    """将时区字符串转换为datetime.timezone对象

    PT (美国太平洋时间) 会随夏令时变化: 夏令时为 UTC-7, 其余为 UTC-8。
    未提供 on_date 时按标准时间 UTC-8 处理。
    """
    if tz_str == "AoE":
        return timezone(timedelta(hours=-12))
    if tz_str == "UTC":
        return timezone.utc
    if tz_str == "PT":
        if on_date is not None and is_us_dst(on_date):
            return timezone(timedelta(hours=-7))
        return timezone(timedelta(hours=-8))
    match = re.match(r"UTC([+-])(\d{1,2})$", tz_str)
    if not match:
        raise ValueError(f"无效的时区格式: {tz_str}")
    sign, hours = match.groups()
    offset = int(hours) if sign == "+" else -int(hours)
    return timezone(timedelta(hours=offset))


def create_vtimezone(tz: timezone) -> Timezone:
    """创建VTIMEZONE组件"""
    tz_offset = tz.utcoffset(datetime.now())
    offset_hours = tz_offset.total_seconds() // 3600
    tzid = f"UTC{offset_hours:+03.0f}:00"

    vtz = Timezone()
    vtz.add("TZID", tzid)

    std = TimezoneStandard()
    std.add("DTSTART", datetime(1970, 1, 1))
    std.add("TZOFFSETFROM", timedelta(hours=offset_hours))
    std.add("TZOFFSETTO", timedelta(hours=offset_hours))
    std.add("TZNAME", tzid)

    vtz.add_component(std)
    return vtz


def convert_to_ical(
    file_paths: list[str],
    output_path: str,
    lang: str = "en",
    SUB_MAPPING: dict[str, str] | None = None,
):
    if SUB_MAPPING is None:
        SUB_MAPPING = {}
    cal = Calendar()
    cal.add("prodid", "-//会议截止日历//ccfddl.com//")
    cal.add("version", "2.0")

    added_tzids = set()
    for file_path in file_paths:
        with open(file_path, "r", encoding="utf-8") as f:
            conferences = yaml.safe_load(f)

        for conf_data in conferences:
            title = conf_data["title"]
            sub = conf_data["sub"]
            sub_chinese = SUB_MAPPING.get(sub, sub)
            rank = conf_data["rank"]
            dblp = conf_data["dblp"]

            for conf in conf_data["confs"]:
                year = conf["year"]
                link = conf["link"]
                timeline = conf["timeline"]
                timezone_str = conf["timezone"]
                place = conf["place"]
                date = conf["date"]

                for round_index, entry in enumerate(timeline):
                    try:
                        get_timezone(timezone_str)
                    except ValueError:
                        continue

                    # 收集所有需要处理的截止日期
                    deadlines_to_process = []

                    if "abstract_deadline" in entry:
                        deadlines_to_process.append(
                            (
                                "Abstract Deadline",
                                entry["abstract_deadline"],
                            )
                        )

                    if "deadline" in entry:
                        deadlines_to_process.append(
                            ("Deadline", entry["deadline"])
                        )

                    if "rebuttal_deadline" in entry:
                        deadlines_to_process.append(
                            (
                                "Rebuttal Submission",
                                entry["rebuttal_deadline"],
                            )
                        )

                    if "decision_deadline" in entry:
                        deadlines_to_process.append(
                            (
                                "Final Decisions",
                                entry["decision_deadline"],
                            )
                        )

                    # 如果没有任何截止日期，跳过
                    if not deadlines_to_process:
                        continue

                    # 处理每个截止日期
                    for deadline_type, deadline_str in deadlines_to_process:
                        if deadline_str == "TBD":
                            continue  # 忽略待定日期

                        # 解析日期和时间
                        is_all_day = False
                        try:
                            deadline_dt = datetime.strptime(
                                deadline_str, "%Y-%m-%d %H:%M:%S"
                            )
                        except ValueError:
                            try:
                                deadline_dt = datetime.strptime(
                                    deadline_str, "%Y-%m-%d"
                                )
                                is_all_day = True
                            except ValueError:
                                continue  # 无效日期格式

                        # 按截止日期解析时区 (PT 需要按日期判断夏令时)
                        tz = get_timezone(timezone_str, deadline_dt.date())

                        # 添加VTIMEZONE组件
                        tz_offset = tz.utcoffset(datetime.now())
                        offset_hours = tz_offset.total_seconds() // 3600
                        tzid = f"UTC{offset_hours:+03.0f}:00"

                        if tzid not in added_tzids:
                            vtz = create_vtimezone(tz)
                            cal.add_component(vtz)
                            added_tzids.add(tzid)

                        # 创建事件对象
                        event = Event()
                        event.add(
                            "uid",
                            uuid.uuid5(
                                uuid.NAMESPACE_URL,
                                f"ccfddl:{conf['id']}:{round_index}:{deadline_type}",
                            ),
                        )
                        event.add("X-CCFDDL-ID", conf["id"])
                        event.add("X-CCFDDL-CONFERENCE", f"{title} {year}")
                        event.add("dtstamp", datetime.now(tz))

                        # 处理时间字段
                        if is_all_day:
                            event.add("dtstart", deadline_dt.date())
                            event.add("dtend", (deadline_dt + timedelta(days=1)).date())
                        else:
                            aware_dt = deadline_dt.replace(tzinfo=tz)
                            event.add("dtstart", aware_dt)
                            event.add("dtend", aware_dt + timedelta(minutes=1))

                        # 两种订阅语言都使用英文事件标题；说明保留所选语言。
                        summary = f"{title} {year} {deadline_type}"

                        # 添加注释信息
                        if "comment" in entry:
                            summary += f" [{entry['comment']}]"
                        event.add("summary", summary)

                        # 构建详细描述
                        level_desc = [
                            f"CCF {rank['ccf']}" if rank["ccf"] != "N" else None,
                            f"CORE {rank['core']}"
                            if rank.get("core", "N") != "N"
                            else None,
                            f"THCPL {rank['thcpl']}"
                            if rank.get("thcpl", "N") != "N"
                            else None,
                        ]
                        level_desc = [line for line in level_desc if line]
                        if len(level_desc) > 0:
                            level_desc = ", ".join(level_desc)
                        else:
                            level_desc = None
                        if lang == "en":
                            description = [
                                f"{conf_data['description']}",
                                f"🗓️ Date: {date}",
                                f"📍 Location: {place}",
                                f"⏰ Original Deadline ({timezone_str}): {deadline_str}",
                                f"Category: {sub_chinese} ({sub})",
                                level_desc,
                                f"Conference Website: {link}",
                                f"DBLP Index: https://dblp.org/db/conf/{dblp}",
                            ]
                        else:
                            description = [
                                f"{conf_data['description']}",
                                f"🗓️ 会议时间: {date}",
                                f"📍 会议地点: {place}",
                                f"⏰ 原始截止时间 ({timezone_str}): {deadline_str}",
                                f"分类: {sub_chinese} ({sub})",
                                level_desc,
                                f"会议官网: {link}",
                                f"DBLP索引: https://dblp.org/db/conf/{dblp}",
                            ]
                        description = [line for line in description if line]
                        event.add("description", "\n".join(description))

                        # 添加其他元信息
                        event.add("location", place)
                        event.add("url", link)

                        cal.add_component(event)

    # 写入输出文件
    with open(output_path, "wb") as f:
        f.write(cal.to_ical())


def write_deadline_events_index(calendar_path: str, output_path: str):
    """Expose the same parsed deadline instants to the email reminder Worker."""
    calendar = Calendar.from_ical(Path(calendar_path).read_bytes())
    events = []
    for event in calendar.walk("VEVENT"):
        start = event.decoded("DTSTART")
        all_day = isinstance(start, date) and not isinstance(start, datetime)
        if all_day:
            deadline_at = datetime.combine(start, datetime.min.time(), timezone.utc)
        else:
            deadline_at = start.astimezone(timezone.utc)
        events.append(
            {
                "id": str(event["X-CCFDDL-ID"]),
                "conference": str(event["X-CCFDDL-CONFERENCE"]),
                "uid": str(event["UID"]),
                "title": str(event["SUMMARY"]),
                "deadline_at": deadline_at.isoformat().replace("+00:00", "Z"),
                "all_day": all_day,
                "url": str(event.get("URL", "")),
            }
        )
    events.sort(key=lambda item: (item["deadline_at"], item["id"], item["uid"]))
    Path(output_path).parent.mkdir(parents=True, exist_ok=True)
    Path(output_path).write_text(
        json.dumps(events, ensure_ascii=False, separators=(",", ":")), encoding="utf-8"
    )


def add_index_entry(index, key: str, file_path: str):
    index[key].add(file_path)


def reverse_index(file_paths: list[str], subs: list[str]):
    index = defaultdict(set)

    for file_path in file_paths:
        with open(file_path, "r", encoding="utf-8") as f:
            conferences = yaml.safe_load(f)

        if conferences is None:
            continue

        for conf_data in conferences:
            sub = conf_data["sub"]
            rank = conf_data["rank"]
            ccf_rank = rank.get("ccf", "N")
            core_rank = rank.get("core", "N")
            thcpl_rank = rank.get("thcpl", "N")
            rank_keys = [
                f"ccf_{ccf_rank}",
                f"core_{core_rank}",
                f"thcpl_{thcpl_rank}",
            ]

            add_index_entry(index, sub, file_path)

            for size in range(1, len(rank_keys) + 1):
                for combo in combinations(rank_keys, size):
                    key = "_".join(combo)
                    add_index_entry(index, key, file_path)
                    add_index_entry(index, f"{key}_{sub}", file_path)

    return {key: sorted(paths) for key, paths in index.items()}


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Generate conference calendar feeds")
    parser.add_argument("--output-dir", type=Path, default=Path("."))
    output_dir = parser.parse_args().output_dir
    from xlin import element_mapping, ls

    output_dir.mkdir(parents=True, exist_ok=True)
    SUB_MAPPING = load_mapping("conference/types.yml")
    paths = ls("conference", filter=lambda f: f.suffix == ".yml" and f.name != "types.yml")
    index = reverse_index(paths, list(SUB_MAPPING.keys()))
    for lang in ["zh", "en"]:
        convert_to_ical(paths, str(output_dir / f"deadlines_{lang}.ics"), lang, SUB_MAPPING)
        if lang == "en":
            write_deadline_events_index(
                str(output_dir / "deadlines_en.ics"), "public/conference/deadline_events.json"
            )

        def write_variant(key, lang=lang):
            convert_to_ical(
                index[key],
                str(output_dir / f"deadlines_{lang}_{key.replace('*', 'star')}.ics"),
                lang,
                SUB_MAPPING,
            )
            # xlin expects a success flag and a result from each worker.
            return True, None

        element_mapping(index.keys(), write_variant, thread_pool_size=8)
    print("转换完成")
