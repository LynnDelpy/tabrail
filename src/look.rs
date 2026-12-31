//! How a Claude chat looks: its class and the mark that says it (class.rs), and the settings key that picks the mark's form. The sidebar's own
//! lines and the status text of a row (status.rs) are not touched; the agents panel draws the mark in front of its row.
pub(crate) mod class;

use crate::settings::file::File;

/// The settings file's key of the `Status marks` row (settings/rows.rs): `dots` or `shapes`.
pub const KEY: &str = "marks";

/// Whether the file asks for a glyph of its own per class: the value `shapes`, as the settings page reads it; any other text, or none, is the dots.
pub fn shapes(file: &File) -> bool {
    file.get(KEY) == Some("shapes")
}

/// `shapes` of the settings file where the environment says it is: what the sidebar's draw asks, once a frame at most and only where a hidden chat needs the user (draw/attention.rs).
pub fn shapes_here() -> bool {
    shapes(&File::from_env())
}
