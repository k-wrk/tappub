mod config;
mod formula;
mod git;
mod hash;
mod tap;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;
use config::TappubConfig;
use semver::Version;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(name = "tappub")]
#[command(
    about = "Agnostic CLI to publish and update Homebrew Tap formulas automatically",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Bump patch version (0.1.0 -> 0.1.1) and publish to Homebrew Tap
    Patch,

    /// Bump minor version (0.1.0 -> 0.2.0) and publish to Homebrew Tap
    Minor,

    /// Bump major version (0.1.0 -> 1.0.0) and publish to Homebrew Tap
    Major,

    /// Publish a specific version explicitly (e.g. tappub release 0.2.0)
    Release {
        /// Target version string (SemVer)
        version: String,
    },

    /// Synchronize the Homebrew Tap README.md table with all formulas
    SyncReadme,

    /// Initialize a new tappub.toml in the current directory
    Init,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            init_tappub_toml()?;
            return Ok(());
        }
        Commands::SyncReadme => {
            run_sync_readme()?;
            return Ok(());
        }
        Commands::Patch => run_publish(BumpType::Patch)?,
        Commands::Minor => run_publish(BumpType::Minor)?,
        Commands::Major => run_publish(BumpType::Major)?,
        Commands::Release { version } => run_publish(BumpType::Exact(version))?,
    }

    Ok(())
}

enum BumpType {
    Patch,
    Minor,
    Major,
    Exact(String),
}

fn run_publish(bump: BumpType) -> Result<()> {
    let config_path = PathBuf::from("tappub.toml");
    if !config_path.exists() {
        bail!("No 'tappub.toml' found in the current directory. Run 'tappub init' to create one.");
    }

    let content = fs::read_to_string(&config_path)
        .context("Failed to read tappub.toml")?;
    let mut cfg: TappubConfig = toml::from_str(&content)
        .context("Failed to parse tappub.toml")?;

    println!("{}", "=== TapPub Publishing Workflow ===".bold().cyan());

    // 1. Resolve current and target versions
    let current_ver = Version::parse(&cfg.project.version)
        .with_context(|| format!("Invalid current semver in tappub.toml: '{}'", cfg.project.version))?;

    let target_ver = match bump {
        BumpType::Patch => {
            let mut v = current_ver.clone();
            v.patch += 1;
            v
        }
        BumpType::Minor => {
            let mut v = current_ver.clone();
            v.minor += 1;
            v.patch = 0;
            v
        }
        BumpType::Major => {
            let mut v = current_ver.clone();
            v.major += 1;
            v.minor = 0;
            v.patch = 0;
            v
        }
        BumpType::Exact(ver_str) => {
            Version::parse(&ver_str).with_context(|| format!("Invalid target semver: '{}'", ver_str))?
        }
    };

    let target_ver_str = target_ver.to_string();
    let tag_name = format!("v{}", target_ver_str);

    println!("Current version : {}", current_ver.to_string().yellow());
    println!("Target version  : {}", target_ver_str.green().bold());
    println!("Target git tag  : {}", tag_name.cyan());

    // 2. Detect remote repository from git
    let repo_info = git::get_origin_repo_info()?;
    println!("Origin repository: {}", repo_info.full_name().white().bold());

    // 3. Resolve Homebrew Tap directory using 3 strategies
    println!("\nResolving tap repository for '{}'...", cfg.tap.repo);
    let tap_dir = tap::resolve_tap_dir(&cfg.tap.repo, cfg.tap.path.as_ref())?;
    println!("Found tap repository at: {}", tap_dir.display().to_string().green());

    // 4. Update versions in local files: tappub.toml + hooked files (e.g. Cargo.toml)
    println!("\nUpdating project version in files...");
    cfg.project.version = target_ver_str.clone();
    let updated_toml = toml::to_string_pretty(&cfg)?;
    fs::write(&config_path, updated_toml)?;
    println!("  Updated tappub.toml");

    let mut staged_files = vec!["tappub.toml"];
    for file in &cfg.hooks.files {
        let p = Path::new(file);
        if p.exists() {
            bump_file_version(p, &target_ver_str)?;
            staged_files.push(file);
            println!("  Updated {}", file);
        }
    }

    // 5. Commit and tag release in the current project
    println!("\nCreating git commit and tag...");
    git::commit_and_tag(&target_ver_str, &staged_files)?;
    println!("Pushing commit and tag to origin...");
    git::push_origin(&tag_name)?;

    // 6. Download release tarball and compute sha256 checksum
    let tarball_url = repo_info.release_archive_url(&tag_name);
    println!("\nCalculating SHA256 checksum...");
    let sha256 = hash::calculate_url_sha256(&tarball_url)?;
    println!("SHA256: {}", sha256.green().bold());

    // 7. Update or create formula in tap directory
    let formula_rel = cfg.tap.formula.clone().unwrap_or_else(|| {
        format!("Formula/{}.rb", cfg.project.name)
    });

    println!("\nUpdating Homebrew formula in tap...");
    formula::update_or_create_formula(&tap_dir, &formula_rel, &cfg, &tarball_url, &sha256)?;

    // 8. Automatically synchronize tap README.md with all available formulas
    println!("Synchronizing tap README.md table...");
    if let Err(e) = formula::sync_tap_readme(&tap_dir, &cfg.tap.repo) {
        println!("Warning: failed to synchronize tap README: {}", e);
    }

    // 9. Commit and push in the tap repository
    println!("Committing and pushing to tap repository...");
    commit_and_push_tap(&tap_dir, &cfg.project.name, &target_ver_str, &cfg.tap.branch)?;

    println!(
        "\n{} Successfully published {} {} to {}!\n",
        "DONE!".bold().green(),
        cfg.project.name.cyan(),
        tag_name.yellow(),
        cfg.tap.repo.magenta()
    );

    Ok(())
}

fn run_sync_readme() -> Result<()> {
    let config_path = PathBuf::from("tappub.toml");
    if !config_path.exists() {
        bail!("No 'tappub.toml' found in the current directory.");
    }

    let content = fs::read_to_string(&config_path)?;
    let cfg: TappubConfig = toml::from_str(&content)?;

    let tap_dir = tap::resolve_tap_dir(&cfg.tap.repo, cfg.tap.path.as_ref())?;
    println!("Synchronizing tap README for '{}'...", cfg.tap.repo);
    formula::sync_tap_readme(&tap_dir, &cfg.tap.repo)?;

    let commit_status = Command::new("git")
        .current_dir(&tap_dir)
        .args(["commit", "-am", "docs: sync available formulas table in README"])
        .status()?;

    if commit_status.success() {
        let _ = Command::new("git")
            .current_dir(&tap_dir)
            .args(["push", "origin", &cfg.tap.branch])
            .status();
        println!("Changes committed and pushed to tap.");
    } else {
        println!("Tap README is already up to date.");
    }

    Ok(())
}

fn bump_file_version(file_path: &Path, new_version: &str) -> Result<()> {
    let content = fs::read_to_string(file_path)?;
    let filename = file_path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    if filename == "Cargo.toml" {
        // Regex replace under [package]
        let re = regex::Regex::new(r#"(?m)^version\s*=\s*"[^"]+""#).unwrap();
        let replaced = re.replace(&content, format!("version = \"{}\"", new_version)).to_string();
        fs::write(file_path, replaced)?;
    } else if filename == "package.json" {
        let re = regex::Regex::new(r#""version"\s*:\s*"[^"]+""#).unwrap();
        let replaced = re.replace(&content, format!("\"version\": \"{}\"", new_version)).to_string();
        fs::write(file_path, replaced)?;
    }
    Ok(())
}

fn commit_and_push_tap(tap_dir: &Path, project_name: &str, version: &str, branch: &str) -> Result<()> {
    let msg = format!("feat({}): bump to v{}", project_name, version);
    
    let add_status = Command::new("git")
        .current_dir(tap_dir)
        .args(["add", "."])
        .status()?;

    if !add_status.success() {
        bail!("Failed to git add in tap directory");
    }

    let commit_status = Command::new("git")
        .current_dir(tap_dir)
        .args(["commit", "-m", &msg])
        .status()?;

    if !commit_status.success() {
        println!("No changes to commit in tap repository.");
        return Ok(());
    }

    let push_status = Command::new("git")
        .current_dir(tap_dir)
        .args(["push", "origin", branch])
        .status()?;

    if !push_status.success() {
        bail!("Failed to git push in tap directory. Please verify branch '{}'", branch);
    }

    Ok(())
}

fn init_tappub_toml() -> Result<()> {
    let target = Path::new("tappub.toml");
    if target.exists() {
        bail!("tappub.toml already exists in the current directory.");
    }

    // Auto-detect project info
    let current_dir = std::env::current_dir()?;
    let dir_name = current_dir.file_name().and_then(|n| n.to_str()).unwrap_or("app");

    let is_cargo = Path::new("Cargo.toml").exists();
    let is_go = Path::new("go.mod").exists();

    let build_type = if is_cargo {
        "cargo"
    } else if is_go {
        "go"
    } else {
        "binary"
    };

    let template = format!(
r#"[project]
name = "{}"
version = "0.1.0"
description = "My awesome CLI tool"
license = "MIT"
homepage = ""

[tap]
repo = "k-wrk/homebrew-tap"

[build]
type = "{}"
dependencies = []
build_dependencies = []

[hooks]
files = []
"#,
        dir_name, build_type
    );

    fs::write(target, template)?;
    println!("Created tappub.toml successfully!");
    Ok(())
}
