//! How a Claude chat looks: its class and the mark that says it (class.rs), and the settings key that picks the mark's form. The sidebar's own
//! lines and the status text of a row (status.rs) are not touched; the agents panel draws the mark in front of its row.
pub(crate) mod class;
pub(crate) mod text;

use crate::settings::file::File;

/// The settings file's key of the `Status marks` row (settings/rows.rs): `dots` or `shapes`.
pub const KEY: &str = "marks";

/// The key of the `Agents list` row (settings/rows.rs): `on` unless the file says `off`.
pub const AGENTS: &str = "agents";

/// Whether the agents block shows at the top of the sidebar: on where the line is missing or reads anything but `off`, as the page reads a feature.
pub fn agents(file: &File) -> bool {
    file.get(AGENTS) != Some("off")
}

/// Whether the file asks for a glyph of its own per class: the value `shapes`, as the settings page reads it; any other text, or none, is the dots.
pub fn shapes(file: &File) -> bool {
    file.get(KEY) == Some("shapes")
}
