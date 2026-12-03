# Custom Formulas

`tappub` never overwrites hand-tuned Ruby formulas.

---

## How Updates Work

- **First release (formula does not exist):** `tappub` generates a complete `Formula/<name>.rb` using `[project]` and `[build]` settings from `tappub.toml`.
- **Subsequent releases (formula already exists):** `tappub` reads the existing file and **only replaces the `url "..."` and `sha256 "..."` lines**.

Every other line in your formula — custom `def install` logic, shell completions, man pages, `caveats`, `service` blocks, and `test do` assertions — is preserved verbatim.

---

## Tip: Non-Interactive `test do` for TUI Apps

Generated formulas default to:

```ruby
test do
  assert_match "my-cli", shell_output("#{bin}/my-cli")
end
```

If your binary launches an interactive TUI when invoked with no arguments, edit `Formula/<name>.rb` once after the initial publish to pass `--help` or `--version`:

```ruby
test do
  assert_match "my-cli", shell_output("#{bin}/my-cli --help")
end
```

All future `tappub patch`, `tappub minor`, and `tappub major` runs will keep that `test do` block intact.
