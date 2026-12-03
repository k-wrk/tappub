---
title: tappub — One-Command Homebrew Tap Publisher
hide:
  - navigation
  - toc
---

<div class="tappub-landing" markdown>

<div class="tappub-hero" markdown>
<img src="assets/tappub-mascot.png" alt="tappub Mascot" class="tappub-mascot" />

<h1 class="tappub-hero-title">Publish <span class="tappub-hero-accent">Homebrew Tap</span> releases in one command.</h1>

<p class="tappub-hero-subtitle">
<strong>tappub</strong> is a language-agnostic CLI written in Rust — like <code>npm publish</code> or <code>cargo publish</code>, built for Homebrew Taps. Bump SemVer, tag Git, compute SHA256 tarballs, update Ruby formulas, and sync your Tap README automatically.
</p>

<div class="tappub-install-box" markdown>
```bash
brew tap k-wrk/tap && brew install tappub
```
</div>

<div class="tappub-cta-row" markdown>
[Get Started →](get-started/quickstart.md){ .md-button .md-button--primary }
[tappub.toml Reference](configuration/tappub-toml.md){ .md-button }
[CLI Commands](cli/commands.md){ .md-button }
[GitHub](https://github.com/k-wrk/tappub){ .md-button }
</div>
</div>

---

<div class="tappub-split" markdown>
<div class="tappub-panel" markdown>
<div class="tappub-panel__header">
  <span>tappub.toml</span>
  <span class="tappub-panel__tag">Config</span>
</div>

```toml
[project]
name = "konvey"
version = "1.0.0"
description = "Fast native Docker deployer over SSH"
license = "Apache-2.0"
homepage = "https://github.com/k-wrk/Konvey"

[tap]
repo = "k-wrk/homebrew-tap"
branch = "main"

[build]
type = "make"
build_dependencies = ["openjdk"]
dependencies = []

[hooks]
files = []
```
</div>

<div class="tappub-panel" markdown>
<div class="tappub-panel__header">
  <span>$ tappub minor</span>
  <span class="tappub-panel__tag">Publish</span>
</div>

```text
=== TapPub Publishing Workflow ===
Current version : 1.0.0
Target version  : 1.1.0
Target git tag  : v1.1.0
Origin repository: k-wrk/Konvey

Found tap repository at: ~/Project/k-wrk/homebrew-tap
  Updated tappub.toml
  Created commit & tag v1.1.0 → pushed to origin

Fetching tarball to compute sha256 checksum...
SHA256: 745dd6f7f3cdc4eddba2c7d017e38011f08fecf04f54207121...

Updated existing formula: Formula/konvey.rb
Synchronized README.md with 5 formulas
DONE! Published konvey v1.1.0 to k-wrk/homebrew-tap!
```
</div>
</div>

---

<h2 class="tappub-section-title">How every release flows</h2>

<div class="tappub-pipeline">
  <div class="tappub-step">
    <span class="tappub-step__num">01</span>
    <div class="tappub-step__title">Bump &amp; Tag</div>
    <div class="tappub-step__desc">Updates <code>tappub.toml</code> and hooked manifests, creates an annotated <code>vX.Y.Z</code> tag, and pushes to origin.</div>
  </div>
  <div class="tappub-step">
    <span class="tappub-step__num">02</span>
    <div class="tappub-step__title">Stream SHA256</div>
    <div class="tappub-step__desc">Downloads the GitHub release tarball in memory and calculates its exact SHA256 checksum.</div>
  </div>
  <div class="tappub-step">
    <span class="tappub-step__num">03</span>
    <div class="tappub-step__title">Update Formula</div>
    <div class="tappub-step__desc">Generates <code>Formula/&lt;name&gt;.rb</code> or surgically updates only <code>url</code> and <code>sha256</code> on custom formulas.</div>
  </div>
  <div class="tappub-step">
    <span class="tappub-step__num">04</span>
    <div class="tappub-step__title">Sync Tap README</div>
    <div class="tappub-step__desc">Scans every formula in your tap, refreshes the versions table in <code>README.md</code>, and pushes to GitHub.</div>
  </div>
</div>

---

<h2 class="tappub-section-title">Works with every language</h2>

<div class="grid cards" markdown>

-   :lucide-box: **Rust &amp; Cargo**

    ---

    Generates `cargo install *std_cargo_args` formulas and automatically bumps `Cargo.toml` versions via hooks.

    [Build Types Guide →](guides/build-types.md)

-   :lucide-terminal: **Go, Make &amp; CMake**

    ---

    Built-in templates for `go build`, `make install PREFIX=#{prefix}` (ideal for Gradle/GraalVM, Zig, C), and CMake projects.

    [Build Types Guide →](guides/build-types.md)

-   :lucide-folder-search: **3-Strategy Tap Discovery**

    ---

    Finds your tap automatically via explicit path, sibling/project directories, `brew --repository`, or cached clone.

    [Tap Discovery →](configuration/tap-discovery.md)

-   :lucide-file-code: **Custom Formula Safe**

    ---

    Already have a tailored `Formula/<name>.rb`? `tappub` preserves your `install` and `test do` blocks untouched.

    [Custom Formulas →](guides/custom-formulas.md)

</div>

</div>
