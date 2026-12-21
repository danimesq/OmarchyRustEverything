//! Export ORE applications as third-party Omarchy shell plugins.

use std::fmt;
use std::io;
use std::path::Path;

use ore_core::Application;
use ore_qml::QmlRenderer;

/// Metadata shared by Omarchy plugin targets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginMetadata {
    pub id: String,
    pub name: String,
    pub version: String,
}

impl PluginMetadata {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            version: version.into(),
        }
    }
}

/// The supported Omarchy plugin entry-point kinds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginTarget {
    /// A persistent or summoned floating panel.
    Panel,
    /// A component the active bar can place into a section.
    BarWidget(BarWidgetOptions),
}

/// Additional metadata required for an Omarchy bar widget.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BarWidgetOptions {
    pub display_name: String,
    pub category: String,
    pub default_section: Option<String>,
    pub allow_multiple: bool,
}

impl BarWidgetOptions {
    pub fn new(
        display_name: impl Into<String>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            display_name: display_name.into(),
            category: category.into(),
            default_section: None,
            allow_multiple: false,
        }
    }

    pub fn default_section(mut self, section: impl Into<String>) -> Self {
        self.default_section = Some(section.into());
        self
    }

    pub fn allow_multiple(mut self, allow: bool) -> Self {
        self.allow_multiple = allow;
        self
    }
}

/// Export one ORE application as a ready-to-install plugin directory.
pub fn export_plugin(
    application: &Application,
    metadata: &PluginMetadata,
    target: &PluginTarget,
    destination: impl AsRef<Path>,
) -> Result<(), ExportError> {
    validate_metadata(metadata)?;

    if let PluginTarget::BarWidget(options) = target {
        if options.display_name.trim().is_empty() || options.category.trim().is_empty() {
            return Err(ExportError::InvalidMetadata(
                "bar widget display name and category must not be empty".into(),
            ));
        }
        if options.default_section.as_deref().is_some_and(|section| {
            !matches!(section, "left" | "center" | "right")
        }) {
            return Err(ExportError::InvalidMetadata(
                "bar widget default section must be left, center, or right".into(),
            ));
        }
    }

    let destination = destination.as_ref();
    std::fs::create_dir_all(destination)?;

    let (qml_name, manifest) = match target {
        PluginTarget::Panel => ("Panel.qml", panel_manifest(metadata)),
        PluginTarget::BarWidget(options) => {
            ("BarWidget.qml", bar_widget_manifest(metadata, options))
        }
    };

    std::fs::write(destination.join(qml_name), QmlRenderer::render_item(application))?;
    std::fs::write(destination.join("manifest.json"), manifest)?;
    Ok(())
}

/// Build a JSON schema-version-1 manifest for a panel plugin.
pub fn panel_manifest(metadata: &PluginMetadata) -> String {
    format!(
        concat!(
            "{{\n",
            "  \"schemaVersion\": 1,\n",
            "  \"id\": {},\n",
            "  \"name\": {},\n",
            "  \"version\": {},\n",
            "  \"kinds\": [\"panel\"],\n",
            "  \"entryPoints\": {{ \"panel\": \"Panel.qml\" }}\n",
            "}}\n"
        ),
        json_string(&metadata.id),
        json_string(&metadata.name),
        json_string(&metadata.version),
    )
}

/// Build a JSON schema-version-1 manifest for a bar-widget plugin.
pub fn bar_widget_manifest(
    metadata: &PluginMetadata,
    options: &BarWidgetOptions,
) -> String {
    let mut manifest = format!(
        concat!(
            "{{\n",
            "  \"schemaVersion\": 1,\n",
            "  \"id\": {},\n",
            "  \"name\": {},\n",
            "  \"version\": {},\n",
            "  \"kinds\": [\"bar-widget\"],\n",
            "  \"entryPoints\": {{ \"barWidget\": \"BarWidget.qml\" }},\n",
            "  \"barWidget\": {{\n",
            "    \"displayName\": {},\n",
            "    \"category\": {},\n",
            "    \"allowMultiple\": {}",
        ),
        json_string(&metadata.id),
        json_string(&metadata.name),
        json_string(&metadata.version),
        json_string(&options.display_name),
        json_string(&options.category),
        options.allow_multiple,
    );

    if let Some(section) = options.default_section.as_deref() {
        manifest.push_str(&format!(
            ",\n    \"defaultSection\": {}",
            json_string(section)
        ));
    }
    manifest.push_str("\n  }\n}\n");
    manifest
}

fn validate_metadata(metadata: &PluginMetadata) -> Result<(), ExportError> {
    let id_is_valid = metadata.id.contains('.')
        && metadata
            .id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-_".contains(&byte));
    if !id_is_valid {
        return Err(ExportError::InvalidMetadata(
            "plugin id must be namespaced and use lowercase ASCII letters, digits, '.', '-' or '_'".into(),
        ));
    }
    if metadata.name.trim().is_empty() || metadata.version.trim().is_empty() {
        return Err(ExportError::InvalidMetadata(
            "plugin name and version must not be empty".into(),
        ));
    }
    Ok(())
}

fn json_string(value: &str) -> String {
    let mut result = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character.is_control() => {
                result.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => result.push(character),
        }
    }
    result.push('"');
    result
}

/// Errors that can occur while exporting an Omarchy plugin.
#[derive(Debug)]
pub enum ExportError {
    InvalidMetadata(String),
    Io(io::Error),
}

impl fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMetadata(message) => write!(formatter, "invalid plugin metadata: {message}"),
            Self::Io(error) => write!(formatter, "plugin export failed: {error}"),
        }
    }
}

impl std::error::Error for ExportError {}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::{BarWidgetOptions, PluginMetadata, bar_widget_manifest, panel_manifest};

    #[test]
    fn panel_manifest_uses_the_omarchy_v1_contract() {
        let metadata = PluginMetadata::new("perla.panel", "Perla Panel", "0.1.0");
        let manifest = panel_manifest(&metadata);

        assert!(manifest.contains("\"schemaVersion\": 1"));
        assert!(manifest.contains("\"kinds\": [\"panel\"]"));
        assert!(manifest.contains("\"entryPoints\": { \"panel\": \"Panel.qml\" }"));
    }

    #[test]
    fn bar_widget_manifest_contains_required_widget_metadata() {
        let metadata = PluginMetadata::new("perla.clock", "Perla Clock", "0.1.0");
        let options = BarWidgetOptions::new("Perla Clock", "Time")
            .default_section("center")
            .allow_multiple(false);
        let manifest = bar_widget_manifest(&metadata, &options);

        assert!(manifest.contains("\"bar-widget\""));
        assert!(manifest.contains("\"displayName\": \"Perla Clock\""));
        assert!(manifest.contains("\"defaultSection\": \"center\""));
    }
}
