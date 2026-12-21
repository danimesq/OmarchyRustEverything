//! Build selected native Rust applications and QML/plugin artifacts from ore.toml.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ore_build::{BuildManifest, OutputTarget};

const ORE_GIT_URL: &str = "https://github.com/danimesq/OmarchyRustEverything";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ore: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_help();
        return Ok(());
    };

    match command.as_str() {
        "build" => build(args.collect()),
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        "--version" | "-V" => {
            println!("ore {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        other => Err(format!("unknown command {other:?}; run ore --help")),
    }
}

fn build(args: Vec<String>) -> Result<(), String> {
    let mut manifest_path = PathBuf::from("ore.toml");
    let mut output_path = PathBuf::from("dist");
    let mut release = false;
    let mut only = Vec::<String>::new();

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--manifest" | "-m" => {
                index += 1;
                manifest_path = PathBuf::from(
                    args.get(index).ok_or("--manifest requires a file path")?,
                );
            }
            "--output" | "-o" => {
                index += 1;
                output_path = PathBuf::from(
                    args.get(index).ok_or("--output requires a directory")?,
                );
            }
            "--only" | "--target" => {
                index += 1;
                let value = args.get(index).ok_or("--only requires an output name")?;
                only.extend(value.split(',').map(str::to_owned));
            }
            "--release" => release = true,
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            other => return Err(format!("unknown build option {other:?}")),
        }
        index += 1;
    }

    let manifest_path = absolute_path(&manifest_path)?;
    let project_root = manifest_path
        .parent()
        .ok_or("manifest path has no parent directory")?
        .to_path_buf();
    let manifest = BuildManifest::load(&manifest_path).map_err(|error| error.to_string())?;
    let selected = manifest
        .select(&only)
        .map_err(|error| error.to_string())?;

    let output_path = absolute_path_from(&project_root, &output_path)?;
    fs::create_dir_all(&output_path).map_err(|error| error.to_string())?;

    let mut native_binaries = BTreeSet::new();
    let mut native_outputs = Vec::<(String, String)>::new();
    let mut qml_outputs = Vec::new();

    for output in &selected {
        match &output.target {
            OutputTarget::RustApp { binary } => {
                native_binaries.insert(binary.clone());
                native_outputs.push((output.name.clone(), binary.clone()));
            }
            _ => qml_outputs.push(output.name.clone()),
        }
    }

    for binary in native_binaries {
        println!("Building native Rust application: {binary}");
        let mut command = std::process::Command::new("cargo");
        command
            .arg("build")
            .arg("--manifest-path")
            .arg(project_root.join("Cargo.toml"))
            .arg("--package")
            .arg(&manifest.project.package)
            .arg("--bin")
            .arg(&binary);
        if release {
            command.arg("--release");
        }
        let status = command
            .current_dir(&project_root)
            .status()
            .map_err(|error| format!("could not start Cargo for {binary:?}: {error}"))?;
        if !status.success() {
            return Err(format!("Cargo failed while building native binary {binary:?}"));
        }
    }

    if !native_outputs.is_empty() {
        // Cargo puts workspace binaries in the workspace target directory.
        // Copy each selected executable into its named output folder.
        let target_directory = cargo_target_directory(&project_root)?;
        let profile = if release { "release" } else { "debug" };

        for (output_name, binary_name) in native_outputs {
            let executable_name =
                format!("{binary_name}{}", std::env::consts::EXE_SUFFIX);
            let executable = target_directory.join(profile).join(&executable_name);
            let destination = output_path.join(&output_name);
            fs::create_dir_all(&destination).map_err(|error| error.to_string())?;

            let copied = destination.join(&executable_name);
            fs::copy(&executable, &copied).map_err(|error| {
                format!(
                    "could not package native binary {} into {}: {error}",
                    executable.display(),
                    copied.display()
                )
            })?;
            println!("Packaged native binary: {}", copied.display());
        }
    }

    if !qml_outputs.is_empty() {
        run_export_runner(
            &project_root,
            &manifest_path,
            &output_path,
            &manifest.project.package,
            release,
            &qml_outputs,
        )?;
    }

    println!(
        "Build complete: {} output(s) in {}",
        selected.len(),
        output_path.display()
    );
    Ok(())
}

fn cargo_target_directory(project_root: &Path) -> Result<PathBuf, String> {
    // Ask Cargo for the workspace target folder instead of assuming this
    // application package owns its own target/ directory.
    let output = std::process::Command::new("cargo")
        .arg("metadata")
        .arg("--no-deps")
        .arg("--format-version")
        .arg("1")
        .arg("--manifest-path")
        .arg(project_root.join("Cargo.toml"))
        .current_dir(project_root)
        .output()
        .map_err(|error| format!("could not ask Cargo for its target directory: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Cargo returned invalid metadata JSON: {error}"))?;
    let directory = metadata
        .get("target_directory")
        .and_then(serde_json::Value::as_str)
        .ok_or("Cargo metadata did not report target_directory")?;

    Ok(PathBuf::from(directory))
}

fn run_export_runner(
    project_root: &Path,
    manifest_path: &Path,
    output_path: &Path,
    app_package: &str,
    release: bool,
    outputs: &[String],
) -> Result<(), String> {
    let ore_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|error| format!("could not locate ORE source tree: {error}"))?;
    let runner_dir = project_root.join("target/ore-export-runner");
    fs::create_dir_all(runner_dir.join("src"))
        .map_err(|error| error.to_string())?;

    let cargo_manifest = runner_manifest(&ore_root, project_root, app_package)?;
    fs::write(runner_dir.join("Cargo.toml"), cargo_manifest)
        .map_err(|error| error.to_string())?;

    let source = r#"use std::env;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let manifest = PathBuf::from(args.next().ok_or("missing ore.toml path")?);
    let destination = PathBuf::from(args.next().ok_or("missing output directory")?);
    let selected: Vec<String> = args.collect();

    let build_manifest = ore_build::BuildManifest::load(&manifest)?;
    let project = app::ore_project();
    let artifacts = ore_build::export_project(
        &project,
        &build_manifest,
        &destination,
        &selected,
    )?;

    for artifact in artifacts {
        println!("{artifact:?}");
    }
    Ok(())
}
"#;
    fs::write(runner_dir.join("src/main.rs"), source)
        .map_err(|error| error.to_string())?;

    println!("Generating QML and Omarchy plugin outputs...");
    let mut command = std::process::Command::new("cargo");
    command
        .arg("run")
        .arg("--manifest-path")
        .arg(runner_dir.join("Cargo.toml"));
    if release {
        command.arg("--release");
    }
    command
        .arg("--")
        .arg(manifest_path)
        .arg(output_path)
        .args(outputs);

    let status = command
        .current_dir(project_root)
        .status()
        .map_err(|error| format!("could not start QML export runner: {error}"))?;
    if !status.success() {
        return Err("QML/plugin export runner failed".into());
    }
    Ok(())
}

fn runner_manifest(
    ore_root: &Path,
    project_root: &Path,
    app_package: &str,
) -> Result<String, String> {
    let ore_build = toml_path(&ore_root.join("crates/ore-build"))?;
    let ore_core = toml_path(&ore_root.join("crates/ore-core"))?;
    let ore_qml = toml_path(&ore_root.join("crates/ore-qml"))?;
    let ore_omarchy = toml_path(&ore_root.join("crates/ore-omarchy"))?;
    let ore_gtk = toml_path(&ore_root.join("crates/ore-gtk"))?;
    let ore_gtk_theme = toml_path(&ore_root.join("crates/ore-gtk-theme"))?;
    let app_path = toml_path(project_root)?;

    Ok(format!(
        r#"[package]
name = "ore-export-runner"
version = "0.0.0"
edition = "2024"

[workspace]

[dependencies]
ore-build = {{ path = "{ore_build}" }}
app = {{ package = "{app_package}", path = "{app_path}" }}

[patch."{git_url}"]
ore-core = {{ path = "{ore_core}" }}
ore-qml = {{ path = "{ore_qml}" }}
ore-omarchy = {{ path = "{ore_omarchy}" }}
ore-gtk = {{ path = "{ore_gtk}" }}
ore-gtk-theme = {{ path = "{ore_gtk_theme}" }}
"#,
        git_url = ORE_GIT_URL,
    ))
}

fn toml_path(path: &Path) -> Result<String, String> {
    let value = path
        .canonicalize()
        .map_err(|error| format!("could not resolve {}: {error}", path.display()))?
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    Ok(value)
}

fn absolute_path(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize().map_err(|error| {
        format!("could not resolve manifest {}: {error}", path.display())
    })
}

fn absolute_path_from(base: &Path, path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(base.join(path))
    }
}

fn print_help() {
    println!(
        "ORE multi-target Rust GUI build\n\n\
         Usage:\n\
           ore build [--manifest ore.toml] [--output dist] [--release]\n\
                      [--only OUTPUT]...\n\n\
         --only / --target selects one or more named outputs from ore.toml.\n\
         With no selection, every declared output is built.\n\
         Native Rust outputs build ordinary Cargo binaries; QML and Omarchy outputs\n\
         are generated from the same app::ore_project() UI surface registry."
    );
}

#[cfg(test)]
mod tests {
    use super::absolute_path_from;

    #[test]
    fn relative_output_paths_are_resolved_against_the_app_project() {
        let path = absolute_path_from(
            std::path::Path::new("/tmp/project"),
            std::path::Path::new("dist"),
        )
        .unwrap();
        assert_eq!(path, std::path::Path::new("/tmp/project/dist"));
    }
}
