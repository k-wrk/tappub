use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TappubConfig {
    pub project: ProjectConfig,
    pub tap: TapConfig,
    pub build: BuildConfig,
    #[serde(default)]
    pub hooks: HooksConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub description: String,
    pub license: String,
    #[serde(default)]
    pub homepage: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TapConfig {
    pub repo: String,                   // e.g. "k-wrk/homebrew-tap"
    #[serde(default)]
    pub path: Option<PathBuf>,          // Explicit local path (Strategy 3)
    #[serde(default)]
    pub formula: Option<String>,        // Defaults to "Formula/{project.name}.rb"
    #[serde(default = "default_branch")]
    pub branch: String,                 // Defaults to "main"
}

fn default_branch() -> String {
    "main".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BuildConfig {
    #[serde(rename = "type")]
    pub build_type: String,             // "cargo", "go", "make", "cmake", "binary"
    #[serde(default)]
    pub dependencies: Vec<String>,      // Runtime dependencies in Homebrew
    #[serde(default)]
    pub build_dependencies: Vec<String>,// Build-time dependencies (:build)
    #[serde(default)]
    pub main_package: Option<String>,   // Specific to Go (e.g. "./cmd/cinder")
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct HooksConfig {
    #[serde(default)]
    pub files: Vec<String>,             // Files to bump version in (e.g. "Cargo.toml")
}
