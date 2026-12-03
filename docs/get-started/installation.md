# Installation

`tappub` is distributed as a compiled Rust binary via Homebrew or directly from source with Cargo.

---

## Install via Homebrew (Recommended)

```bash
brew tap k-wrk/tap
brew install tappub
```

Verify the installation:

```bash
tappub --help
```

To upgrade to the latest release later:

```bash
brew update && brew upgrade tappub
```

---

## Install from Source (Cargo)

Requires Rust (`cargo` 1.75+):

```bash
cargo install --git https://github.com/k-wrk/tappub.git
```

Or clone and install locally:

```bash
git clone https://github.com/k-wrk/tappub.git
cd tappub
cargo install --path .
```

---

## Prerequisites

- **Git** configured with push access (SSH or HTTPS) to both your project repository and your Homebrew Tap repository.
- **GitHub remote (`origin`)** on your project repository so `tappub` can derive the release archive URL (`https://github.com/<owner>/<repo>/archive/refs/tags/vX.Y.Z.tar.gz`).
