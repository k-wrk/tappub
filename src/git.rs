use anyhow::{bail, Context, Result};
use std::process::Command;

pub struct RepoInfo {
    pub owner: String,
    pub name: String,
}

impl RepoInfo {
    pub fn full_name(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    pub fn release_archive_url(&self, tag: &str) -> String {
        format!("https://github.com/{}/{}/archive/refs/tags/{}.tar.gz", self.owner, self.name, tag)
    }
}

pub fn get_origin_repo_info() -> Result<RepoInfo> {
    let output = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
        .context("Failed to get git remote url. Make sure git is available.")?;

    if !output.status.success() {
        bail!("Current directory does not have a git remote 'origin'.");
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    parse_github_url(&url)
}

pub fn parse_github_url(url: &str) -> Result<RepoInfo> {
    // Examples:
    // git@github.com:k-wrk/Sub-LLama.git
    // https://github.com/k-wrk/Sub-LLama.git
    // https://github.com/k-wrk/Sub-LLama
    let cleaned = url.trim_end_matches(".git");

    if let Some(pos) = cleaned.find("github.com:") {
        let parts: Vec<&str> = cleaned[(pos + 11)..].split('/').collect();
        if parts.len() >= 2 {
            return Ok(RepoInfo {
                owner: parts[0].to_string(),
                name: parts[1].to_string(),
            });
        }
    } else if let Some(pos) = cleaned.find("github.com/") {
        let parts: Vec<&str> = cleaned[(pos + 11)..].split('/').collect();
        if parts.len() >= 2 {
            return Ok(RepoInfo {
                owner: parts[0].to_string(),
                name: parts[1].to_string(),
            });
        }
    }

    bail!("Could not parse GitHub owner and repository from remote URL: {}", url)
}

pub fn ensure_clean_git_workspace() -> Result<()> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .context("Failed to check git status")?;

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    // Allow if only tappub.toml or nothing is modified
    if !text.is_empty() {
        let lines: Vec<&str> = text.lines().collect();
        let only_tappub = lines.iter().all(|l| l.contains("tappub.toml") || l.contains("Cargo.toml"));
        if !only_tappub {
            println!("Note: Git workspace has uncommitted changes.");
        }
    }
    Ok(())
}

pub fn commit_and_tag(version: &str, files: &[&str]) -> Result<()> {
    for f in files {
        let _ = Command::new("git").args(["add", f]).status();
    }

    let tag_name = format!("v{}", version);
    let commit_msg = format!("chore(release): bump version to {}", version);

    let status = Command::new("git")
        .args(["commit", "-m", &commit_msg])
        .status()?;

    if !status.success() {
        println!("Nothing to commit or commit failed. Proceeding with tag...");
    }

    let tag_status = Command::new("git")
        .args(["tag", "-a", &tag_name, "-m", &format!("Release {}", tag_name)])
        .status()?;

    if !tag_status.success() {
        bail!("Failed to create git tag {}", tag_name);
    }

    Ok(())
}

pub fn push_origin(tag_name: &str) -> Result<()> {
    let status = Command::new("git")
        .args(["push", "origin", "HEAD", "--tags"])
        .status()?;

    if !status.success() {
        bail!("Failed to push git commit and tag {} to origin", tag_name);
    }

    Ok(())
}
