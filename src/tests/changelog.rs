use crate::changelog::{parse, releases, unreleased};

const SAMPLE: &str = "# Changelog

Preamble text.

## [Unreleased]

### Added

### Fixed

## [1.0.0] - 2026-11-23

First paragraph
continues here.

Second paragraph.

### Added

- First entry
  continued on the next line.
- Second entry

Stray text.

### Fixed

- A fix

[Unreleased]: https://example.com/compare
[1.0.0]: https://example.com/release
";

#[test]
fn the_preamble_and_an_empty_unreleased_are_dropped() {
    let parsed = parse(SAMPLE);

    assert_eq!(parsed.len(), 1);
}

#[test]
fn a_release_header_splits_into_title_and_date() {
    let release = &parse(SAMPLE)[0];

    assert_eq!(release.title, "1.0.0");
    assert_eq!(release.date.as_deref(), Some("2026-11-23"));
}

#[test]
fn a_release_without_a_date_keeps_only_its_title() {
    let parsed = parse("## [Unreleased]\n\n### Added\n\n- Something\n");

    assert_eq!(parsed[0].title, "Unreleased");
    assert_eq!(parsed[0].date, None);
}

#[test]
fn intro_lines_join_into_paragraphs_split_by_blank_lines() {
    let release = &parse(SAMPLE)[0];

    assert_eq!(
        release.intro,
        ["First paragraph continues here.", "Second paragraph."]
    );
}

#[test]
fn entries_belong_to_their_section_and_continuations_are_joined() {
    let sections = &parse(SAMPLE)[0].sections;

    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].heading, "Added");
    assert_eq!(
        sections[0].entries,
        [
            "First entry continued on the next line.",
            "Second entry",
            "Stray text."
        ]
    );
    assert_eq!(sections[1].heading, "Fixed");
    assert_eq!(sections[1].entries, ["A fix"]);
}

#[test]
fn link_reference_lines_are_skipped() {
    let release = &parse(SAMPLE)[0];

    assert!(
        release.sections[1]
            .entries
            .iter()
            .all(|entry| !entry.contains("example.com"))
    );
}

#[test]
fn an_unreleased_release_with_entries_is_found() {
    let parsed = parse("## [Unreleased]\n\n### Added\n\n- Something\n");

    assert_eq!(
        unreleased(&parsed).map(|release| release.sections.len()),
        Some(1)
    );
}

#[test]
fn no_unreleased_release_is_found_when_it_is_empty() {
    let parsed = parse(SAMPLE);

    assert!(unreleased(&parsed).is_none());
}

#[test]
fn the_embedded_changelog_contains_the_first_release() {
    let parsed = releases();

    assert!(parsed.iter().any(|release| release.title == "1.0.0"));
}
