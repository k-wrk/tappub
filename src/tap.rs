use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Resolves the local filesystem path to the Homebrew tap repository
/// using 3 distinct strategies:
/// 1. Explicit path in `tappub.toml` (`[tap] path = "..."`).
/// 2. Local discovery:
///    a) Sibling directory `../<repo_name>` or `../homebrew-tap` or `../tap`.
///    b) User project directory matching owner/name.
///    c) Homebrew internal installed tap directory (`$(brew --repository <repo>)`).
/// 3. Automatic temporary clone fallback in `~/.cache/tappub/repos/<repo>`.
pub fn resolve_tap_dir(tap_repo: &str, explicit_path: Option<&PathBuf>) -> Result<PathBuf> {
    // Strategy 1: Explicit path
    if let Some(path) = explicit_path {
        let expanded = expand_tilde(path);
        if expanded.exists() && expanded.join(".git").exists() {
            return Ok(expanded);
        } else if expanded.exists() {
            bail!("Configured tap path '{}' exists but is not a valid git repository", expanded.display());
        } else {
            bail!("Configured tap path '{}' does not exist", expanded.display());
        }
    }

    // Strategy 2: Local Discovery
    let repo_short_name = tap_repo.split('/').last().unwrap_or(tap_repo);
    let owner = tap_repo.split('/').next().unwrap_or("");
    
    let mut candidates = vec![
        format!("../{}", repo_short_name),
        "../homebrew-tap".to_string(),
        "../tap".to_string(),
    ];

    if let Ok(home) = std::env::var("HOME") {
        candidates.push(format!("{}/Project/{}/{}", home, owner, repo_short_name));
        candidates.push(format!("{}/Projects/{}/{}", home, owner, repo_short_name));
    }

    for c in &candidates {
        let p = PathBuf::from(c);
        if p.exists() && p.join(".git").exists() {
            let canon = p.canonicalize().context("Failed to canonicalize tap path")?;
            let _ = Command::new("git")
                .current_dir(&canon)
                .args(["pull", "--rebase"])
                .output();
            return Ok(canon);
        }
    }

    // Check Homebrew installed tap location via `brew --repository <tap_repo>`
    if let Ok(output) = Command::new("brew").args(["--repository", tap_repo]).output() {
        if output.status.success() {
            let path_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let p = PathBuf::from(&path_str);
            if p.exists() && p.join(".git").exists() {
                let _ = Command::new("git")
                    .current_dir(&p)
                    .args(["pull", "--rebase"])
                    .output();
                return Ok(p);
            }
        }
    }

    // Strategy 3: Automatic Clone Fallback into Cache
    let cache_dir = get_cache_dir()?.join("repos").join(tap_repo);
    if cache_dir.exists() && cache_dir.join(".git").exists() {
        // Tap already cloned in cache, pull latest changes
        let _ = Command::new("git")
            .current_dir(&cache_dir)
            .args(["pull", "--ff-only"])
            .output();
        return Ok(cache_dir);
    }

    println!("Tap repository not found locally. Cloning {} into cache...", tap_repo);
    let _ = std::fs::create_dir_all(cache_dir.parent().unwrap());
    
    // Try SSH clone first, fallback to HTTPS
    let git_ssh = format!("git@github.com:{}.git", tap_repo);
    let clone_res = Command::new("git")
        .args(["clone", &git_ssh, cache_dir.to_str().unwrap()])
        .output();

    let success = match clone_res {
        Ok(ref out) if out.status.success() => true,
        _ => {
            let git_https = format!("https://github.com/{}.git", tap_repo);
            Command::new("git")
                .args(["clone", &git_https, cache_dir.to_str().unwrap()])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    };

    if !success {
        bail!("Failed to clone tap repository '{}'. Please check permissions or specify 'path' in tappub.toml", tap_repo);
    }

    Ok(cache_dir)
}

fn expand_tilde(path: &Path) -> PathBuf {
    if let Some(path_str) = path.to_str() {
        if path_str.starts_with("~/") {
            if let Ok(home) = std::env::var("HOME") {
                return PathBuf::from(home).join(&path_str[2..]);
            }
        }
    }
    path.to_path_buf()
}

fn get_cache_dir() -> Result<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        return Ok(PathBuf::from(xdg).join("tappub"));
    }
    let home = std::env::var("HOME").context("HOME not set")?;
    Ok(PathBuf::from(home).join(".cache").join("tappub"))
}
