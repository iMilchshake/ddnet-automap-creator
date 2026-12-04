const CHANGELOG: &str = include_str!("../CHANGELOG.md");
const RELEASE_PREFIX: &str = "## ";
const SECTION_PREFIX: &str = "### ";
const BULLET_PREFIX: &str = "- ";
const DATE_SEPARATOR: &str = " - ";
const UNRELEASED_TITLE: &str = "Unreleased";

pub struct Release {
    pub title: String,
    pub date: Option<String>,
    pub intro: Vec<String>,
    pub sections: Vec<Section>,
}

pub struct Section {
    pub heading: String,
    pub entries: Vec<String>,
}

pub fn releases() -> Vec<Release> {
    parse(CHANGELOG)
}

pub fn unreleased(releases: &[Release]) -> Option<&Release> {
    releases
        .iter()
        .find(|release| release.title == UNRELEASED_TITLE)
}

pub fn parse(text: &str) -> Vec<Release> {
    let mut releases: Vec<Release> = Vec::new();
    let mut after_blank = true;

    for line in text.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix(RELEASE_PREFIX) {
            releases.push(release_from_header(header));
        } else if let Some(release) = releases.last_mut() {
            add_line(release, line, after_blank);
        }
        after_blank = line.is_empty();
    }

    releases
        .into_iter()
        .map(without_empty_sections)
        .filter(|release| !release.intro.is_empty() || !release.sections.is_empty())
        .collect()
}

fn release_from_header(header: &str) -> Release {
    let (title, date) = match header.split_once(DATE_SEPARATOR) {
        Some((title, date)) => (title, Some(date.to_owned())),
        None => (header, None),
    };
    Release {
        title: title.trim_matches(['[', ']']).to_owned(),
        date,
        intro: Vec::new(),
        sections: Vec::new(),
    }
}

fn without_empty_sections(mut release: Release) -> Release {
    release
        .sections
        .retain(|section| !section.entries.is_empty());
    release
}

fn is_reference(line: &str) -> bool {
    line.starts_with('[') && line.contains("]: ")
}

fn add_line(release: &mut Release, line: &str, after_blank: bool) {
    if line.is_empty() || is_reference(line) {
        return;
    }
    if let Some(heading) = line.strip_prefix(SECTION_PREFIX) {
        release.sections.push(Section {
            heading: heading.to_owned(),
            entries: Vec::new(),
        });
        return;
    }
    match release.sections.last_mut() {
        Some(section) => match line.strip_prefix(BULLET_PREFIX) {
            Some(entry) => section.entries.push(entry.to_owned()),
            None => add_text(&mut section.entries, line, after_blank),
        },
        None => add_text(&mut release.intro, line, after_blank),
    }
}

fn add_text(texts: &mut Vec<String>, text: &str, after_blank: bool) {
    match texts.last_mut() {
        Some(last) if !after_blank => {
            last.push(' ');
            last.push_str(text);
        }
        _ => texts.push(text.to_owned()),
    }
}
