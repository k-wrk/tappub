# Quickstart

Publish your first Homebrew Tap release in under two minutes.

---

## 1. Initialize `tappub.toml`

Run `tappub init` in the root of your project repository:

```bash
cd my-cli
tappub init
```

`tappub` auto-detects `Cargo.toml` (`cargo`), `go.mod` (`go`), or falls back to `binary`, and writes a starter `tappub.toml`:

```toml
[project]
name = "my-cli"
version = "0.1.0"
description = "My awesome CLI tool"
license = "MIT"
homepage = "https://github.com/my-user/my-cli"

[tap]
repo = "my-user/homebrew-tap"

[build]
type = "cargo"
dependencies = []
build_dependencies = ["rust"]

[hooks]
files = ["Cargo.toml"]
```

Commit `tappub.toml` to your repository before publishing.

---

## 2. Publish Your First Release

Choose a SemVer bump command:

```bash
# 0.1.0 -> 0.1.1
tappub patch

# 0.1.0 -> 0.2.0
tappub minor

# 0.1.0 -> 1.0.0
tappub major

# Or specify an exact SemVer version
tappub release 1.0.0
```

---

## 3. What Happens Automatically

1. **Version bump:** updates `version` in `tappub.toml` and every file listed under `[hooks] files`.
2. **Git commit & tag:** commits the bumped files (`chore(release): bump version to X.Y.Z`), creates annotated tag `vX.Y.Z`, and pushes `HEAD` and `--tags` to `origin`.
3. **SHA256 checksum:** streams `https://github.com/<owner>/<repo>/archive/refs/tags/vX.Y.Z.tar.gz` in memory and computes its SHA256 digest.
4. **Formula creation/update:** creates `Formula/<name>.rb` in your tap (or updates only `url` and `sha256` if it already exists).
5. **Tap README sync:** scans all `Formula/*.rb` files in the tap, regenerates the formulas table in `README.md`, commits (`feat(<name>): bump to vX.Y.Z`), and pushes the tap repository.

---

## 4. Install Your Tool with Homebrew

```bash
brew tap my-user/tap
brew install my-cli
```
