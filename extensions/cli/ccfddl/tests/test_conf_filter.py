import pytest

from ccfddl.fetch import filter_results


@pytest.mark.parametrize(
    ("query", "expected"),
    [
        ("icml26", []),
        ("vldb28", []),
        ("ICML 2026", []),
        ("icml2027", ["icml27"]),
        (" IcMl-28 ", ["icml28"]),
        ("ICML", ["icml27", "icml28"]),
        ("3DV", ["3dv2027"]),
        ("3dv27", ["3dv2027"]),
        ("3dv26", []),
        ("4dv27", []),
        ("IFIP WG 11.9", ["ifip119'27"]),
        ("ifip119'26", []),
    ],
)
def test_conference_names_and_editions(query, expected):
    results = [
        {"title": "ICML", "id": "icml27", "year": 2027},
        {"title": "ICML", "id": "icml28", "year": 2028},
        {"title": "VLDB", "id": "vldb27", "year": 2027},
        {"title": "3DV", "id": "3dv2027", "year": 2027},
        {"title": "IFIP WG 11.9", "id": "ifip119'27", "year": 2027},
    ]
    matches = filter_results(results, [query], None, None)
    assert [item["id"] for item in matches] == expected


@pytest.mark.parametrize("query", [" FSE27 ", "FSE-27", "FSE 27", "FSE 2027"])
def test_exact_id_takes_precedence_over_a_matching_title(query):
    results = [
        {"title": "FSE", "id": "fse27", "year": 2027},
        {"title": "FSE", "id": "iacr-fse27", "year": 2027},
    ]
    assert filter_results(results, [query], None, None) == results[:1]


@pytest.mark.parametrize(
    ("query", "expected"),
    [
        ("AB-C27", ["ab-c27"]),
        ("A-BC27", []),
        ("ABC 27", []),
        ("ABC 2027", []),
        ("ABC", ["ab-c27"]),
    ],
)
def test_colliding_ids_require_the_catalogue_spelling(query, expected):
    results = [{"title": "ABC", "id": "ab-c27", "year": 2027}]
    matches = filter_results(results, [query], None, None, edition_ids=["a-bc27"])
    assert [item["id"] for item in matches] == expected


def test_short_and_full_year_ids_can_belong_to_different_conferences():
    results = [
        {"title": "SEC", "id": "sec27", "year": 2027},
        {"title": "SEC", "id": "sec2027", "year": 2027},
    ]
    assert filter_results(results, ["SEC 27"], None, None) == results[:1]
    assert filter_results(results, ["SEC 2027"], None, None) == results[1:]
    assert filter_results(results, ["SEC"], None, None) == results


def test_multiple_editions_respect_subject_and_rank():
    results = [
        {"title": "ICML", "id": "icml27", "year": 2027, "sub": "AI", "rank": "A"},
        {"title": "ICML", "id": "icml28", "year": 2028, "sub": "AI", "rank": "A"},
        {"title": "VLDB", "id": "vldb27", "year": 2027, "sub": "DB", "rank": "A"},
        {"title": "ALT", "id": "alt2027", "year": 2027, "sub": "AI", "rank": "B"},
    ]
    queries = ["icml26", "ICML2028", "VLDB", "alt27"]
    assert filter_results(results, queries, ["ai"], ["a"]) == [results[1]]
