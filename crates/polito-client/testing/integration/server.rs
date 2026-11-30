//! Lifecycle of the Prism mock server used by the integration tests.
//!
//! Address comes from `MOCK_HOST` / `MOCK_PORT` (loaded from `.env.test` and
//! `.env` at the workspace root, defaults `127.0.0.1:4010`). If something is
//! already listening at that address (e.g. `just mock`),
//! it is reused; otherwise Prism is started from the local `node_modules` and
//! stopped when the guard is dropped.
//!
//! Prism serves the spec with the overlays applied (`target/codegen/openapi.yaml`,
//! written by `cargo xtask apply-overlays`): the same document `polito-api` is
//! generated from.

use std::fs::File;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};

use crate::helpers::{load_dotenv, workspace_root};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const SPEC_PATH: &str = "target/codegen/openapi.yaml";

pub struct MockServer {
    base_url: String,
    child: Option<Child>,
}

impl MockServer {
    pub fn start() -> Result<Self> {
        let root = workspace_root()?;
        load_dotenv()?;

        let ip = std::env::var("MOCK_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
        let port = match std::env::var("MOCK_PORT") {
            Ok(p) => p
                .parse::<u16>()
                .with_context(|| format!("invalid MOCK_PORT {p:?}"))?,
            Err(_) => 4010,
        };
        // a server bound to every interface is reached through loopback
        let host = if ip == "0.0.0.0" {
            "127.0.0.1"
        } else {
            ip.as_str()
        };
        let base_url = format!("http://{host}:{port}");
        let addr = resolve(host, port)?;

        if is_listening(&addr) {
            eprintln!("mock: reusing server already running at {base_url}");
            return Ok(Self {
                base_url,
                child: None,
            });
        }

        let prism = root.join("node_modules/@stoplight/prism-cli/dist/index.js");
        ensure!(
            prism.exists(),
            "Prism not found at {}: run `npm install` in the workspace root",
            prism.display()
        );

        ensure!(
            root.join(SPEC_PATH).exists(),
            "{SPEC_PATH} not found: run `cargo xtask apply-overlays` (or `just codegen`)"
        );

        let log_path = root.join("target/prism-mock.log");
        let log = File::create(&log_path)
            .with_context(|| format!("cannot create {}", log_path.display()))?;
        let log_err = log.try_clone().context("cannot clone Prism log handle")?;

        eprintln!(
            "mock: starting Prism at {base_url} (log: {})",
            log_path.display()
        );
        let child = Command::new("node")
            .arg(&prism)
            .args([
                "mock",
                "--errors",
                "-h",
                &ip,
                "-p",
                &port.to_string(),
                SPEC_PATH,
            ])
            .current_dir(&root)
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(log_err)
            .spawn()
            .context("cannot start Prism (is `node` on PATH?)")?;

        // from here on the guard kills Prism even if startup fails
        let mut server = Self {
            base_url,
            child: Some(child),
        };
        server.wait_until_ready(&addr, &log_path)?;
        Ok(server)
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn wait_until_ready(&mut self, addr: &SocketAddr, log_path: &Path) -> Result<()> {
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        while Instant::now() < deadline {
            if is_listening(addr) {
                return Ok(());
            }
            if let Some(child) = self.child.as_mut()
                && let Ok(Some(status)) = child.try_wait()
            {
                bail!("Prism exited with {status}, see {}", log_path.display());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        bail!(
            "Prism not ready after {}s, see {}",
            STARTUP_TIMEOUT.as_secs(),
            log_path.display()
        )
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            kill_tree(&child);
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

// `node` on PATH may be a launcher (e.g. nvm on Windows, or a wrapper script
// without `exec`) that starts the real `node` as its own child: killing the
// launcher alone leaves Prism listening on the port, reused by the next run
// with a possibly stale spec. `kill_tree` stops the launcher and all its
// descendants while the launcher is still alive. Failures are ignored:
// `child.kill()` still stops at least the launcher.

#[cfg(windows)]
fn kill_tree(child: &Child) {
    let _ = Command::new("taskkill")
        .args(["/PID", &child.id().to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Walks the tree with `pgrep -P` instead of starting Prism in its own
/// process group and killing the group. Ctrl+C reaches the whole foreground
/// group and kills the runner without running `Drop`, so in a group of its
/// own Prism would survive it.
#[cfg(unix)]
fn kill_tree(child: &Child) {
    let mut tree = descendants(child.id());
    tree.push(child.id());
    let _ = Command::new("kill")
        .arg("-KILL")
        .args(tree.iter().map(u32::to_string))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Descendants of `pid`, deepest first. Empty if `pgrep` is missing.
#[cfg(unix)]
fn descendants(pid: u32) -> Vec<u32> {
    let Ok(output) = Command::new("pgrep")
        .args(["-P", &pid.to_string()])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .filter_map(|child| child.parse().ok())
        .flat_map(|child| {
            let mut tree = descendants(child);
            tree.push(child);
            tree
        })
        .collect()
}

#[cfg(not(any(windows, unix)))]
fn kill_tree(_child: &Child) {}

fn resolve(host: &str, port: u16) -> Result<SocketAddr> {
    (host, port)
        .to_socket_addrs()
        .with_context(|| format!("invalid mock address {host}:{port}"))?
        .next()
        .with_context(|| format!("cannot resolve {host}:{port}"))
}

fn is_listening(addr: &SocketAddr) -> bool {
    TcpStream::connect_timeout(addr, Duration::from_millis(200)).is_ok()
}
