use crate::config::TappubConfig;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct FormulaSummary {
    pub name: String,
    pub version: String,
    pub description: String,
    pub homepage: String,
}

pub fn update_or_create_formula(
    tap_dir: &Path,
    formula_rel_path: &str,
    cfg: &TappubConfig,
    tarball_url: &str,
    sha256: &str,
) -> Result<()> {
    let formula_file = tap_dir.join(formula_rel_path);

    if let Some(parent) = formula_file.parent() {
        fs::create_dir_all(parent)?;
    }

    if formula_file.exists() {
        let content = fs::read_to_string(&formula_file)
            .with_context(|| format!("Failed to read existing formula {}", formula_file.display()))?;

        let updated = update_formula_content(&content, tarball_url, sha256);
        fs::write(&formula_file, updated)?;
        println!("Updated existing formula: {}", formula_file.display());
    } else {
        let generated = generate_new_formula(cfg, tarball_url, sha256);
        fs::write(&formula_file, generated)?;
        println!("Created new formula: {}", formula_file.display());
    }

    Ok(())
}

fn update_formula_content(content: &str, new_url: &str, new_sha: &str) -> String {
    let mut lines = Vec::new();
    let url_re = regex::Regex::new(r#"^\s*url\s+"[^"]+""#).unwrap();
    let sha_re = regex::Regex::new(r#"^\s*sha256\s+"[^"]+""#).unwrap();

    for line in content.lines() {
        if url_re.is_match(line) {
            lines.push(format!("  url \"{}\"", new_url));
        } else if sha_re.is_match(line) {
            lines.push(format!("  sha256 \"{}\"", new_sha));
        } else {
            lines.push(line.to_string());
        }
    }

    lines.join("\n") + "\n"
}

fn generate_new_formula(cfg: &TappubConfig, tarball_url: &str, sha256: &str) -> String {
    let class_name = to_camel_case(&cfg.project.name);
    let homepage = cfg
        .project
        .homepage
        .as_deref()
        .unwrap_or("https://github.com");

    let mut out = String::new();
    out.push_str(&format!("class {} < Formula\n", class_name));
    out.push_str(&format!("  desc \"{}\"\n", cfg.project.description));
    out.push_str(&format!("  homepage \"{}\"\n", homepage));
    out.push_str(&format!("  url \"{}\"\n", tarball_url));
    out.push_str(&format!("  sha256 \"{}\"\n", sha256));
    out.push_str(&format!("  license \"{}\"\n\n", cfg.project.license));

    for dep in &cfg.build.build_dependencies {
        out.push_str(&format!("  depends_on \"{}\" => :build\n", dep));
    }

    for dep in &cfg.build.dependencies {
        out.push_str(&format!("  depends_on \"{}\"\n", dep));
    }

    out.push_str("\n  def install\n");
    match cfg.build.build_type.as_str() {
        "cargo" | "rust" => {
            out.push_str("    system \"cargo\", \"install\", *std_cargo_args\n");
        }
        "go" | "golang" => {
            let pkg = cfg.build.main_package.as_deref().unwrap_or(".");
            out.push_str(&format!(
                "    system \"go\", \"build\", *std_go_args(ldflags: \"-s -w\"), \"{}\"\n",
                pkg
            ));
        }
        "make" => {
            out.push_str("    system \"make\", \"install\", \"PREFIX=#{prefix}\"\n");
        }
        "cmake" => {
            out.push_str("    system \"cmake\", \"-S\", \".\", \"-B\", \"build\", *std_cmake_args\n");
            out.push_str("    system \"cmake\", \"--build\", \"build\"\n");
            out.push_str("    system \"cmake\", \"--install\", \"build\"\n");
        }
        _ => {
            out.push_str(&format!("    bin.install \"{}\"\n", cfg.project.name));
        }
    }
    out.push_str("  end\n\n");

    out.push_str("  test do\n");
    out.push_str(&format!(
        "    assert_match \"{}\", shell_output(\"#{{bin}}/{}\")\n",
        cfg.project.name, cfg.project.name
    ));
    out.push_str("  end\n");
    out.push_str("end\n");

    out
}

pub fn scan_formulas_in_tap(tap_dir: &Path) -> Result<Vec<FormulaSummary>> {
    let formula_dir = tap_dir.join("Formula");
    let mut summaries = Vec::new();

    if !formula_dir.exists() {
        return Ok(summaries);
    }

    let desc_re = regex::Regex::new(r#"desc\s+"([^"]+)""#).unwrap();
    let homepage_re = regex::Regex::new(r#"homepage\s+"([^"]+)""#).unwrap();
    let url_tag_re = regex::Regex::new(r#"/tags/v?([0-9]+\.[0-9]+\.[0-9]+[^"/]*)\.tar\.gz"#).unwrap();
    let version_re = regex::Regex::new(r#"version\s+"([^"]+)""#).unwrap();

    let entries = fs::read_dir(&formula_dir)?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("rb") {
            let name = p.file_stem().unwrap().to_str().unwrap().to_string();
            let content = fs::read_to_string(&p).unwrap_or_default();

            let description = desc_re
                .captures(&content)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| "CLI tool".to_string());

            let homepage = homepage_re
                .captures(&content)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| format!("https://github.com/k-wrk/{}", name));

            let version = if let Some(caps) = url_tag_re.captures(&content) {
                caps.get(1).unwrap().as_str().to_string()
            } else if let Some(caps) = version_re.captures(&content) {
                caps.get(1).unwrap().as_str().to_string()
            } else {
                "latest".to_string()
            };

            summaries.push(FormulaSummary {
                name,
                version,
                description,
                homepage,
            });
        }
    }

    summaries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(summaries)
}

pub fn sync_tap_readme(tap_dir: &Path, tap_repo: &str) -> Result<()> {
    let readme_path = tap_dir.join("README.md");
    let formulas = scan_formulas_in_tap(tap_dir)?;

    let mut table_rows = String::new();
    for f in &formulas {
        table_rows.push_str(&format!(
            "| **[`{}`]({})** | `{}` | {} | `brew install {}` |\n",
            f.name, f.homepage, f.version, f.description, f.name
        ));
    }

    let mut upgrade_cmds = String::new();
    for f in &formulas {
        upgrade_cmds.push_str(&format!("brew upgrade {}\n", f.name));
    }

    let new_readme = format!(
r#"# Homebrew Tap (`{}`)

Official Homebrew Tap for **[k-wrk](https://github.com/k-wrk)** tools and utilities.

## How to Install

First, add this tap to your Homebrew installation:

```bash
brew tap {}
```

Then install any of the available formulas:

```bash
brew install <formula>
```

---

## Available Formulas

| Formula | Version | Description | Install Command |
| :--- | :--- | :--- | :--- |
{}
---

## Updating Formulas

To update installed tools to the latest release:

```bash
brew update
{}```

---

## License

Each tool is distributed under its own respective license. Refer to the respective formula or repository for details.
"#,
        tap_repo, tap_repo, table_rows, upgrade_cmds
    );

    fs::write(&readme_path, new_readme)?;
    println!("Synchronized {} with {} formulas", readme_path.display(), formulas.len());
    Ok(())
}

fn to_camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize = true;
    for c in s.chars() {
        if c == '-' || c == '_' {
            capitalize = true;
        } else if capitalize {
            result.extend(c.to_uppercase());
            capitalize = false;
        } else {
            result.push(c);
        }
    }
    result
}
