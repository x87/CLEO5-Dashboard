//! The Settings page: the rows of [`settings::SCHEMA`], grouped by section.

use imgui::Ui;

use crate::settings;
use crate::theme;

pub fn page(ui: &Ui) {
    theme::padded_child(ui, "settings_tab_inner", || {
        let mut current = settings::get();
        let mut changed = false;
        let mut section = None;

        for def in settings::SCHEMA {
            if section != Some(def.section) {
                section = Some(def.section);
                theme::section(ui, def.section.label());
            }
            changed |= settings::row(ui, &mut current, def);
        }

        if changed {
            settings::set(current);
        }
    });
}
