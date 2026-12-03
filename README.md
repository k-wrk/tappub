<p align="center">
  <img src="docs/assets/tappub-mascot.png" alt="tappub Mascot" width="140" />
</p>

# tappub

A language-agnostic CLI tool written in Rust to automate releasing software and publishing formulas directly to a **Homebrew Tap**.

Like `npm publish` or `cargo publish`, but for **Homebrew Taps**.

- **Documentation:** [https://k-wrk.github.io/tappub/](https://k-wrk.github.io/tappub/)

---

## Features

- **Language-Agnostic:** Works with projects written in Rust, Go, C/C++, Make, Zig, Python, or pre-built binaries.
- **Version Management:** Increments `patch`, `minor`, or `major` versions directly in `tappub.toml`.
- **Atomic Git Releases:** Creates the release commit, annotated Git tag (`vX.Y.Z`), and pushes to origin.
- **Checksum Calculation:** Downloads the release tarball directly from GitHub and computes the `sha256` checksum in memory.
- **Smart Tap Discovery (3 Strategies):**
  1. *Explicit Path:* Configured via `[tap] path = "..."`.
  2. *Local Discovery:* Finds sibling folders (`../homebrew-tap` or `~/Project/<owner>/<tap>`) and installed taps via `brew --repository`.
  3. *Cached Clone:* Automatically clones the tap repository into `~/.cache/tappub/repos/` if not found locally.
- **Ruby Formula Generation & Updates:** Generates standard Homebrew formulas (`Formula/<name>.rb`) or updates existing `url` and `sha256` fields.
- **Tap README Auto-Sync:** Automatically updates the available formulas table and current versions in the tap's `README.md`.

---

## Installation

### Via Homebrew (Recommended)

```bash
brew tap k-wrk/tap
brew install tappub
```

### From Source (via Cargo)

```bash
cargo install --git https://github.com/k-wrk/tappub.git
```

---

## Quick Start

### 1. Initialize Configuration

In the root of any project you want to distribute via Homebrew, run:

```bash
tappub init
```

This generates a `tappub.toml` configuration file:

```toml
[project]
name = "my-cli"
version = "0.1.0"
description = "A useful command-line tool"
license = "MIT"
homepage = "https://github.com/my-user/my-cli"

[tap]
repo = "my-user/homebrew-tap"
path = "../homebrew-tap"        # Optional: override local directory path

[build]
# Supported: "cargo", "go", "cmake", "make", "binary"
type = "cargo"
build_dependencies = ["rust"]
dependencies = []

[hooks]
# Files where version = "x.y.z" should be automatically bumped
files = ["Cargo.toml"]
```

### 2. Publish Releases

```bash
# Bump patch version: 0.1.0 -> 0.1.1
tappub patch

# Bump minor version: 0.1.0 -> 0.2.0
tappub minor

# Bump major version: 0.1.0 -> 1.0.0
tappub major

# Or publish a specific version explicitly:
tappub release 1.2.0
```

---

## Commands

| Command | Description |
| :--- | :--- |
| `tappub patch` | Bumps patch version (`x.y.Z+1`), updates manifests, creates tag, and updates tap |
| `tappub minor` | Bumps minor version (`x.Y+1.0`), updates manifests, creates tag, and updates tap |
| `tappub major` | Bumps major version (`X+1.0.0`), updates manifests, creates tag, and updates tap |
| `tappub release <ver>` | Publishes a specific version string |
| `tappub sync-readme` | Scans all `Formula/*.rb` in the tap and synchronizes the tap `README.md` |
| `tappub init` | Generates a starter `tappub.toml` in the current directory |

---

## Supported Build Types

| Type | Generated Formula Behavior |
| :--- | :--- |
| `cargo` / `rust` | Runs `cargo install *std_cargo_args` |
| `go` / `golang` | Runs `go build *std_go_args ./cmd/...` |
| `cmake` | Runs `cmake -S . -B build` followed by build and install |
| `make` | Runs `make install PREFIX=#{prefix}` |
| `binary` | Directly installs pre-compiled binary via `bin.install` |

---

## License

Distributed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`).  
See [`LICENSE`](LICENSE) for details.
