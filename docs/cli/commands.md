# CLI Commands Reference

Run `tappub --help` at any time to see the available subcommands.

---

## `tappub init`

Creates a starter `tappub.toml` in the current directory.

```bash
tappub init
```

- Auto-detects `Cargo.toml` (`cargo`), `go.mod` (`go`), or defaults to `binary`.
- Uses the current directory name as `project.name`.
- Fails safely if `tappub.toml` already exists.

---

## `tappub patch`

Bumps the **patch** version (`X.Y.Z` → `X.Y.(Z+1)`), updates hooked files, commits, creates annotated tag `vX.Y.(Z+1)`, pushes to `origin`, downloads the GitHub tarball to compute SHA256, updates the Homebrew formula, syncs the tap `README.md`, and pushes the tap.

```bash
tappub patch
```

---

## `tappub minor`

Bumps the **minor** version (`X.Y.Z` → `X.(Y+1).0`) and runs the full publish workflow.

```bash
tappub minor
```

---

## `tappub major`

Bumps the **major** version (`X.Y.Z` → `(X+1).0.0`) and runs the full publish workflow.

```bash
tappub major
```

---

## `tappub release <version>`

Publishes an explicit SemVer string (without a leading `v`).

```bash
tappub release 1.0.0
```

---

## `tappub sync-readme`

Scans every `Formula/*.rb` in your configured Homebrew Tap, regenerates the **Available Formulas** table and `brew upgrade` block in the tap's `README.md`, commits, and pushes.

```bash
tappub sync-readme
```

Useful when you manually add, edit, or remove a formula in your tap repository.
