use std::sync::LazyLock;

use egui::{RichText, Ui};

use crate::changelog::{self, Release, Section};
use crate::ui::modal_section::show_section;

pub static RELEASES: LazyLock<Vec<Release>> = LazyLock::new(changelog::releases);

const CHANGELOG_BULLET: &str = "•";
const PREVIEW_BUILD_LABEL: &str = "Preview build";

pub fn show_release_body(ui: &mut Ui, release: &Release) {
    for paragraph in &release.intro {
        ui.label(paragraph);
    }
    show_sections(ui, &release.sections);
}

fn show_sections(ui: &mut Ui, sections: &[Section]) {
    for section in sections {
        show_section(ui, &section.heading, |ui| {
            for entry in &section.entries {
                ui.label(format!("{CHANGELOG_BULLET} {entry}"));
            }
        });
    }
}

fn is_preview_build() -> bool {
    changelog::unreleased(&RELEASES).is_some()
}

pub fn show_preview_build_label(ui: &mut Ui) {
    if !is_preview_build() {
        return;
    }
    if let Some(hash) = option_env!("GIT_HASH") {
        ui.weak(hash);
    }
    let color = ui.visuals().hyperlink_color;
    ui.label(RichText::new(PREVIEW_BUILD_LABEL).color(color).strong());
}
