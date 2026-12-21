//! Export ORE applications as third-party Omarchy bar-widget plugins.

use std::fmt;
use std::io;
use std::path::Path;

use ore_core::Application;
use ore_qml::QmlRenderer;
use serde_json::{json, Value};

/// Metadata shared by Omarchy plugin targets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginMetadata {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub license: Option<String>,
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
            author: None,
            description: None,
            license: None,
        }
    }

    /// Set the marketplace author field.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    /// Set the marketplace description field.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set an SPDX license identifier.
    pub fn license(mut self, license: impl Into<String>) -> Self {
        self.license = Some(license.into());
        self
    }
}

/// Supported Omarchy bar sections for a bar widget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BarSection {
    Left,
    CenterBegin,
    Center,
    CenterEnd,
    Tray,
    Right,
}

impl BarSection {
    /// Return the section name expected by the Omarchy manifest.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::CenterBegin => "centerBegin",
            Self::Center => "center",
            Self::CenterEnd => "centerEnd",
            Self::Tray => "tray",
            Self::Right => "right",
        }
    }
}

/// Additional metadata required for an Omarchy bar widget.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BarWidgetOptions {
    pub display_name: String,
    pub category: String,
    /// Optional description shown by the Omarchy plugin browser.
    pub description: Option<String>,
    pub default_section: Option<BarSection>,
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
            description: None,
            default_section: None,
            allow_multiple: false,
        }
    }

    /// Set the optional description displayed by Omarchy.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn default_section(mut self, section: BarSection) -> Self {
        self.default_section = Some(section);
        self
    }

    pub fn allow_multiple(mut self, allow: bool) -> Self {
        self.allow_multiple = allow;
        self
    }
}

/// Export one ORE application as a ready-to-install bar-widget plugin directory.
pub fn export_plugin(
    application: &Application,
    metadata: &PluginMetadata,
    options: &BarWidgetOptions,
    destination: impl AsRef<Path>,
) -> Result<(), ExportError> {
    validate_metadata(metadata)?;

    if options.display_name.trim().is_empty() || options.category.trim().is_empty() {
        return Err(ExportError::InvalidMetadata(
            "bar widget display name and category must not be empty".into(),
        ));
    }

    let destination = destination.as_ref();
    std::fs::create_dir_all(destination)?;

    std::fs::write(
        destination.join("BarWidget.qml"),
        QmlRenderer::render_omarchy_bar_widget(application, &metadata.id),
    )?;
    std::fs::write(
        destination.join("manifest.json"),
        bar_widget_manifest(metadata, options),
    )?;
    Ok(())
}

/// Build a JSON schema-version-1 manifest for a bar-widget plugin.
pub fn bar_widget_manifest(
    metadata: &PluginMetadata,
    options: &BarWidgetOptions,
) -> String {
    let mut manifest = json!({
        "schemaVersion": 1,
        "id": metadata.id,
        "name": metadata.name,
        "version": metadata.version,
        "kinds": ["bar-widget"],
        "entryPoints": {
            "barWidget": "BarWidget.qml"
        },
        "barWidget": {
            "displayName": options.display_name,
            "category": options.category,
            "allowMultiple": options.allow_multiple
        }
    });

    let object = manifest.as_object_mut().expect("manifest is an object");
    if let Some(author) = metadata.author.as_deref() {
        object.insert("author".into(), Value::String(author.to_owned()));
    }
    if let Some(description) = metadata.description.as_deref() {
        object.insert("description".into(), Value::String(description.to_owned()));
    }
    if let Some(license) = metadata.license.as_deref() {
        object.insert("license".into(), Value::String(license.to_owned()));
    }
    if let Some(description) = options.description.as_deref() {
        manifest["barWidget"]["description"] = Value::String(description.to_owned());
    }
    if let Some(section) = options.default_section {
        manifest["barWidget"]["defaultSection"] = Value::String(section.as_str().into());
    }

    serde_json::to_string_pretty(&manifest)
        .expect("serializing a JSON value cannot fail")
        + "\n"
}

fn validate_metadata(metadata: &PluginMetadata) -> Result<(), ExportError> {
    let id = metadata.id.as_str();
    let valid_id = !id.starts_with("omarchy.")
        && !id.contains("..")
        && !id.contains('/')
        && id.split('.').count() >= 2
        && id.split('.').all(|segment| !segment.is_empty())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-_".contains(&byte))
        && id
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());

    if !valid_id {
        return Err(ExportError::InvalidMetadata(
            "plugin id must be lowercase, namespaced, and must not use the reserved omarchy namespace".into(),
        ));
    }
    if metadata.name.trim().is_empty() || metadata.version.trim().is_empty() {
        return Err(ExportError::InvalidMetadata(
            "plugin name and version must not be empty".into(),
        ));
    }
    Ok(())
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
            Self::InvalidMetadata(message) => {
                write!(formatter, "invalid plugin metadata: {message}")
            }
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
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use ore_core::{Application, Node};
    use serde_json::Value;

    use super::{
        BarSection, BarWidgetOptions, ExportError, PluginMetadata, bar_widget_manifest,
        export_plugin,
    };

    fn unique_temp_dir() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("ore-omarchy-test-{nonce}"))
    }

    #[test]
    fn manifest_is_valid_json_and_uses_the_omarchy_v1_contract() {
        let metadata = PluginMetadata::new("io.github.perla.clock", "Perla Clock", "0.1.0")
            .author("Perla")
            .description("A clock built with ORE")
            .license("MIT");
        let options = BarWidgetOptions::new("Perla Clock", "Time")
            .description("A clock built with ORE")
            .default_section(BarSection::CenterEnd);
        let manifest: Value =
            serde_json::from_str(&bar_widget_manifest(&metadata, &options)).unwrap();

        assert_eq!(manifest["schemaVersion"], 1);
        assert_eq!(manifest["kinds"][0], "bar-widget");
        assert_eq!(manifest["entryPoints"]["barWidget"], "BarWidget.qml");
        assert_eq!(manifest["author"], "Perla");
        assert_eq!(manifest["description"], "A clock built with ORE");
        assert_eq!(manifest["license"], "MIT");
        assert_eq!(manifest["barWidget"]["displayName"], "Perla Clock");
        assert_eq!(manifest["barWidget"]["description"], "A clock built with ORE");
        assert_eq!(manifest["barWidget"]["defaultSection"], "centerEnd");
    }

    #[test]
    fn exporter_writes_a_shell_barwidget_and_manifest() {
        let destination = unique_temp_dir();
        let app = Application::new(
            "io.github.perla.status",
            "Status",
            Node::text("Ready"),
        );
        let metadata = PluginMetadata::new("io.github.perla.status", "Status", "0.1.0");
        let options = BarWidgetOptions::new("Status", "Utilities");

        export_plugin(&app, &metadata, &options, &destination).unwrap();

        let qml = fs::read_to_string(destination.join("BarWidget.qml")).unwrap();
        let manifest =
            fs::read_to_string(destination.join("manifest.json")).unwrap();
        let parsed: Value = serde_json::from_str(&manifest).unwrap();

        assert!(qml.contains("import qs.Ui"));
        assert!(qml.contains("BarWidget {"));
        assert_eq!(parsed["entryPoints"]["barWidget"], "BarWidget.qml");

        fs::remove_dir_all(destination).unwrap();
    }

    #[test]
    fn reserved_omarchy_ids_are_rejected_before_writing() {
        let destination = unique_temp_dir();
        let app = Application::new("omarchy.clock", "Clock", Node::text("12:00"));
        let metadata = PluginMetadata::new("omarchy.clock", "Clock", "0.1.0");
        let options = BarWidgetOptions::new("Clock", "Time");

        let result = export_plugin(&app, &metadata, &options, &destination);
        assert!(matches!(result, Err(ExportError::InvalidMetadata(_))));
        assert!(!destination.exists());
    }
}
