# Tap Discovery

`tappub` needs a local Git working copy of your Homebrew Tap repository (`[tap] repo`) to update `Formula/<name>.rb`, sync `README.md`, and push. It resolves the tap directory automatically using **3 ordered strategies**.

---

## Strategy 1: Explicit Path

If `[tap] path` is set in `tappub.toml`, `tappub` uses that exact directory (supporting `~/` home expansion):

```toml
[tap]
repo = "k-wrk/homebrew-tap"
path = "~/Project/k-wrk/homebrew-tap"
```

If the configured path does not exist or is not a Git repository, `tappub` fails immediately with a clear error rather than guessing.

---

## Strategy 2: Local Discovery

When `path` is omitted, `tappub` searches common local locations and runs `git pull --rebase` on the first match:

1. Sibling directories relative to your project:
   - `../<repo-name>` (e.g. `../homebrew-tap`)
   - `../homebrew-tap`
   - `../tap`
2. Standard project roots under `$HOME`:
   - `~/Project/<owner>/<repo-name>`
   - `~/Projects/<owner>/<repo-name>`
3. Homebrew's own installed tap location via:
   ```bash
   brew --repository <owner>/<repo>
   ```

---

## Strategy 3: Cached Clone Fallback

If no local clone is found, `tappub` automatically clones your tap repository into its cache directory:

```text
$XDG_CACHE_HOME/tappub/repos/<owner>/<repo>
# or ~/.cache/tappub/repos/<owner>/<repo>
```

- Attempts SSH (`git@github.com:<owner>/<repo>.git`) first, then falls back to HTTPS (`https://github.com/<owner>/<repo>.git`).
- On subsequent runs, refreshes the cached clone with `git pull --ff-only`.
