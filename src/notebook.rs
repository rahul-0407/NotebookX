use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notebook {
    #[serde(default = "default_nbformat")]
    pub nbformat: u32,
    #[serde(default = "default_nbformat_minor")]
    pub nbformat_minor: u32,
    #[serde(default)]
    pub metadata: Value,
    #[serde(default)]
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    #[serde(rename = "cell_type", default = "default_cell_type")]
    pub cell_type: String,
    #[serde(default)]
    pub metadata: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_count: Option<Value>,
    #[serde(default)]
    pub outputs: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Value>,
    #[serde(default)]
    pub source: Source,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Source {
    Text(String),
    Lines(Vec<String>),
}

impl Default for Source {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

impl Notebook {
    pub fn new() -> Self {
        Self {
            nbformat: 4,
            nbformat_minor: 5,
            metadata: serde_json::json!({
                "kernelspec": {
                    "display_name": "Python 3",
                    "language": "python",
                    "name": "python3"
                },
                "language_info": { "name": "python" }
            }),
            // A fresh Jupyter notebook starts with one empty code cell.
            cells: vec![Cell::new("code")],
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        let content =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("parsing notebook {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let content = serde_json::to_vec_pretty(self).context("serializing notebook")?;
        atomic_write(path, &content)
            .with_context(|| format!("safely saving notebook {}", path.display()))
    }
}

/// Write beside the destination, then replace it. On Windows, rename does not
/// replace an existing file, so rotate the old file to a temporary backup and
/// roll it back if the final rename fails.
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .context("notebook path has no file name")?
        .to_string_lossy();
    let suffix = std::process::id();
    let temp_path = parent.join(format!(".{file_name}.{suffix}.tmp"));
    let backup_path = parent.join(format!(".{file_name}.{suffix}.bak"));

    if temp_path.exists() {
        fs::remove_file(&temp_path).context("removing stale notebook temporary file")?;
    }
    if let Err(error) = fs::write(&temp_path, bytes) {
        let _ = fs::remove_file(&temp_path);
        return Err(error).context("writing notebook temporary file");
    }

    if cfg!(windows) && path.exists() {
        if backup_path.exists() {
            if let Err(error) = fs::remove_file(&backup_path) {
                let _ = fs::remove_file(&temp_path);
                return Err(error).context("removing stale notebook backup");
            }
        }
        if let Err(error) = fs::rename(path, &backup_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(error).context("moving previous notebook to backup");
        }
        match fs::rename(&temp_path, path) {
            Ok(()) => {
                let _ = fs::remove_file(&backup_path);
                Ok(())
            }
            Err(error) => {
                let _ = fs::rename(&backup_path, path);
                let _ = fs::remove_file(&temp_path);
                Err(error).context("replacing notebook after backup")
            }
        }
    } else {
        match fs::rename(&temp_path, path) {
            Ok(()) => Ok(()),
            Err(error) => {
                let _ = fs::remove_file(&temp_path);
                Err(error).context("renaming notebook temporary file")
            }
        }
    }
}

impl Cell {
    pub fn new(cell_type: &str) -> Self {
        Self {
            cell_type: cell_type.to_owned(),
            metadata: serde_json::json!({}),
            execution_count: None,
            outputs: Vec::new(),
            attachments: None,
            source: Source::Text(String::new()),
            id: None,
        }
    }

    pub fn source_text(&self) -> String {
        match &self.source {
            Source::Text(text) => text.clone(),
            Source::Lines(lines) => lines.concat(),
        }
    }

    pub fn set_source_text(&mut self, text: String) {
        // A string is valid Jupyter source and avoids newline-boundary mistakes when editing.
        self.source = Source::Text(text);
    }
}

fn default_nbformat() -> u32 {
    4
}
fn default_nbformat_minor() -> u32 {
    5
}
fn default_cell_type() -> String {
    "code".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_notebook_starts_with_an_empty_code_cell() {
        let notebook = Notebook::new();
        assert_eq!(notebook.cells.len(), 1);
        assert_eq!(notebook.cells[0].cell_type, "code");
        assert_eq!(notebook.cells[0].source_text(), "");
    }

    #[test]
    fn reads_both_string_and_array_sources() {
        let json = r##"{
            "nbformat": 4,
            "nbformat_minor": 5,
            "metadata": {},
            "cells": [
                {"cell_type":"code", "metadata":{}, "execution_count":null, "outputs":[], "source":["print(1)\n", "print(2)"]},
                {"cell_type":"markdown", "metadata":{}, "source":"# Hello"}
            ]
        }"##;
        let notebook: Notebook = serde_json::from_str(json).unwrap();
        assert_eq!(notebook.cells[0].source_text(), "print(1)\nprint(2)");
        assert_eq!(notebook.cells[1].source_text(), "# Hello");
    }

    #[test]
    fn save_replaces_an_existing_notebook_without_losing_content() {
        let mut notebook = Notebook::new();
        notebook.cells[0].set_source_text("first".into());
        let path = std::env::temp_dir().join(format!(
            "notebookx-save-{}-{}.ipynb",
            std::process::id(),
            unique_test_suffix()
        ));
        notebook.save(&path).unwrap();
        notebook.cells[0].set_source_text("second".into());
        notebook.save(&path).unwrap();
        let loaded = Notebook::load(&path).unwrap();
        assert_eq!(loaded.cells[0].source_text(), "second");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn saves_valid_notebook_json() {
        let mut notebook = Notebook::new();
        notebook.cells[0].set_source_text("# NotebookX".into());
        let encoded = serde_json::to_string(&notebook).unwrap();
        let decoded: Notebook = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.cells[0].source_text(), "# NotebookX");
    }

    fn unique_test_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }
}
