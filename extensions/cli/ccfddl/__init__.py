"""CCFDDL CLI - Conference Deadline Tracker."""

__version__ = "0.2.0"
__author__ = "0x4f5da2"

from ccfddl.fetch import (
    extract_alpha_id,
    fetch_conferences,
    filter_results,
    process_conference_deadlines,
)
from ccfddl.models import (
    CATEGORIES,
    VALID_SUBS,
    Category,
    Conference,
    ConferenceYear,
    Rank,
    Timeline,
    get_all_subs,
    get_category_by_sub,
    is_valid_sub,
)
from ccfddl.output import (
    format_colored_duration,
    list_categories,
    output_json,
    output_table,
)
from ccfddl.utils import (
    format_duration,
    get_timezone,
    load_mapping,
    parse_datetime_with_tz,
    reverse_index,
)

__all__ = [
    "CATEGORIES",
    "VALID_SUBS",
    "Category",
    "Conference",
    "ConferenceYear",
    "Rank",
    "Timeline",
    "__author__",
    "__version__",
    "extract_alpha_id",
    "fetch_conferences",
    "filter_results",
    "format_colored_duration",
    "format_duration",
    "get_all_subs",
    "get_category_by_sub",
    "get_timezone",
    "is_valid_sub",
    "list_categories",
    "load_mapping",
    "output_json",
    "output_table",
    "parse_datetime_with_tz",
    "process_conference_deadlines",
    "reverse_index",
]
