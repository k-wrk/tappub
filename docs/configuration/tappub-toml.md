# `tappub.toml` Reference

`tappub.toml` lives in the root of your project repository and declares project metadata, target Homebrew Tap settings, build strategy, and version hooks.

---

## Full Example

```toml
[project]
name = "tappub"
version = "1.0.0"
description = "Agnostic CLI to publish and update Homebrew Tap formulas automatically"
license = "GPL-3.0-or-later"
homepage = "https://github.com/k-wrk/tappub"

[tap]
repo = "k-wrk/homebrew-tap"
branch = "main"
# path = "../homebrew-tap"
# formula = "Formula/tappub.rb"

[build]
type = "cargo"
dependencies = []
build_dependencies = ["rust"]
# main_package = "./cmd/my-cli"

[hooks]
files = ["Cargo.toml"]
```

---

## `[project]`

| Key | Type | Required | Description |
| :--- | :--- | :---: | :--- |
| `name` | `string` | Yes | Formula and binary name (e.g. `"my-cli"` → class `MyCli` in `Formula/my-cli.rb`). |
| `version` | `string` | Yes | Current SemVer version (`MAJOR.MINOR.PATCH`). Automatically updated on release. |
| `description` | `string` | Yes | Short description placed in Homebrew's `desc "..."` field and the tap README table. |
| `license` | `string` | Yes | SPDX license identifier (e.g. `"MIT"`, `"Apache-2.0"`, `"GPL-3.0-or-later"`). |
| `homepage` | `string` | No | Project homepage URL (defaults to `"https://github.com"` if omitted). |

---

## `[tap]`

| Key | Type | Required | Description |
| :--- | :--- | :---: | :--- |
| `repo` | `string` | Yes | GitHub tap repository in `owner/repo` format (e.g. `"k-wrk/homebrew-tap"`). |
| `branch` | `string` | No | Target Git branch in the tap repository. Defaults to `"main"`. |
| `path` | `string` | No | Explicit local filesystem path to your tap clone (supports `~/` expansion). |
| `formula` | `string` | No | Relative path to the Ruby formula inside the tap. Defaults to `"Formula/<project.name>.rb"`. |

---

## `[build]`

| Key | Type | Required | Description |
| :--- | :--- | :---: | :--- |
| `type` | `string` | Yes | Build system preset: `"cargo"` / `"rust"`, `"go"` / `"golang"`, `"make"`, `"cmake"`, or `"binary"`. |
| `build_dependencies` | `string[]` | No | Homebrew formulas added as `depends_on "<dep>" => :build` (only needed during compilation). |
| `dependencies` | `string[]` | No | Homebrew formulas added as runtime `depends_on "<dep>"` (e.g. `["ffmpeg"]`). |
| `main_package` | `string` | No | Go-only: package path passed to `go build` (defaults to `"."`, e.g. `"./cmd/app"`). |

---

## `[hooks]`

| Key | Type | Required | Description |
| :--- | :--- | :---: | :--- |
| `files` | `string[]` | No | Additional project manifest files whose version string should be bumped automatically before tagging. Currently supports `Cargo.toml` and `package.json`. |
