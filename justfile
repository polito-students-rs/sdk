import 'dev/linux/linux.just'
import 'dev/windows/windows.just'

# generate crates/polito-api-* from spec/<api>/openapi.yaml + spec/<api>/overlays (uses local node_modules)
[group("gen")]
codegen:
    cargo xtask sync-version
    cargo xtask apply-overlays
    npm install
    npm exec --no -- openapi-generator-cli batch --fail-fast "target/codegen/*.yml"
    cargo fmt -p polito-api-auth -p polito-api-students -p polito-api-places

check:
    cargo clippy --all-targets -- -D warnings
    cargo test

[group("integration")]
[doc("run the integration tests against the mock (Prism started, or reused if already listening at MOCK_HOST:MOCK_PORT); args: `--list` or submodule(s), e.g. `announcements`")]
integration *submodules:
    cargo xtask apply-overlays
    cargo test -p polito-client --test integration -- {{submodules}}

[group("e2e")]
[doc("run the end-to-end tests against the real API, read-only (credentials from testing/e2e/.env.test); args: `--list` or submodule(s), e.g. `service_link`")]
e2e *submodules:
    cargo test -p polito-client --test e2e -- {{submodules}}

[group("release")]
[doc("package and verify the polito-api-* crates + polito-client locally")]
publish-check: _clean-packaged
    cargo clean -p polito-api-auth -p polito-api-students -p polito-api-places
    cargo publish --dry-run -p polito-api-auth -p polito-api-students -p polito-api-places -p polito-client

[group("release")]
[doc("release one crate (api-auth | api-students | api-places | client) bumping its version (major | minor | fix), or at its current version if no bump is given")]
release crate bump="": publish-check
    cargo xtask release {{crate}} {{bump}}

build: check
    cargo build -r

# test ci pipelines locally
[group("ci")]
spec-sync:
    act -j sync -s GITHUB_TOKEN="$(gh auth token)" -W .github/workflows/spec-sync.yml