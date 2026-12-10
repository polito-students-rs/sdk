//! Checks that one published crate packages (`cargo publish --dry-run`), bumps its version,
//! then commits, tags and pushes.
//! The pushed `<crate>-vX.Y.Z` tag triggers `.github/workflows/release.yml`, which publishes
//! that crate to crates.io.

use anyhow::{Context, Result, anyhow, bail};
use clap::ValueEnum;
use semver::Version;
use std::fs;
use std::path::Path;
use std::process::Command;
use toml_edit::{DocumentMut, value};

const CLIENT_MANIFEST: &str = "crates/polito-client/Cargo.toml";
pub const API_MANIFEST: &str = "crates/polito-api/Cargo.toml";
const API_CRATE: &str = "polito-api";

/// Crate to release.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Crate {
    /// polito-api, the generated bindings
    #[value(alias = "polito-api")]
    Api,
    /// polito-client, the SDK
    #[value(alias = "polito-client")]
    Client,
}

impl Crate {
    fn name(self) -> &'static str {
        match self {
            Crate::Api => API_CRATE,
            Crate::Client => "polito-client",
        }
    }

    fn manifest(self) -> &'static str {
        match self {
            Crate::Api => API_MANIFEST,
            Crate::Client => CLIENT_MANIFEST,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Bump {
    Major,
    Minor,
    #[value(alias = "patch")]
    Fix,
}

pub fn release(krate: Crate, bump: Bump, push: bool) -> Result<()> {
    ensure_clean_worktree()?;
    if push {
        ensure_upstream()?;
    }

    let name = krate.name();
    let path = krate.manifest();
    let mut manifest = read_manifest(path)?;
    let current = package_version(&manifest, path)?;
    let next = bump_version(&current, bump)?;
    let tag = format!("{name}-v{next}");
    ensure_tag_free(&tag)?;
    // package and verify as crates.io would, before touching anything: polito-client is
    // built against the polito-api version it requires, which must already be published
    run("cargo", &["publish", "--dry-run", "-p", name])?;
    println!("releasing {name} {current} -> {next}");

    let next_str = next.to_string();
    manifest["package"]["version"] = value(next_str.as_str());
    write_manifest(path, &manifest)?;

    if let Crate::Api = krate {
        let mut client = read_manifest(CLIENT_MANIFEST)?;
        set_api_requirement(&mut client, &next_str)?;
        write_manifest(CLIENT_MANIFEST, &client)?;
    }

    // refresh the workspace entries of Cargo.lock so the release commit is consistent
    run("cargo", &["update", "--workspace"])?;

    let message = format!("release: {name} {next}");
    run("git", &["commit", "-am", &message])?;
    run("git", &["tag", &tag])?;

    if push {
        run("git", &["push"])?;
        run("git", &["push", "--tags"])?;
        println!("pushed {tag}: the release workflow publishes it to crates.io");
    } else {
        println!("created commit and tag {tag} locally; push with `git push && git push --tags`");
    }
    Ok(())
}

fn bump_version(current: &Version, bump: Bump) -> Result<Version> {
    if !current.pre.is_empty() || !current.build.is_empty() {
        bail!("current version {current} has pre-release/build metadata, bump it by hand");
    }
    let overflow = || anyhow!("version component overflow bumping {current}");
    let next = match bump {
        Bump::Major => Version::new(current.major.checked_add(1).ok_or_else(overflow)?, 0, 0),
        Bump::Minor => Version::new(
            current.major,
            current.minor.checked_add(1).ok_or_else(overflow)?,
            0,
        ),
        Bump::Fix => Version::new(
            current.major,
            current.minor,
            current.patch.checked_add(1).ok_or_else(overflow)?,
        ),
    };
    Ok(next)
}

fn read_manifest(path: &str) -> Result<DocumentMut> {
    let src = fs::read_to_string(Path::new(path)).with_context(|| format!("cannot read {path}"))?;
    src.parse::<DocumentMut>()
        .with_context(|| format!("cannot parse {path}"))
}

fn write_manifest(path: &str, doc: &DocumentMut) -> Result<()> {
    fs::write(Path::new(path), doc.to_string()).with_context(|| format!("cannot write {path}"))
}

fn package_version(doc: &DocumentMut, path: &str) -> Result<Version> {
    let raw = doc
        .get("package")
        .and_then(|p| p.get("version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("{path}: missing `package.version`"))?;
    Version::parse(raw).with_context(|| format!("{path}: invalid version `{raw}`"))
}

/// Sets the `version` of the `polito-api` dependency, keeping its `path` and other keys.
fn set_api_requirement(client: &mut DocumentMut, version: &str) -> Result<()> {
    let dep = client
        .get_mut("dependencies")
        .and_then(|d| d.get_mut(API_CRATE))
        .and_then(|d| d.as_table_like_mut())
        .ok_or_else(|| {
            anyhow!("{CLIENT_MANIFEST}: `dependencies.{API_CRATE}` must be a table with `path`")
        })?;
    dep.insert("version", value(version));
    Ok(())
}

fn ensure_clean_worktree() -> Result<()> {
    let status = output("git", &["status", "--porcelain", "--untracked-files=no"])?;
    if !status.trim().is_empty() {
        bail!("uncommitted changes to tracked files, commit or stash them first:\n{status}");
    }
    Ok(())
}

fn ensure_upstream() -> Result<()> {
    output(
        "git",
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
    )
    .map(|_| ())
    .context("the current branch has no upstream, `git push` would fail")
}

fn ensure_tag_free(tag: &str) -> Result<()> {
    let existing = output("git", &["tag", "--list", tag])?;
    if !existing.trim().is_empty() {
        bail!("tag {tag} already exists");
    }
    Ok(())
}

fn run(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("cannot run `{program}`"))?;
    if !status.success() {
        bail!("`{program} {}` failed ({status})", args.join(" "));
    }
    Ok(())
}

fn output(program: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("cannot run `{program}`"))?;
    if !out.status.success() {
        bail!(
            "`{program} {}` failed ({}): {}",
            args.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).expect("valid test version")
    }

    #[test]
    fn bumps_each_component() {
        assert_eq!(
            bump_version(&v("1.2.3"), Bump::Major).ok(),
            Some(v("2.0.0"))
        );
        assert_eq!(
            bump_version(&v("1.2.3"), Bump::Minor).ok(),
            Some(v("1.3.0"))
        );
        assert_eq!(bump_version(&v("1.2.3"), Bump::Fix).ok(), Some(v("1.2.4")));
    }

    #[test]
    fn rejects_prerelease() {
        assert!(bump_version(&v("1.2.3-rc.1"), Bump::Fix).is_err());
    }

    #[test]
    fn sets_api_requirement_keeping_path() {
        let mut doc: DocumentMut = "[dependencies]\npolito-api = { path = \"../polito-api\" }\n"
            .parse()
            .expect("valid toml");
        assert!(set_api_requirement(&mut doc, "0.2.0").is_ok());
        let dep = &doc["dependencies"]["polito-api"];
        assert_eq!(
            dep.get("path").and_then(|p| p.as_str()),
            Some("../polito-api")
        );
        assert_eq!(dep.get("version").and_then(|p| p.as_str()), Some("0.2.0"));
    }
}
