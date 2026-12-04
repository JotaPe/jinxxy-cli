use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{env, fs, path::Path, process::Command};

fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("Could not run {command:?}. See the README for build tools."))?;
    ensure!(status.success(), "Command failed: {command:?}");
    Ok(())
}

fn main() -> Result<()> {
    let mut arguments = env::args().skip(1);
    if let Some(argument) = arguments.next() {
        ensure!(
            arguments.next().is_none(),
            "Only one argument is supported."
        );
        if argument == "hooks" {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .context("Could not find the workspace directory.")?;
            return run(Command::new("sh")
                .arg(root.join(".githooks/pre-commit"))
                .current_dir(root));
        }
        if argument == "--help" || argument == "-h" {
            println!(
                "cargo dist\nBuild native Windows MSI or Linux DEB, RPM, and tar.xz packages in dist/.\n\ncargo run --locked --package xtask -- hooks\nRun the pre-commit checks. Failures print warnings and do not stop the command."
            );
            return Ok(());
        }
        bail!("Unknown argument: {argument}. Run `cargo dist --help`.");
    }
    ensure!(
        matches!(env::consts::OS, "windows" | "linux") && env::consts::ARCH == "x86_64",
        "Release packaging supports x86_64 Windows and Linux only."
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("Could not find the workspace directory.")?;
    env::set_current_dir(root)?;
    let metadata = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1", "--locked"])
        .output()?;
    ensure!(metadata.status.success(), "Could not read Cargo metadata.");
    let metadata: Value = serde_json::from_slice(&metadata.stdout)?;
    let package = metadata["packages"]
        .as_array()
        .context("Cargo returned no packages.")?
        .iter()
        .find(|package| package["name"] == "jinxxy-cli")
        .context("Could not find the jinxxy-cli package.")?;
    let version = package["version"]
        .as_str()
        .context("Missing package version.")?;
    if env::var("GITHUB_REF_TYPE").as_deref() == Ok("tag") {
        ensure!(
            env::var("GITHUB_REF_NAME")? == format!("v{version}"),
            "The release tag must match Cargo.toml: v{version}."
        );
    }
    let target = Path::new(
        metadata["target_directory"]
            .as_str()
            .context("Missing target directory.")?,
    );
    let binary = target
        .join("release")
        .join(format!("jinxxy{}", env::consts::EXE_SUFFIX));
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    run(Command::new("cargo").args(["build", "--release", "--locked", "--bin", "jinxxy"]))?;
    let stem = format!("jinxxy-cli-{version}-{}-x86_64", env::consts::OS);
    if cfg!(windows) {
        run(Command::new(root.join(".tools/wix/wix.exe"))
            .args([
                "build",
                "packaging/windows.wxs",
                "-arch",
                "x64",
                "-pdbtype",
                "none",
                "-d",
            ])
            .arg(format!("Version={version}"))
            .arg("-d")
            .arg(format!("Binary={}", binary.display()))
            .arg("-o")
            .arg(dist.join(format!("{stem}.msi"))))?;
    } else {
        run(Command::new("cargo")
            .args(["deb", "--no-build", "--no-strip", "--output"])
            .arg(dist.join(format!("{stem}.deb"))))?;
        run(Command::new("cargo")
            .args([
                "generate-rpm",
                "--auto-req",
                "find-requires",
                "--target-dir",
            ])
            .arg(target)
            .arg("--output")
            .arg(dist.join(format!("{stem}.rpm"))))?;
        let stage = target.join("dist-stage");
        let archive_root = stage.join(&stem);
        fs::create_dir_all(&archive_root)?;
        fs::copy(&binary, archive_root.join("jinxxy"))?;
        fs::copy(root.join("README.md"), archive_root.join("README.md"))?;
        run(Command::new("tar")
            .args(["-cJf"])
            .arg(dist.join(format!("{stem}.tar.xz")))
            .arg("-C")
            .arg(stage)
            .arg(format!("{stem}/jinxxy"))
            .arg(format!("{stem}/README.md")))?;
    }
    println!("Packages are in {}", dist.display());
    Ok(())
}
