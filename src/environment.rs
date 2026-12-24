use serde::Deserialize;
use std::collections::BTreeMap;
use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct PythonEnvironment {
    pub python_path: Option<PathBuf>,
    pub python_version: Option<String>,
    pub jupyter_path: Option<PathBuf>,
    pub jupyter_version: Option<String>,
    pub ipykernel_available: bool,
    pub jupyter_client_available: bool,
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
struct PythonProbe {
    python_version: String,
    jupyter_client_version: Option<String>,
    #[serde(default)]
    ipykernel_available: bool,
    #[serde(default)]
    kernelspecs: BTreeMap<String, KernelSpecEntry>,
    jupyter_error: Option<String>,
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

// This probe runs inside the chosen interpreter. It intentionally uses
// jupyter_client's Python API instead of a `jupyter` executable on PATH, so a
// desktop launch does not depend on shell activation or another Python install.
const PYTHON_PROBE: &str = r#"
import importlib.util, json, sys
result = {
    "executable": sys.executable,
    "python_version": sys.version.split()[0],
    "jupyter_client_version": None,
    "ipykernel_available": importlib.util.find_spec("ipykernel") is not None,
    "kernelspecs": {},
    "jupyter_error": None,
}
try:
    import jupyter_client
    result["jupyter_client_version"] = getattr(jupyter_client, "__version__", "installed")
    from jupyter_client.kernelspec import KernelSpecManager
    manager = KernelSpecManager()
    for name, resource_dir in manager.find_kernel_specs().items():
        try:
            spec = manager.get_kernel_spec(name)
            result["kernelspecs"][name] = {
                "resource_dir": resource_dir,
                "spec": {
                    "display_name": spec.display_name,
                    "language": spec.language,
                },
            }
        except Exception:
            pass
except Exception as exc:
    result["jupyter_error"] = f"{type(exc).__name__}: {exc}"
print(json.dumps(result))
"#;

impl PythonEnvironment {
    /// Detect an interpreter that can run the Jupyter bridge. When `preferred`
    /// is supplied, it is authoritative: an invalid selection is reported
    /// rather than silently falling back to a different Python installation.
    pub fn detect_with_python(preferred: Option<&Path>) -> Self {
        if let Some(path) = preferred {
            return Self::probe_selected(path);
        }

        let mut first_usable = None;
        let mut last_error = None;
        for candidate in python_candidates() {
            if !candidate.is_file() {
                continue;
            }
            let environment = Self::probe_selected(&candidate);
            if environment.is_ready() {
                return environment;
            }
            if environment.python_path.is_some() && first_usable.is_none() {
                first_usable = Some(environment.clone());
            } else if environment.python_path.is_none() {
                last_error = environment.jupyter_error;
            }
        }

        if let Some(environment) = first_usable {
            return environment;
        }

        Self {
            jupyter_error: Some(last_error.unwrap_or_else(|| {
                "Python was not found. Install Python 3 or select its executable in Settings.".into()
            })),
            ..Self::default()
        }
    }

    pub fn detect() -> Self {
        Self::detect_with_python(None)
    }

    /// True when this interpreter can run both the Jupyter bridge and a Python kernel.
    pub fn is_ready(&self) -> bool {
        self.python_path.is_some() && self.jupyter_client_available && self.ipykernel_available
    }

    /// Ensure NotebookX has a per-user Python environment with its kernel dependencies.
    /// Existing working environments are reused. If none is ready, a managed venv is
    /// created from an installed Python and populated automatically.
    pub fn ensure_managed(preferred: Option<&Path>) -> Result<Self, String> {
        if let Some(path) = preferred {
            let selected = Self::probe_selected(path);
            if selected.is_ready() {
                return Ok(selected);
            }
        }

        // Prefer an already-created NotebookX environment so launches after the first
        // setup are fast and do not require network access.
        let managed_dir = managed_environment_dir()?;
        let managed_python = venv_python(&managed_dir);
        if managed_python.is_file() {
            let managed = Self::probe_selected(&managed_python);
            if managed.is_ready() {
                return Ok(managed);
            }
            install_jupyter_dependencies(&managed_python)?;
            let repaired = Self::probe_selected(&managed_python);
            return if repaired.is_ready() {
                Ok(repaired)
            } else {
                Err(repaired.jupyter_error.unwrap_or_else(|| {
                    "NotebookX could not verify jupyter_client and ipykernel after setup.".into()
                }))
            };
        }

        let bootstrap = bootstrap_python(preferred).ok_or_else(|| {
            "Python 3.10 or newer was not found. Install Python once, then reopen NotebookX; the Jupyter environment will be prepared automatically."
                .to_owned()
        })?;

        if managed_dir.exists() {
            std::fs::remove_dir_all(&managed_dir).map_err(|error| {
                format!(
                    "Could not prepare the NotebookX Python folder {}: {error}",
                    managed_dir.display()
                )
            })?;
        }
        if let Some(parent) = managed_dir.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Could not create the NotebookX data folder {}: {error}",
                    parent.display()
                )
            })?;
        }

        let create = quiet_command(&bootstrap)
            .args(["-m", "venv"])
            .arg(&managed_dir)
            .output()
            .map_err(|error| format!("Could not create the managed Python environment: {error}"))?;
        if !create.status.success() {
            return Err(format!(
                "Could not create NotebookX's Python environment using {}. {}",
                bootstrap.display(),
                command_output_detail(&create.stderr, &create.stdout)
            ));
        }

        let managed_python = venv_python(&managed_dir);
        if !managed_python.is_file() {
            return Err(format!(
                "Python did not create the expected environment at {}",
                managed_python.display()
            ));
        }
        install_jupyter_dependencies(&managed_python)?;
        let ready = Self::probe_selected(&managed_python);
        if ready.is_ready() {
            Ok(ready)
        } else {
            Err(ready.jupyter_error.unwrap_or_else(|| {
                "NotebookX's Python environment was created, but Jupyter dependencies could not be verified."
                    .into()
            }))
        }
    }

    fn probe_selected(path: &Path) -> Self {
        // Keep virtual-environment launchers intact. On Unix, `bin/python`
        // is commonly a symlink to the base Python executable; canonicalizing
        // it (or replacing it with Python's sys.executable) loses the venv
        // prefix and therefore its installed ipykernel packages.
        let path = absolute_path_preserving_symlinks(path);
        if !path.is_file() {
            return Self {
                jupyter_error: Some(format!(
                    "Selected Python executable does not exist: {}",
                    path.display()
                )),
                ..Self::default()
            };
        }

        let output = match quiet_command(&path).args(["-c", PYTHON_PROBE]).output() {
            Ok(output) => output,
            Err(error) => {
                return Self {
                    jupyter_error: Some(format!(
                        "Could not run selected Python executable {}: {error}",
                        path.display()
                    )),
                    ..Self::default()
                };
            }
        };
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Self {
                jupyter_error: Some(if stderr.is_empty() {
                    format!("Selected Python exited with status {}", output.status)
                } else {
                    stderr
                }),
                ..Self::default()
            };
        }

        let probe: PythonProbe = match serde_json::from_slice(&output.stdout) {
            Ok(probe) => probe,
            Err(error) => {
                return Self {
                    jupyter_error: Some(format!("Could not read Python environment details: {error}")),
                    ..Self::default()
                };
            }
        };

        let kernels = probe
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
            .collect::<Vec<_>>();

        let jupyter_client_available = probe.jupyter_client_version.is_some();
        // `path` is deliberately retained instead of `probe.executable`:
        // CPython may report the base executable through sys.executable even
        // when invoked through a venv symlink. The selected path is what must
        // be used to start both the bridge and the kernel.
        let python_path = path;
        let mut jupyter_error = probe.jupyter_error;
        if !jupyter_client_available {
            let detail = jupyter_error.map(|value| format!(" ({value})")).unwrap_or_default();
            jupyter_error = Some(format!(
                "jupyter_client is not installed in this Python environment{detail}. Install it with: \"{}\" -m pip install jupyter_client ipykernel",
                python_path.display()
            ));
        } else if !probe.ipykernel_available {
            jupyter_error = Some(format!(
                "ipykernel is not installed in this Python environment. Install it with: \"{}\" -m pip install ipykernel",
                python_path.display()
            ));
        }

        let jupyter_path = sibling_jupyter(&python_path);
        Self {
            python_path: Some(python_path),
            python_version: Some(probe.python_version),
            jupyter_path,
            jupyter_version: probe.jupyter_client_version.map(|version| format!("jupyter_client {version}")),
            ipykernel_available: probe.ipykernel_available,
            jupyter_client_available,
            kernels,
            jupyter_error,
        }
    }
}

#[cfg(windows)]
fn user_home_dir() -> Option<std::ffi::OsString> {
    env::var_os("USERPROFILE").or_else(|| env::var_os("HOME"))
}

#[cfg(not(windows))]
fn user_home_dir() -> Option<std::ffi::OsString> {
    env::var_os("HOME").or_else(|| env::var_os("USERPROFILE"))
}

fn absolute_path_preserving_symlinks(path: &Path) -> PathBuf {
    let expanded = expand_home(path);
    if expanded.is_absolute() {
        expanded
    } else {
        env::current_dir()
            .map(|current_dir| current_dir.join(&expanded))
            .unwrap_or(expanded)
    }
}

fn expand_home(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if text == "~" || text.starts_with("~/") || text.starts_with("~\\") {
        if let Some(home) = user_home_dir() {
            let suffix = text.trim_start_matches('~').trim_start_matches(|character| character == '/' || character == '\\');
            return PathBuf::from(home).join(suffix);
        }
    }
    path.to_path_buf()
}

fn venv_python(prefix: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        prefix.join("Scripts").join("python.exe")
    }
    #[cfg(not(windows))]
    {
        prefix.join("bin").join("python")
    }
}

fn managed_environment_dir() -> Result<PathBuf, String> {
    user_home_dir()
        .map(PathBuf::from)
        .map(|home| home.join("notebookx-python"))
        .ok_or_else(|| {
            "Could not determine the current user's home folder for the NotebookX Python environment."
                .into()
        })
}

fn bootstrap_python(preferred: Option<&Path>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(path) = preferred {
        candidates.push(absolute_path_preserving_symlinks(path));
    }

    #[cfg(windows)]
    if let Some(path) = find_python_launcher() {
        candidates.push(path);
    }
    if let Some(path) = find_command(&["python3", "python"]) {
        candidates.push(path);
    }

    let installed = candidates.into_iter().find(|candidate| {
        if !candidate.is_file() {
            return false;
        }
        quiet_command(candidate)
            .args([
                "-c",
                "import sys; raise SystemExit(0 if sys.version_info >= (3, 10) else 1)",
            ])
            .output()
            .is_ok_and(|output| output.status.success())
    });
    if installed.is_some() {
        return installed;
    }

    #[cfg(windows)]
    {
        return install_python_with_winget();
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn install_python_with_winget() -> Option<PathBuf> {
    // If Python is genuinely absent, make a best-effort per-user installation
    // on Windows systems that include Microsoft's winget package manager.
    let output = quiet_command("winget.exe")
        .args([
            "install",
            "--id",
            "Python.Python.3.13",
            "--exact",
            "--scope",
            "user",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let home = user_home_dir().map(PathBuf::from)?;
    let local_app_data = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Local"));
    for version in ["Python313", "Python312", "Python311", "Python310"] {
        let candidate = local_app_data
            .join("Programs")
            .join("Python")
            .join(version)
            .join("python.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    find_python_launcher()
}

fn quiet_command<S: AsRef<OsStr>>(program: S) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

fn install_jupyter_dependencies(python: &Path) -> Result<(), String> {
    // Some stripped-down Python distributions omit pip from the initial venv.
    // ensurepip is harmless when pip is already present, so try it before install.
    let _ = quiet_command(python)
        .args(["-m", "ensurepip", "--upgrade"])
        .output();
    let output = quiet_command(python)
        .args([
            "-m",
            "pip",
            "install",
            "--disable-pip-version-check",
            "jupyter_client",
            "ipykernel",
        ])
        .output()
        .map_err(|error| {
            format!("Could not run pip for the NotebookX Python environment: {error}")
        })?;
    if !output.status.success() {
        return Err(format!(
            "Could not install NotebookX's Jupyter dependencies. Check the internet connection and try again. {}",
            command_output_detail(&output.stderr, &output.stdout)
        ));
    }
    Ok(())
}

fn command_output_detail(stderr: &[u8], stdout: &[u8]) -> String {
    let detail = String::from_utf8_lossy(stderr).trim().to_owned();
    if !detail.is_empty() {
        detail.chars().take(1600).collect()
    } else {
        String::from_utf8_lossy(stdout).trim().chars().take(1600).collect()
    }
}

fn python_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    for variable in ["VIRTUAL_ENV", "CONDA_PREFIX"] {
        if let Some(prefix) = env::var_os(variable) {
            candidates.push(venv_python(&PathBuf::from(prefix)));
        }
    }

    if let Some(home) = user_home_dir() {
        candidates.push(venv_python(&PathBuf::from(home).join("notebookx-python")));
    }

    if let Ok(current_dir) = env::current_dir() {
        candidates.push(venv_python(&current_dir.join(".venv")));
        candidates.push(venv_python(&current_dir.join("venv")));
    }

    #[cfg(windows)]
    if let Some(python) = find_python_launcher() {
        candidates.push(python);
    }
    if let Some(python) = find_command(&["python3", "python"]) {
        candidates.push(python);
    }

    let mut unique = Vec::new();
    for candidate in candidates {
        if !unique.iter().any(|existing: &PathBuf| existing == &candidate) {
            unique.push(candidate);
        }
    }
    unique
}

fn sibling_jupyter(python: &Path) -> Option<PathBuf> {
    let parent = python.parent()?;
    #[cfg(windows)]
    let candidate = parent.join("jupyter.exe");
    #[cfg(not(windows))]
    let candidate = parent.join("jupyter");
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn find_python_launcher() -> Option<PathBuf> {
    let output = quiet_command("py.exe")
        .args(["-3", "-c", "import sys; print(sys.executable)"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

fn find_command(candidates: &[&str]) -> Option<PathBuf> {
    let search_path = env::var_os("PATH")?;
    #[cfg(windows)]
    let extensions = env::var_os("PATHEXT")
        .map(|value| {
            value
                .to_string_lossy()
                .split(';')
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|items| items.iter().any(|extension| !extension.is_empty()))
        .unwrap_or_else(|| {
            vec![".COM".into(), ".EXE".into(), ".BAT".into(), ".CMD".into()]
        });

    for directory in env::split_paths(&search_path) {
        for candidate in candidates {
            let base = Path::new(*candidate);
            if base.extension().is_some() {
                let full_path = directory.join(base);
                if full_path.is_file() {
                    return Some(full_path);
                }
                continue;
            }

            #[cfg(windows)]
            {
                for extension in &extensions {
                    let full_path = directory.join(format!("{candidate}{extension}"));
                    if full_path.is_file() {
                        return Some(full_path);
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let full_path = directory.join(*candidate);
                if full_path.is_file() {
                    return Some(full_path);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_requires_a_python_path_and_both_jupyter_components() {
        let mut environment = PythonEnvironment::default();
        assert!(!environment.is_ready());
        environment.python_path = Some(PathBuf::from("python"));
        environment.jupyter_client_available = true;
        assert!(!environment.is_ready());
        environment.ipykernel_available = true;
        assert!(environment.is_ready());
    }

    #[cfg(unix)]
    #[test]
    fn selected_virtualenv_python_path_is_not_canonicalized() {
        use std::os::unix::fs::symlink;

        let base_python = find_command(&["python3", "python"])
            .expect("Python should be available for the symlink regression test");
        let test_root = env::temp_dir().join(format!(
            "notebookx-venv-path-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let bin_dir = test_root.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let venv_python = bin_dir.join("python");
        symlink(&base_python, &venv_python).unwrap();

        let environment = PythonEnvironment::detect_with_python(Some(&venv_python));
        assert_eq!(environment.python_path.as_deref(), Some(venv_python.as_path()));
        assert!(environment.python_path.as_deref().unwrap().is_symlink());
        std::fs::remove_dir_all(test_root).unwrap();
    }

    #[test]
    fn selected_missing_interpreter_is_not_silently_replaced() {
        let missing = PathBuf::from("/definitely/not/a/python/executable");
        let environment = PythonEnvironment::detect_with_python(Some(&missing));
        assert!(environment.python_path.is_none());
        assert!(environment.jupyter_error.as_deref().unwrap().contains("does not exist"));
    }

    #[test]
    fn selected_interpreter_reports_jupyter_capabilities_without_assuming_global_packages() {
        // A developer may have a working Python installation without Jupyter
        // installed globally. This test verifies capability detection and the
        // actionable diagnostic in either case; it must not require users to
        // modify their system Python just to run `cargo test`.
        #[cfg(windows)]
        let python =
            find_python_launcher().or_else(|| find_command(&["python3", "python"]));
        #[cfg(not(windows))]
        let python = find_command(&["python3", "python"]);
        let python = python.expect("Python should be available for the interpreter probe test");
        let environment = PythonEnvironment::detect_with_python(Some(&python));

        assert!(
            environment.python_path.is_some(),
            "{}",
            environment
                .jupyter_error
                .as_deref()
                .unwrap_or("Python probe failed")
        );
        assert_eq!(
            environment.jupyter_client_available,
            environment.jupyter_version.is_some(),
            "jupyter_client availability and reported version should agree"
        );

        match (
            environment.jupyter_client_available,
            environment.ipykernel_available,
        ) {
            (true, true) => {
                assert!(
                    environment.jupyter_error.is_none(),
                    "a fully capable interpreter should not report an environment error: {}",
                    environment.jupyter_error.as_deref().unwrap_or_default()
                );
            }
            (false, _) => {
                let message = environment.jupyter_error.as_deref().unwrap_or_default();
                assert!(
                    message.contains("jupyter_client is not installed"),
                    "missing jupyter_client should be reported clearly, got: {message}"
                );
                assert!(
                    message.contains("-m pip install jupyter_client ipykernel"),
                    "missing dependency message should include an install command, got: {message}"
                );
            }
            (true, false) => {
                let message = environment.jupyter_error.as_deref().unwrap_or_default();
                assert!(
                    message.contains("ipykernel is not installed"),
                    "missing ipykernel should be reported clearly, got: {message}"
                );
                assert!(
                    message.contains("-m pip install ipykernel"),
                    "missing ipykernel message should include an install command, got: {message}"
                );
            }
        }
    }

    #[test]
    fn home_prefix_is_expanded_when_home_is_available() {
        if let Some(home) = user_home_dir() {
            assert_eq!(expand_home(Path::new("~/notebookx-python")), PathBuf::from(home).join("notebookx-python"));
        }
    }
}
