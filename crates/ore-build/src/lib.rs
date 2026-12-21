//! Multi-target build plans for ORE projects.
//!
//! A project exposes named UI surfaces from one Rust library. This crate maps
//! those surfaces to native Cargo binaries, standalone QML apps, reusable QML
//! components and one or more Omarchy bar-widget packages.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use ore_core::UiProject;
use ore_omarchy::{
    BarSection, BarWidgetOptions, PluginMetadata, export_plugin,
};
use ore_qml::QmlRenderer;
use serde::Deserialize;

/// A build manifest loaded from `ore.toml`.
#[derive(Clone, Debug, Deserialize)]
pub struct BuildManifest {
    pub project: ProjectSettings,
    #[serde(default)]
    pub outputs: Vec<OutputDefinition>,
}

impl BuildManifest {
    /// Load a manifest from disk.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, BuildError> {
        let source = fs::read_to_string(path.as_ref()).map_err(BuildError::Io)?;
        Self::parse(&source)
    }

    /// Parse manifest text and validate output names and crate metadata.
    pub fn parse(source: &str) -> Result<Self, BuildError> {
        let manifest: Self = toml::from_str(source)
            .map_err(|error| BuildError::Manifest(error.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Check the project package and output declarations.
    pub fn validate(&self) -> Result<(), BuildError> {
        if self.project.package.trim().is_empty() {
            return Err(BuildError::Manifest(
                "project.package must name the Rust package containing ore_project()".into(),
            ));
        }

        if let Some(crate_name) = self.project.crate_name.as_deref() {
            if !valid_rust_identifier(crate_name) {
                return Err(BuildError::Manifest(
                    "project.crate_name must be a valid Rust crate identifier".into(),
                ));
            }
        }

        let mut names = BTreeSet::new();
        for output in &self.outputs {
            if !valid_output_name(&output.name) {
                return Err(BuildError::Manifest(format!(
                    "invalid output name {:?}; use lowercase ASCII, digits, '-' or '_'",
                    output.name
                )));
            }
            if !names.insert(output.name.as_str()) {
                return Err(BuildError::Manifest(format!(
                    "output name {:?} is declared more than once",
                    output.name
                )));
            }
            if output.surface.trim().is_empty() {
                return Err(BuildError::Manifest(format!(
                    "output {:?} has an empty surface name",
                    output.name
                )));
            }
            if let OutputTarget::RustApp { binary } = &output.target {
                if binary.trim().is_empty() {
                    return Err(BuildError::Manifest(format!(
                        "Native Rust output {:?} requires a Cargo binary name",
                        output.name
                    )));
                }
            }
            if let OutputTarget::OmarchyBarWidget {
                id,
                plugin_name,
                version,
                display_name,
                category,
                default_section,
                ..
            } = &output.target
            {
                if id.trim().is_empty()
                    || plugin_name.trim().is_empty()
                    || version.trim().is_empty()
                    || display_name.trim().is_empty()
                    || category.trim().is_empty()
                {
                    return Err(BuildError::Manifest(format!(
                        "Omarchy output {:?} requires id, name, version, display_name and category",
                        output.name
                    )));
                }
                if let Some(section) = default_section.as_deref() {
                    parse_bar_section(section)?;
                }
            }
        }
        Ok(())
    }

    /// Resolve requested output names. An empty selection means every output.
    pub fn select<'a>(
        &'a self,
        names: &[String],
    ) -> Result<Vec<&'a OutputDefinition>, BuildError> {
        if names.is_empty() {
            return Ok(self.outputs.iter().collect());
        }

        let known: BTreeSet<&str> = self.outputs.iter().map(|output| output.name.as_str()).collect();
        for name in names {
            if !known.contains(name.as_str()) {
                return Err(BuildError::UnknownOutput(name.clone()));
            }
        }

        let requested: BTreeSet<&str> = names.iter().map(String::as_str).collect();
        Ok(self
            .outputs
            .iter()
            .filter(|output| requested.contains(output.name.as_str()))
            .collect())
    }

    /// Return the library crate name used by the generated export runner.
    pub fn rust_crate_name(&self) -> String {
        self.project
            .crate_name
            .clone()
            .unwrap_or_else(|| self.project.package.replace('-', "_"))
    }
}

/// Rust package and optional library crate settings.
#[derive(Clone, Debug, Deserialize)]
pub struct ProjectSettings {
    /// Cargo package name containing a public `ore_project() -> UiProject`.
    pub package: String,
    /// Override the Rust library crate name when it differs from package name.
    #[serde(default)]
    pub crate_name: Option<String>,
}

/// One named output in the build matrix.
#[derive(Clone, Debug, Deserialize)]
pub struct OutputDefinition {
    pub name: String,
    /// The named UiProject surface consumed by this output.
    pub surface: String,
    #[serde(flatten)]
    pub target: OutputTarget,
}

/// Supported first-generation build targets.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum OutputTarget {
    /// A normal Cargo binary. Its Rust entry point chooses the native ORE backend.
    RustApp {
        /// The Cargo binary target that owns the native application's lifecycle.
        binary: String,
    },
    /// A standalone Qt Quick desktop application.
    QmlApp,
    /// A reusable QML Item component without a window or plugin wrapper.
    QmlComponent,
    /// An Omarchy third-party bar widget with its own manifest and entry point.
    OmarchyBarWidget {
        id: String,
        plugin_name: String,
        version: String,
        display_name: String,
        category: String,
        #[serde(default)]
        default_section: Option<String>,
        #[serde(default)]
        allow_multiple: bool,
        #[serde(default)]
        author: Option<String>,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        license: Option<String>,
    },
}

/// An artifact emitted by the build planner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildArtifact {
    /// The CLI must build this ordinary Cargo binary.
    NativeCargoBinary { output: String, binary: String },
    /// A directory containing QML or plugin files was written.
    GeneratedDirectory { output: String, path: PathBuf },
}

/// Export every selected non-native target from a shared Rust UI project.
///
/// Native Rust outputs are returned as Cargo build instructions; they are
/// compiled by the `ore` CLI with the user's ordinary Cargo toolchain.
pub fn export_project(
    project: &UiProject,
    manifest: &BuildManifest,
    destination: impl AsRef<Path>,
    selected_names: &[String],
) -> Result<Vec<BuildArtifact>, BuildError> {
    let selected = manifest.select(selected_names)?;
    let destination = destination.as_ref();
    fs::create_dir_all(destination).map_err(BuildError::Io)?;

    let mut artifacts = Vec::new();
    for output in selected {
        let application = project.get(&output.surface).ok_or_else(|| {
            BuildError::MissingSurface {
                output: output.name.clone(),
                surface: output.surface.clone(),
            }
        })?;

        match &output.target {
            OutputTarget::RustApp { binary } => {
                artifacts.push(BuildArtifact::NativeCargoBinary {
                    output: output.name.clone(),
                    binary: binary.clone(),
                });
            }
            OutputTarget::QmlApp => {
                let path = destination.join(&output.name);
                fs::create_dir_all(&path).map_err(BuildError::Io)?;
                QmlRenderer::write_component(application, path.join("OreView.qml"))
                    .map_err(BuildError::Io)?;
                QmlRenderer::write_window(application, path.join("main.qml"))
                    .map_err(BuildError::Io)?;
                artifacts.push(BuildArtifact::GeneratedDirectory {
                    output: output.name.clone(),
                    path,
                });
            }
            OutputTarget::QmlComponent => {
                let path = destination.join(&output.name);
                fs::create_dir_all(&path).map_err(BuildError::Io)?;
                QmlRenderer::write_component(application, path.join("OreView.qml"))
                    .map_err(BuildError::Io)?;
                artifacts.push(BuildArtifact::GeneratedDirectory {
                    output: output.name.clone(),
                    path,
                });
            }
            OutputTarget::OmarchyBarWidget {
                id,
                plugin_name,
                version,
                display_name,
                category,
                default_section,
                allow_multiple,
                author,
                description,
                license,
            } => {
                let path = destination.join(&output.name);
                let mut metadata = PluginMetadata::new(id, plugin_name, version);
                if let Some(author) = author {
                    metadata = metadata.author(author);
                }
                if let Some(description) = description {
                    metadata = metadata.description(description);
                }
                if let Some(license) = license {
                    metadata = metadata.license(license);
                }

                let mut options = BarWidgetOptions::new(display_name, category)
                    .allow_multiple(*allow_multiple);
                if let Some(description) = description {
                    options = options.description(description);
                }
                if let Some(section) = default_section {
                    options = options.default_section(parse_bar_section(section)?);
                }

                export_plugin(application, &metadata, &options, &path)
                    .map_err(|error| BuildError::Export(error.to_string()))?;
                QmlRenderer::write_component(application, path.join("OreView.qml"))
                    .map_err(BuildError::Io)?;
                artifacts.push(BuildArtifact::GeneratedDirectory {
                    output: output.name.clone(),
                    path,
                });
            }
        }
    }

    Ok(artifacts)
}

fn parse_bar_section(value: &str) -> Result<BarSection, BuildError> {
    match value {
        "left" => Ok(BarSection::Left),
        "centerBegin" => Ok(BarSection::CenterBegin),
        "center" => Ok(BarSection::Center),
        "centerEnd" => Ok(BarSection::CenterEnd),
        "right" => Ok(BarSection::Right),
        "tray" => Ok(BarSection::Tray),
        _ => Err(BuildError::Manifest(format!(
            "invalid Omarchy bar section {value:?}; expected left, centerBegin, center, centerEnd, right or tray"
        ))),
    }
}

fn valid_output_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
        && value
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn valid_rust_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Errors returned by build manifest parsing and artifact export.
#[derive(Debug)]
pub enum BuildError {
    Manifest(String),
    UnknownOutput(String),
    MissingSurface { output: String, surface: String },
    Export(String),
    Io(std::io::Error),
}

impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(message) => write!(formatter, "invalid ore.toml: {message}"),
            Self::UnknownOutput(name) => write!(formatter, "unknown build output {name:?}"),
            Self::MissingSurface { output, surface } => write!(
                formatter,
                "output {output:?} requires missing UI surface {surface:?}"
            ),
            Self::Export(message) => write!(formatter, "output export failed: {message}"),
            Self::Io(error) => write!(formatter, "build output I/O failed: {error}"),
        }
    }
}

impl std::error::Error for BuildError {}

#[cfg(test)]
mod tests {
    use std::fs;

    use ore_core::{Application, Node, UiProject};

    use super::{BuildArtifact, BuildManifest, export_project};

    const MANIFEST: &str = r#"
[project]
package = "shared-ui-demo"

[[outputs]]
name = "desktop-native"
surface = "desktop"
kind = "rust-app"
binary = "desktop"

[[outputs]]
name = "desktop-qml"
surface = "desktop"
kind = "qml-app"

[[outputs]]
name = "clock-plugin"
surface = "clock"
kind = "omarchy-bar-widget"
id = "io.github.example.clock"
plugin_name = "Example Clock"
version = "0.1.0"
display_name = "Example Clock"
category = "Time"
default_section = "centerEnd"
"#;

    fn sample_project() -> UiProject {
        UiProject::new("io.github.example.demo", "Shared UI demo")
            .surface(
                "desktop",
                Application::new(
                    "io.github.example.demo",
                    "Demo",
                    Node::column([Node::text("Shared desktop view")]),
                ),
            )
            .unwrap()
            .surface(
                "clock",
                Application::new(
                    "io.github.example.clock",
                    "Clock",
                    Node::text("12:34"),
                ),
            )
            .unwrap()
    }

    #[test]
    fn manifest_selects_native_app_and_multiple_export_kinds() {
        let manifest = BuildManifest::parse(MANIFEST).unwrap();
        let selected = manifest.select(&[]).unwrap();
        assert_eq!(selected.len(), 3);
        assert_eq!(manifest.rust_crate_name(), "shared_ui_demo");
    }

    #[test]
    fn one_shared_project_exports_a_desktop_qml_app_and_plugin() {
        let manifest = BuildManifest::parse(MANIFEST).unwrap();
        let selected = vec!["desktop-qml".to_owned(), "clock-plugin".to_owned()];
        let destination = std::env::temp_dir().join(format!(
            "ore-build-test-{}",
            std::process::id()
        ));

        let artifacts =
            export_project(&sample_project(), &manifest, &destination, &selected).unwrap();
        assert_eq!(artifacts.len(), 2);
        assert!(matches!(
            &artifacts[0],
            BuildArtifact::GeneratedDirectory { output, .. } if output == "desktop-qml"
        ));
        assert!(destination.join("desktop-qml/main.qml").is_file());
        assert!(destination.join("desktop-qml/OreView.qml").is_file());
        assert!(destination.join("clock-plugin/BarWidget.qml").is_file());
        assert!(destination.join("clock-plugin/OreView.qml").is_file());
        assert!(destination.join("clock-plugin/manifest.json").is_file());

        let _ = fs::remove_dir_all(destination);
    }
}
