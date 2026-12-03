# Versioning & Hooks

`tappub` uses **Semantic Versioning (SemVer)** (`MAJOR.MINOR.PATCH`) and manages Git commits, annotated tags, and manifest hooks atomically.

---

## SemVer Bump Rules

Given a current version of `1.2.3` in `tappub.toml`:

| Command | Next Version | Git Tag | When to Use |
| :--- | :---: | :---: | :--- |
| `tappub patch` | `1.2.4` | `v1.2.4` | Bug fixes, security patches, internal improvements |
| `tappub minor` | `1.3.0` | `v1.3.0` | Backward-compatible new features |
| `tappub major` | `2.0.0` | `v2.0.0` | Breaking CLI, config, or behavior changes |
| `tappub release 2.1.0` | `2.1.0` | `v2.1.0` | Explicit SemVer target |

---

## Manifest Hooks

List additional project manifests in `[hooks] files` so their version stays in sync with `tappub.toml`:

```toml
[hooks]
files = ["Cargo.toml"]
```

Currently supported automatic version updaters:

- **`Cargo.toml`** — updates the first `version = "..."` line under `[package]`.
- **`package.json`** — updates the `"version": "..."` field.

All modified files (`tappub.toml` plus every hooked file) are automatically staged and committed together as:

```text
chore(release): bump version to X.Y.Z
```

Followed by an annotated Git tag `vX.Y.Z` pushed to `origin`.
