//! Checks that one published crate packages (`cargo publish --dry-run`), bumps its version,
//! then commits, tags and pushes.
//! The pushed `<crate>-vX.Y.Z` tag triggers `.github/workflows/release.yml`, which publishes
//! that crate to crates.io.

use crate::api::Api;
use anyhow::{Context, Result, anyhow, bail};
use clap::ValueEnum;
use semver::Version;
use std::fs;
use std::path::Path;
use std::process::Command;
use toml_edit::{DocumentMut, value};

const CLIENT_MANIFEST: &str = "crates/polito-client/Cargo.toml";

/// Crate to release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Crate {
    /// polito-api-auth, the generated bindings of the auth API
    #[value(alias = "polito-api-auth")]
    ApiAuth,
    /// polito-api-students, the generated bindings of the students API
    #[value(alias = "polito-api-students")]
    ApiStudents,
    /// polito-api-places, the generated bindings of the places API
    #[value(alias = "polito-api-places")]
    ApiPlaces,
    /// polito-client, the SDK
    #[value(alias = "polito-client")]
    Client,
}

impl Crate {
    /// The API whose bindings the crate holds, `None` for the SDK.
    fn api(self) -> Option<Api> {
        match self {
            Crate::ApiAuth => Some(Api::Auth),
            Crate::ApiStudents => Some(Api::Students),
            Crate::ApiPlaces => Some(Api::Places),
            Crate::Client => None,
        }
    }

    fn name(self) -> &'static str {
        self.api().map_or("polito-client", Api::crate_name)
    }

    fn manifest(self) -> &'static str {
        self.api().map_or(CLIENT_MANIFEST, Api::manifest)
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Bump {
    Major,
    Minor,
    #[value(alias = "patch")]
    Fix,
}

pub fn release(krate: Crate, bump: Option<Bump>, push: bool) -> Result<()> {
    ensure_clean_worktree()?;
    if push {
        ensure_upstream()?;
    }

    let name = krate.name();
    let path = krate.manifest();
    let mut manifest = read_manifest(path)?;
    let current = package_version(&manifest, path)?;
    let next = match bump {
        Some(bump) => bump_version(&current, bump)?,
        None => current.clone(),
    };
    let tag = format!("{name}-v{next}");
    ensure_tag_free(&tag)?;
    let remote = if push { Some(push_remote()?) } else { None };
    if let Some(remote) = &remote {
        ensure_remote_tag_free(remote, &tag)?;
    }
    // package and verify as crates.io would, before touching anything: polito-client is
    // built against the polito-api-* versions it requires, which must already be published
    run("cargo", &["publish", "--dry-run", "-p", name])?;
    match bump {
        Some(_) => println!("releasing {name} {current} -> {next}"),
        None => println!("releasing {name} {next}, version unchanged"),
    }

    let next_str = next.to_string();
    manifest["package"]["version"] = value(next_str.as_str());
    write_manifest(path, &manifest)?;

    if krate.api().is_some() {
        let mut client = read_manifest(CLIENT_MANIFEST)?;
        if set_api_requirement(&mut client, name, &next_str)? {
            write_manifest(CLIENT_MANIFEST, &client)?;
        } else {
            println!("polito-client does not depend on {name}, its manifest is unchanged");
        }
    }

    // refresh the workspace entries of Cargo.lock so the release commit is consistent
    run("cargo", &["update", "--workspace"])?;

    // without a bump the manifests may already be up to date: the tag goes on the current commit
    if !tracked_changes()?.is_empty() {
        let message = format!("release: {name} {next}");
        run("git", &["commit", "-am", &message])?;
    }
    run("git", &["tag", &tag])?;

    if let Some(remote) = &remote {
        run("git", &["push"])?;
        // only this tag, the one checked above: `--tags` would push every local one
        run("git", &["push", remote, &format!("refs/tags/{tag}")])?;
        println!("pushed {tag}: the release workflow publishes it to crates.io");
    } else {
        println!("created tag {tag} locally; push the branch, then the tag");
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

/// Sets the `version` of the `krate` dependency, keeping its `path` and other keys.
/// `false` if the client does not depend on it: not every API is wrapped yet.
fn set_api_requirement(client: &mut DocumentMut, krate: &str, version: &str) -> Result<bool> {
    // toml_edit yields `Item::None` for a missing key
    let Some(dep) = client
        .get_mut("dependencies")
        .and_then(|d| d.get_mut(krate))
        .filter(|d| !d.is_none())
    else {
        return Ok(false);
    };
    let dep = dep.as_table_like_mut().ok_or_else(|| {
        anyhow!("{CLIENT_MANIFEST}: `dependencies.{krate}` must be a table with `path`")
    })?;
    dep.insert("version", value(version));
    Ok(true)
}

/// `git status` of the tracked files, empty if none changed.
fn tracked_changes() -> Result<String> {
    let status = output("git", &["status", "--porcelain", "--untracked-files=no"])?;
    Ok(status.trim_end().to_owned())
}

fn ensure_clean_worktree() -> Result<()> {
    let status = tracked_changes()?;
    if !status.is_empty() {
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
        bail!("tag {tag} already exists locally");
    }
    Ok(())
}

/// Remote `git push` sends the current branch to.
fn push_remote() -> Result<String> {
    let branch = output("git", &["rev-parse", "--symbolic-full-name", "HEAD"])?;
    let remote = output(
        "git",
        &["for-each-ref", "--format=%(push:remotename)", branch.trim()],
    )?;
    match remote.trim() {
        "" => bail!("cannot tell which remote the current branch is pushed to"),
        remote => Ok(remote.to_owned()),
    }
}

/// Asks the server: a tag pushed from another clone may be missing here.
fn ensure_remote_tag_free(remote: &str, tag: &str) -> Result<()> {
    let existing = output("git", &["ls-remote", remote, &format!("refs/tags/{tag}")])
        .with_context(|| format!("cannot check the tags of remote `{remote}`"))?;
    if !existing.trim().is_empty() {
        bail!("tag {tag} already exists on remote `{remote}`, bump the version");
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
    fn crate_names_and_manifests_match() {
        for krate in Crate::value_variants() {
            assert_eq!(
                krate.manifest(),
                format!("crates/{}/Cargo.toml", krate.name())
            );
            // the CLI accepts the full crate name too
            assert_eq!(Crate::from_str(krate.name(), false), Ok(*krate));
        }
    }

    #[test]
    fn sets_only_the_released_api_requirement() {
        let mut doc: DocumentMut = "[dependencies]\n\
             polito-api-auth = { path = \"../polito-api-auth\", version = \"0.1.0\" }\n\
             polito-api-students = { path = \"../polito-api-students\", version = \"0.1.0\" }\n"
            .parse()
            .expect("valid toml");
        assert_eq!(
            set_api_requirement(&mut doc, "polito-api-auth", "0.2.0").ok(),
            Some(true)
        );
        let field = |krate: &str, key: &str| {
            doc["dependencies"][krate]
                .get(key)
                .and_then(|v| v.as_str())
                .map(str::to_owned)
        };
        assert_eq!(
            field("polito-api-auth", "path").as_deref(),
            Some("../polito-api-auth")
        );
        assert_eq!(
            field("polito-api-auth", "version").as_deref(),
            Some("0.2.0")
        );
        assert_eq!(
            field("polito-api-students", "version").as_deref(),
            Some("0.1.0")
        );
    }

    #[test]
    fn api_not_used_by_the_client_is_skipped() {
        let mut doc: DocumentMut = "[dependencies]\nurl = \"2\"\n".parse().expect("valid toml");
        assert_eq!(
            set_api_requirement(&mut doc, "polito-api-places", "0.2.0").ok(),
            Some(false)
        );
        assert!(doc["dependencies"].get("polito-api-places").is_none());
    }

    #[test]
    fn remote_tags_are_checked_by_exact_name() {
        let dir = std::env::temp_dir().join(format!("xtask-remote-tags-{}", std::process::id()));
        let path = dir.to_str().expect("utf-8 temp dir");
        let git = |args: &[&str]| {
            let identity = ["-c", "user.name=test", "-c", "user.email=test@localhost"];
            output("git", &[&["-C", path], &identity[..], args].concat()).expect("git runs");
        };
        output("git", &["init", "--quiet", path]).expect("git init");
        git(&[
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "x",
        ]);
        git(&["tag", "--no-sign", "polito-client-v0.1.0"]);

        let taken = ensure_remote_tag_free(path, "polito-client-v0.1.0");
        let free = ensure_remote_tag_free(path, "polito-client-v0.1");
        fs::remove_dir_all(&dir).expect("cleanup");
        let unreachable = ensure_remote_tag_free(path, "polito-client-v0.2.0");

        let message = format!("{:#}", taken.expect_err("the tag exists"));
        assert!(message.contains("already exists on remote"), "{message}");
        assert!(free.is_ok(), "{free:?}");
        assert!(unreachable.is_err(), "an unreachable remote must not pass");
    }
}
