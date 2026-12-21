use serde::Deserialize;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct PythonEnvironment {
    pub python_path: Option<PathBuf>,
    pub python_version: Option<String>,
    pub jupyter_path: Option<PathBuf>,
    pub jupyter_version: Option<String>,
    pub kernels: Vec<KernelInfo>,
    pub jupyter_error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct KernelInfo {
    pub name: String,
    pub display_name: String,
    pub language: String,
    pub resource_dir: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct KernelSpecList {
    #[serde(default)]
    kernelspecs: std::collections::BTreeMap<String, KernelSpecEntry>,
}

#[derive(Debug, Deserialize)]
struct KernelSpecEntry {
    resource_dir: Option<PathBuf>,
    spec: KernelSpec,
}

#[derive(Debug, Deserialize)]
struct KernelSpec {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    language: String,
}

impl PythonEnvironment {
    /// Detect Python, Jupyter, and kernels available on the current PATH/user profile.
    pub fn detect() -> Self {
        let python = find_command(&["python3", "python"]).or_else(find_python_launcher);
        let (python_path, python_version) = python
            .as_ref()
            .map(|path| {
                let version = run_text(path.to_string_lossy().as_ref(), &["--version"]);
                (Some(path.clone()), version)
            })
            .unwrap_or((None, None));

        let jupyter_path = find_command(&["jupyter"]);
        let mut environment = Self {
            python_path: python_path.clone(),
            python_version,
            jupyter_path: jupyter_path.clone(),
            jupyter_version: None,
            kernels: Vec::new(),
            jupyter_error: None,
        };

        let kernel_list = if let Some(jupyter) = jupyter_path.as_ref() {
            let executable = jupyter.to_string_lossy().into_owned();
            environment.jupyter_version =
                run_text(&executable, &["--version"]).map(|_| "Installed".to_owned());
            Command::new(executable)
                .args(["kernelspec", "list", "--json"])
                .output()
        } else if let Some(python) = python_path.as_ref() {
            // On Windows, the Jupyter Scripts directory is not always on PATH.
            // Running the module through the detected interpreter handles that case.
            let executable = python.to_string_lossy().into_owned();
            let version = Command::new(&executable)
                .args(["-m", "jupyter", "--version"])
                .output();
            if version.as_ref().is_ok_and(|output| output.status.success()) {
                environment.jupyter_version = Some("Installed (Python module)".into());
            }
            Command::new(executable)
                .args(["-m", "jupyter", "kernelspec", "list", "--json"])
                .output()
        } else {
            environment.jupyter_error = Some("Python and Jupyter were not found".into());
            return environment;
        };

        match kernel_list {
            Ok(output) if output.status.success() => {
                match serde_json::from_slice::<KernelSpecList>(&output.stdout) {
                    Ok(list) => {
                        environment.kernels = list
                            .kernelspecs
                            .into_iter()
                            .map(|(name, entry)| KernelInfo {
                                name,
                                display_name: if entry.spec.display_name.is_empty() {
                                    "Unnamed kernel".into()
                                } else {
                                    entry.spec.display_name
                                },
                                language: entry.spec.language,
                                resource_dir: entry.resource_dir,
                            })
                            .collect();
                    }
                    Err(error) => {
                        environment.jupyter_error =
                            Some(format!("Could not parse Jupyter kernel list: {error}"))
                    }
                }
            }
            Ok(output) => {
                environment.jupyter_error =
                    Some(String::from_utf8_lossy(&output.stderr).trim().to_owned());
            }
            Err(error) => environment.jupyter_error = Some(error.to_string()),
        }

        environment
    }
}

#[cfg(windows)]
fn find_python_launcher() -> Option<PathBuf> {
    let output = Command::new("py.exe")
        .args(["-3", "-c", "import sys; print(sys.executable)"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

#[cfg(not(windows))]
fn find_python_launcher() -> Option<PathBuf> {
    None
}

fn find_command(candidates: &[&str]) -> Option<PathBuf> {
    // `which` is common on Linux/macOS; Windows ships `where.exe` instead.
    // Try the platform-native locator first, then the other name as a fallback.
    #[cfg(windows)]
    let locators: &[&str] = &["where.exe", "where", "which"];
    #[cfg(not(windows))]
    let locators: &[&str] = &["which", "where"];

    for candidate in candidates {
        for locator in locators {
            if let Ok(output) = Command::new(locator).arg(candidate).output() {
                if output.status.success() {
                    let path = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .trim_matches('"')
                        .to_owned();
                    if !path.is_empty() {
                        return Some(PathBuf::from(path));
                    }
                }
            }
        }
    }
    None
}

fn run_text(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let value = if stdout.is_empty() { stderr } else { stdout };
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jupyter_kernel_list() {
        let json = r#"{
            "kernelspecs": {
                "notebookx": {
                    "resource_dir": "/home/test/.local/share/jupyter/kernels/notebookx",
                    "spec": {
                        "display_name": "Python 3 (NotebookX)",
                        "language": "python",
                        "argv": ["python", "-m", "ipykernel_launcher", "-f", "{connection_file}"]
                    }
                }
            }
        }"#;
        let parsed: KernelSpecList = serde_json::from_str(json).unwrap();
        let kernel = parsed.kernelspecs.get("notebookx").unwrap();
        assert_eq!(kernel.spec.display_name, "Python 3 (NotebookX)");
        assert_eq!(kernel.spec.language, "python");
    }
}
