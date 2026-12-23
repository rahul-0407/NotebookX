mod environment;
mod kernel;
mod notebook;
mod rich_output;

use eframe::egui;
use environment::PythonEnvironment;
use kernel::KernelSession;
use notebook::{Cell, Notebook};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn is_notebook_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ipynb"))
}

fn initial_notebook_arguments() -> Vec<PathBuf> {
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|path| is_notebook_path(path))
        .collect()
}

fn main() -> eframe::Result<()> {
    let notebook_arguments = initial_notebook_arguments();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title("NotebookX"),
        ..Default::default()
    };

    eframe::run_native(
        "NotebookX",
        options,
        Box::new(|cc| {
            let mut app = NotebookApp::default();
            app.restore_workspace();
            for path in notebook_arguments.into_iter().filter(|path| path.is_file()) {
                app.open_notebook_path(path);
            }
            apply_notebookx_theme(&cc.egui_ctx, &app.settings);
            Ok(Box::new(app))
        }),
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum ThemeChoice {
    Dark,
    Light,
    #[default]
    Midnight,
}

impl ThemeChoice {
    fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Midnight => "Midnight (NotebookX)",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct AppSettings {
    theme: ThemeChoice,
    editor_font_size: f32,
    autosave_seconds: u64,
    /// Absolute path to the Python executable selected by the user.
    /// `None` means auto-detect a suitable interpreter.
    python_executable: Option<PathBuf>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::Light,
            editor_font_size: 13.0,
            autosave_seconds: 30,
            python_executable: None,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PersistedTab {
    notebook: Notebook,
    path: Option<PathBuf>,
    dirty: bool,
    selected_cell: Option<usize>,
    #[serde(default)]
    markdown_editing: Vec<usize>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct WorkspaceState {
    version: u32,
    tabs: Vec<PersistedTab>,
    active_tab: usize,
    workspace_root: Option<PathBuf>,
    recent_files: Vec<PathBuf>,
    settings: AppSettings,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self {
            version: 2,
            tabs: Vec::new(),
            active_tab: 0,
            workspace_root: None,
            recent_files: Vec::new(),
            settings: AppSettings::default(),
        }
    }
}

fn workspace_state_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|p| PathBuf::from(p).join("AppData").join("Roaming"))
        });
        return base.map(|path| path.join("NotebookX").join("session.json"));
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(config).join("notebookx").join("session.json"));
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(".config").join("notebookx").join("session.json"))
    }
}

fn apply_notebookx_theme(ctx: &egui::Context, settings: &AppSettings) {
    use egui::{Color32, FontId};
    let mut visuals = match settings.theme {
        ThemeChoice::Light => egui::Visuals::light(),
        ThemeChoice::Dark | ThemeChoice::Midnight => egui::Visuals::dark(),
    };

    if settings.theme == ThemeChoice::Midnight {
        visuals.window_fill = Color32::from_rgb(24, 29, 39);
        visuals.panel_fill = Color32::from_rgb(19, 24, 33);
        visuals.extreme_bg_color = Color32::from_rgb(13, 17, 24);
        visuals.faint_bg_color = Color32::from_rgb(34, 43, 57);
        visuals.selection.bg_fill = Color32::from_rgb(38, 92, 145);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(39, 48, 63);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(51, 67, 88);
        visuals.widgets.active.bg_fill = Color32::from_rgb(42, 111, 173);
        visuals.hyperlink_color = Color32::from_rgb(105, 178, 245);
    } else if settings.theme == ThemeChoice::Light {
        // Jupyter Notebook-inspired light palette: white header/cells, soft gray
        // page chrome, blue selection and restrained borders.
        visuals.panel_fill = Color32::from_rgb(255, 255, 255);
        visuals.window_fill = Color32::from_rgb(255, 255, 255);
        visuals.extreme_bg_color = Color32::from_rgb(255, 255, 255);
        visuals.faint_bg_color = Color32::from_rgb(245, 246, 248);
        visuals.selection.bg_fill = Color32::from_rgb(211, 232, 252);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(246, 247, 249);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(230, 239, 249);
        visuals.widgets.active.bg_fill = Color32::from_rgb(207, 226, 245);
        visuals.hyperlink_color = Color32::from_rgb(28, 112, 176);
    }

    ctx.set_visuals(visuals);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(12);
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        FontId::monospace(settings.editor_font_size.clamp(10.0, 24.0)),
    );
    ctx.set_style(style);
}

#[derive(Clone)]
struct NotebookTab {
    notebook: Notebook,
    path: Option<PathBuf>,
    dirty: bool,
    selected_cell: Option<usize>,
    markdown_editing: HashSet<usize>,
}

impl NotebookTab {
    fn untitled() -> Self {
        Self {
            notebook: Notebook::new(),
            path: None,
            dirty: false,
            selected_cell: None,
            markdown_editing: HashSet::new(),
        }
    }

    fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_owned()
    }
}

struct NotebookApp {
    tabs: Vec<NotebookTab>,
    active_tab: usize,
    pending_close_tab: Option<usize>,
    notebook: Notebook,
    path: Option<PathBuf>,
    dirty: bool,
    status: String,
    selected_cell: Option<usize>,
    environment: PythonEnvironment,
    tab_kernels: Vec<Option<KernelSession>>,
    kernel_message: String,
    execution_counter: u64,
    markdown_editing: HashSet<usize>,
    image_cache: HashMap<String, egui::TextureHandle>,
    last_autosave: Instant,
    autosave_interval: Duration,
    workspace_root: Option<PathBuf>,
    explorer_entries: Vec<PathBuf>,
    recent_files: Vec<PathBuf>,
    explorer_error: Option<String>,
    find_replace_open: bool,
    shortcuts_open: bool,
    find_query: String,
    replace_query: String,
    find_from_cell: usize,
    settings: AppSettings,
    settings_open: bool,
    python_path_draft: String,
    completion_suggestions: Vec<String>,
    completion_signatures: HashMap<String, String>,
    completion_range: Option<(usize, usize)>,
    completion_cell: Option<usize>,
    completion_source: Option<String>,
    session_dirty: bool,
    last_state_persist: Instant,
    edit_mode: bool,
    selected_editor_id: Option<egui::Id>,
    focused_editor_id: Option<egui::Id>,
}

impl Default for NotebookApp {
    fn default() -> Self {
        let settings = AppSettings::default();
        let environment =
            PythonEnvironment::detect_with_python(settings.python_executable.as_deref());
        let python_path_draft = settings
            .python_executable
            .as_ref()
            .or(environment.python_path.as_ref())
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        Self {
            tabs: vec![NotebookTab::untitled()],
            active_tab: 0,
            pending_close_tab: None,
            notebook: Notebook::new(),
            path: None,
            dirty: false,
            status: "Ready | Open a .ipynb file or create a cell".into(),
            selected_cell: None,
            environment,
            tab_kernels: vec![None],
            kernel_message: "Kernel stopped".into(),
            execution_counter: 0,
            markdown_editing: HashSet::new(),
            image_cache: HashMap::new(),
            last_autosave: Instant::now(),
            autosave_interval: Duration::from_secs(30),
            workspace_root: None,
            explorer_entries: Vec::new(),
            recent_files: Vec::new(),
            explorer_error: None,
            find_replace_open: false,
            shortcuts_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_from_cell: 0,
            settings,
            settings_open: false,
            python_path_draft,
            completion_suggestions: Vec::new(),
            completion_signatures: HashMap::new(),
            completion_range: None,
            completion_cell: None,
            completion_source: None,
            session_dirty: false,
            last_state_persist: Instant::now(),
            edit_mode: false,
            selected_editor_id: None,
            focused_editor_id: None,
        }
    }
}

impl NotebookApp {
    fn mark_session_dirty(&mut self) {
        self.session_dirty = true;
        self.last_state_persist = Instant::now();
    }

    fn restore_workspace(&mut self) {
        let Some(state_path) = workspace_state_path() else {
            self.status = "Workspace session storage is unavailable on this system".into();
            return;
        };
        let backup_path = state_path.with_extension("json.bak");
        let content = match std::fs::read_to_string(&state_path) {
            Ok(content) => content,
            Err(primary_error) => match std::fs::read_to_string(&backup_path) {
                Ok(content) => content,
                Err(_) if primary_error.kind() == std::io::ErrorKind::NotFound => return,
                Err(_) => {
                    self.status = format!("Could not read workspace session: {primary_error}");
                    return;
                }
            },
        };
        let state: WorkspaceState = match serde_json::from_str(&content) {
            Ok(state) => state,
            Err(primary_error) => {
                let recovered = std::fs::read_to_string(&backup_path)
                    .ok()
                    .and_then(|backup| serde_json::from_str::<WorkspaceState>(&backup).ok());
                match recovered {
                    Some(state) => {
                        self.status = "Recovered the previous workspace snapshot".into();
                        state
                    }
                    None => {
                        self.status =
                            format!("Saved workspace could not be restored: {primary_error}");
                        return;
                    }
                }
            }
        };

        let migrate_to_jupyter_light = state.version < 2;
        if !state.tabs.is_empty() {
            self.tabs = state
                .tabs
                .into_iter()
                .map(|saved| {
                    let mut notebook = saved.notebook;
                    if !saved.dirty {
                        if let Some(path) = saved.path.as_ref().filter(|path| path.is_file()) {
                            if let Ok(latest_on_disk) = Notebook::load(path) {
                                notebook = latest_on_disk;
                            }
                        }
                    }
                    let cell_count = notebook.cells.len();
                    NotebookTab {
                        notebook,
                        path: saved.path,
                        dirty: saved.dirty,
                        selected_cell: saved.selected_cell.filter(|index| *index < cell_count),
                        markdown_editing: saved
                            .markdown_editing
                            .into_iter()
                            .filter(|index| *index < cell_count)
                            .collect(),
                    }
                })
                .collect();
            self.active_tab = state.active_tab.min(self.tabs.len().saturating_sub(1));
            self.tab_kernels = std::iter::repeat_with(|| None)
                .take(self.tabs.len())
                .collect();
            let active = self.tabs[self.active_tab].clone();
            self.notebook = active.notebook;
            self.path = active.path;
            self.dirty = active.dirty;
            self.selected_cell = active.selected_cell;
            self.markdown_editing = active.markdown_editing;
            self.kernel_message = "Kernel stopped | sessions are not restored".into();
        }

        self.workspace_root = state.workspace_root.filter(|path| path.is_dir());
        self.recent_files = state
            .recent_files
            .into_iter()
            .filter(|path| path.exists())
            .take(8)
            .collect();
        self.settings = state.settings;
        self.python_path_draft = self
            .settings
            .python_executable
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        self.environment =
            PythonEnvironment::detect_with_python(self.settings.python_executable.as_deref());
        if self.settings.python_executable.is_none() {
            self.python_path_draft = self
                .environment
                .python_path
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default();
        }
        if migrate_to_jupyter_light {
            self.settings.theme = ThemeChoice::Light;
            self.mark_session_dirty();
        }
        self.autosave_interval = Duration::from_secs(self.settings.autosave_seconds.clamp(10, 300));
        if self.workspace_root.is_some() {
            self.refresh_explorer();
        }
        self.last_autosave = Instant::now();
        self.last_state_persist = Instant::now();
        self.session_dirty = false;
        self.status = if self.tabs.len() > 1 {
            format!("Restored workspace | {} notebooks", self.tabs.len())
        } else {
            "Restored previous workspace".into()
        };
    }

    fn persist_workspace(&mut self) {
        self.store_active_tab();
        let Some(state_path) = workspace_state_path() else {
            self.session_dirty = false;
            return;
        };
        let state = WorkspaceState {
            version: 2,
            tabs: self
                .tabs
                .iter()
                .map(|tab| PersistedTab {
                    notebook: tab.notebook.clone(),
                    path: tab.path.clone(),
                    dirty: tab.dirty,
                    selected_cell: tab.selected_cell,
                    markdown_editing: tab.markdown_editing.iter().copied().collect(),
                })
                .collect(),
            active_tab: self.active_tab,
            workspace_root: self.workspace_root.clone(),
            recent_files: self.recent_files.clone(),
            settings: self.settings.clone(),
        };
        let Some(parent) = state_path.parent() else {
            return;
        };
        if let Err(error) = std::fs::create_dir_all(parent) {
            self.status = format!("Could not save workspace settings: {error}");
            return;
        }
        let temp_path = state_path.with_extension("json.tmp");
        let serialized = match serde_json::to_vec_pretty(&state) {
            Ok(data) => data,
            Err(error) => {
                self.status = format!("Could not serialize workspace settings: {error}");
                return;
            }
        };
        if let Err(error) = std::fs::write(&temp_path, serialized) {
            self.status = format!("Could not write workspace settings: {error}");
            return;
        }
        // Keep a one-generation backup. This also supports Windows, where rename
        // does not replace an existing destination file.
        let backup_path = state_path.with_extension("json.bak");
        if backup_path.exists() {
            let _ = std::fs::remove_file(&backup_path);
        }
        let had_previous = state_path.exists();
        if had_previous {
            if let Err(error) = std::fs::rename(&state_path, &backup_path) {
                self.status = format!("Could not rotate workspace session backup: {error}");
                return;
            }
        }
        if let Err(error) = std::fs::rename(&temp_path, &state_path) {
            if had_previous {
                let _ = std::fs::rename(&backup_path, &state_path);
            }
            self.status = format!("Could not finalize workspace settings: {error}");
        } else {
            self.session_dirty = false;
        }
        // Keep the previous snapshot as a recovery point until the next successful save.
    }

    fn store_active_tab(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.notebook = self.notebook.clone();
            tab.path = self.path.clone();
            tab.dirty = self.dirty;
            tab.selected_cell = self.selected_cell;
            tab.markdown_editing = self.markdown_editing.clone();
        }
    }

    fn activate_tab(&mut self, index: usize) {
        if index >= self.tabs.len() || index == self.active_tab {
            return;
        }
        self.store_active_tab();
        self.active_tab = index;
        self.mark_session_dirty();
        self.completion_suggestions.clear();
        self.completion_signatures.clear();
        self.completion_range = None;
        self.completion_cell = None;
        self.completion_source = None;
        self.edit_mode = false;
        self.selected_editor_id = None;
        self.focused_editor_id = None;
        let tab = self.tabs[index].clone();
        self.notebook = tab.notebook;
        self.path = tab.path;
        self.dirty = tab.dirty;
        self.selected_cell = tab.selected_cell;
        self.markdown_editing = tab.markdown_editing;
        self.last_autosave = Instant::now();
        self.kernel_message = if self.tab_kernels.get(index).is_some_and(Option::is_some) {
            "Kernel running for this notebook".into()
        } else {
            "Kernel stopped for this notebook".into()
        };
        self.status = format!("Switched to {}", self.tabs[index].title());
    }

    fn new_notebook_tab(&mut self) {
        self.store_active_tab();
        self.tabs.push(NotebookTab::untitled());
        self.tab_kernels.push(None);
        self.mark_session_dirty();
        let index = self.tabs.len() - 1;
        self.activate_tab(index);
        self.status = "Created a new notebook tab".into();
    }

    fn request_close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.activate_tab(index);
        if self.dirty {
            self.pending_close_tab = Some(index);
        } else {
            self.remove_tab(index);
        }
    }

    fn remove_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        self.mark_session_dirty();
        if let Some(mut kernel) = self.tab_kernels.get_mut(index).and_then(Option::take) {
            kernel.shutdown();
        }
        if index < self.tab_kernels.len() {
            self.tab_kernels.remove(index);
        }
        if self.tabs.is_empty() {
            self.tabs.push(NotebookTab::untitled());
            self.tab_kernels.push(None);
            self.active_tab = 0;
        } else {
            self.active_tab = index.min(self.tabs.len() - 1);
        }
        let tab = self.tabs[self.active_tab].clone();
        self.notebook = tab.notebook;
        self.path = tab.path;
        self.dirty = tab.dirty;
        self.selected_cell = tab.selected_cell;
        self.markdown_editing = tab.markdown_editing;
        self.pending_close_tab = None;
        self.mark_session_dirty();
        self.status = "Notebook tab closed".into();
    }

    fn open_notebook(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Jupyter Notebook", &["ipynb"])
            .pick_file()
        else {
            return;
        };
        self.open_notebook_path(path);
    }

    fn open_notebook_path(&mut self, path: PathBuf) {
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| tab.path.as_ref() == Some(&path))
        {
            self.activate_tab(index);
            return;
        }
        match Notebook::load(&path) {
            Ok(notebook) => {
                self.store_active_tab();
                let replace_pristine = self.tabs.len() == 1
                    && self.tabs[0].path.is_none()
                    && !self.tabs[0].dirty
                    && self.tabs[0]
                        .notebook
                        .cells
                        .iter()
                        .all(|cell| cell.source_text().trim().is_empty());
                let new_tab = NotebookTab {
                    notebook: notebook.clone(),
                    path: Some(path.clone()),
                    dirty: false,
                    selected_cell: None,
                    markdown_editing: HashSet::new(),
                };
                if replace_pristine {
                    self.tabs[0] = new_tab;
                    if let Some(mut kernel) = self.tab_kernels[0].take() {
                        kernel.shutdown();
                    }
                    self.active_tab = 0;
                } else {
                    self.tabs.push(new_tab);
                    self.tab_kernels.push(None);
                    self.active_tab = self.tabs.len() - 1;
                }
                self.notebook = notebook;
                self.path = Some(path.clone());
                self.dirty = false;
                self.mark_session_dirty();
                self.last_autosave = Instant::now();
                self.selected_cell = None;
                self.markdown_editing.clear();
                self.remember_recent_file(path.clone());
                self.status = format!("Opened {}", path.display());
            }
            Err(error) => self.status = format!("Could not open notebook: {error:#}"),
        }
    }

    fn remember_recent_file(&mut self, path: PathBuf) {
        self.recent_files.retain(|existing| existing != &path);
        self.recent_files.insert(0, path);
        self.recent_files.truncate(8);
        self.mark_session_dirty();
    }

    fn choose_workspace(&mut self) {
        let mut dialog = rfd::FileDialog::new();
        if let Some(root) = &self.workspace_root {
            dialog = dialog.set_directory(root);
        }
        if let Some(root) = dialog.pick_folder() {
            self.workspace_root = Some(root);
            self.mark_session_dirty();
            self.refresh_explorer();
        }
    }

    fn refresh_explorer(&mut self) {
        self.explorer_entries.clear();
        self.explorer_error = None;
        let Some(root) = self.workspace_root.clone() else {
            return;
        };
        match std::fs::read_dir(&root) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let is_notebook = path.extension().is_some_and(|ext| ext == "ipynb");
                    if path.is_dir() || is_notebook {
                        self.explorer_entries.push(path);
                    }
                }
                self.explorer_entries.sort_by_key(|path| {
                    let is_file = path.is_file();
                    (
                        is_file,
                        path.file_name()
                            .map(|n| n.to_string_lossy().to_lowercase())
                            .unwrap_or_default(),
                    )
                });
            }
            Err(error) => self.explorer_error = Some(format!("Cannot read folder: {error}")),
        }
    }

    fn navigate_workspace(&mut self, path: PathBuf) {
        self.workspace_root = Some(path);
        self.mark_session_dirty();
        self.refresh_explorer();
    }

    fn save_notebook(&mut self, save_as: bool) {
        let path = if save_as || self.path.is_none() {
            rfd::FileDialog::new()
                .add_filter("Jupyter Notebook", &["ipynb"])
                .set_file_name("untitled.ipynb")
                .save_file()
        } else {
            self.path.clone()
        };

        let Some(path) = path else { return };
        match self.notebook.save(&path) {
            Ok(()) => {
                self.path = Some(path.clone());
                self.dirty = false;
                self.last_autosave = Instant::now();
                self.remember_recent_file(path.clone());
                self.status = format!("Saved {}", path.display());
            }
            Err(error) => self.status = format!("Could not save notebook: {error:#}"),
        }
    }

    fn refresh_environment(&mut self) {
        self.environment =
            PythonEnvironment::detect_with_python(self.settings.python_executable.as_deref());
        let python = self
            .environment
            .python_version
            .as_deref()
            .unwrap_or("Python not found");
        let jupyter = self
            .environment
            .jupyter_version
            .as_deref()
            .unwrap_or("Jupyter not found");
        self.status = if let Some(error) = self.environment.jupyter_error.as_deref() {
            format!("Python detected | {python} | Jupyter environment needs setup: {error}")
        } else {
            format!("Environment refreshed | {python} | {jupyter}")
        };
    }

    fn request_kernel_completions(&mut self, index: usize, source: &str) {
        if index >= self.notebook.cells.len() {
            return;
        }
        let cursor_pos = source.chars().count();
        let result = self
            .tab_kernels
            .get_mut(self.active_tab)
            .and_then(Option::as_mut)
            .ok_or_else(|| {
                anyhow::anyhow!("Start this notebook's kernel to use Python IntelliSense")
            })
            .and_then(|kernel| kernel.complete(source, cursor_pos));

        match result {
            Ok(completion) => {
                let start = completion.cursor_start.min(cursor_pos);
                let end = completion.cursor_end.min(cursor_pos);
                if start > end {
                    self.completion_suggestions.clear();
                    self.completion_signatures.clear();
                    self.completion_range = None;
                    self.completion_cell = None;
                    self.completion_source = None;
                    self.status = "Kernel returned an invalid completion range".into();
                    return;
                }
                self.completion_suggestions = completion.matches.into_iter().take(30).collect();
                self.completion_signatures = completion.signatures;
                self.completion_range = Some((start, end));
                self.completion_cell = Some(index);
                self.completion_source = Some(source.to_owned());
                self.status = if self.completion_suggestions.is_empty() {
                    "No Python completions available at the end of this cell".into()
                } else {
                    format!(
                        "{} Python completion(s) available",
                        self.completion_suggestions.len()
                    )
                };
            }
            Err(error) => {
                self.completion_suggestions.clear();
                self.completion_signatures.clear();
                self.completion_range = None;
                self.completion_cell = None;
                self.completion_source = None;
                self.status = format!("Python completion failed: {error:#}");
            }
        }
    }

    fn apply_kernel_completion(&mut self, index: usize, suggestion: &str) {
        if self.completion_cell != Some(index) || index >= self.notebook.cells.len() {
            return;
        }
        let Some((start_char, end_char)) = self.completion_range else {
            return;
        };
        let mut source = self.notebook.cells[index].source_text();
        if self.completion_source.as_deref() != Some(source.as_str()) {
            self.status = "Cell changed; request Python completions again".into();
            self.completion_suggestions.clear();
            self.completion_signatures.clear();
            self.completion_range = None;
            self.completion_cell = None;
            self.completion_source = None;
            return;
        }
        let char_count = source.chars().count();
        if start_char > end_char || end_char > char_count {
            self.status =
                "Completion no longer matches this cell; request suggestions again".into();
            self.completion_suggestions.clear();
            self.completion_signatures.clear();
            self.completion_range = None;
            self.completion_cell = None;
            self.completion_source = None;
            return;
        }
        let start_byte = char_offset_to_byte(&source, start_char);
        let end_byte = char_offset_to_byte(&source, end_char);
        source.replace_range(start_byte..end_byte, suggestion);
        self.notebook.cells[index].set_source_text(source);
        self.dirty = true;
        self.mark_session_dirty();
        self.selected_cell = Some(index);
        self.completion_suggestions.clear();
        self.completion_signatures.clear();
        self.completion_range = None;
        self.completion_cell = None;
        self.completion_source = None;
        self.status = "Applied Python completion".into();
    }

    fn start_kernel(&mut self) {
        if self
            .tab_kernels
            .get(self.active_tab)
            .is_some_and(Option::is_some)
        {
            self.kernel_message = "Kernel is already running".into();
            return;
        }
        let Some(python) = self.environment.python_path.clone() else {
            self.kernel_message = self.environment.jupyter_error.clone().unwrap_or_else(|| {
                "Python executable not found. Choose an interpreter in Settings.".into()
            });
            self.status = self.kernel_message.clone();
            return;
        };
        if !self.environment.jupyter_client_available || !self.environment.ipykernel_available {
            self.kernel_message = self.environment.jupyter_error.clone().unwrap_or_else(|| {
                "The selected Python environment needs jupyter_client and ipykernel".into()
            });
            self.status = self.kernel_message.clone();
            return;
        }
        // KernelSession builds an in-memory Python kernelspec from the selected
        // executable, so a pre-registered kernelspec is not required.
        let kernel_name = "python3";
        match KernelSession::start(&python, kernel_name) {
            Ok(session) => {
                self.tab_kernels[self.active_tab] = Some(session);
                self.kernel_message = format!("Kernel running | {kernel_name}");
                self.status = "Jupyter kernel started".into();
            }
            Err(error) => {
                self.kernel_message = format!("Could not start kernel: {error:#}");
                self.status = self.kernel_message.clone();
            }
        }
    }

    fn stop_kernel(&mut self) {
        if let Some(mut kernel) = self
            .tab_kernels
            .get_mut(self.active_tab)
            .and_then(Option::take)
        {
            kernel.shutdown();
            self.kernel_message = "Kernel stopped".into();
            self.status = "Jupyter kernel stopped".into();
        }
    }

    fn restart_kernel(&mut self) {
        if let Some(mut kernel) = self
            .tab_kernels
            .get_mut(self.active_tab)
            .and_then(Option::take)
        {
            kernel.shutdown();
        }
        self.kernel_message = "Restarting kernel...".into();
        self.status = "Restarting active notebook kernel".into();
        self.start_kernel();
    }

    fn clear_all_outputs(&mut self) {
        for cell in &mut self.notebook.cells {
            cell.outputs.clear();
            cell.execution_count = None;
        }
        self.dirty = true;
        self.mark_session_dirty();
        self.status = "Cleared outputs from all cells".into();
        self.store_active_tab();
    }

    fn run_selected_and_advance(&mut self) {
        let Some(index) = self
            .selected_cell
            .filter(|&i| i < self.notebook.cells.len())
        else {
            self.status = "Select a cell first".into();
            return;
        };
        let kind = self.notebook.cells[index].cell_type.clone();
        if kind == "code" {
            if self
                .tab_kernels
                .get(self.active_tab)
                .and_then(Option::as_ref)
                .is_none()
            {
                self.kernel_message = "Start a kernel before running code".into();
                self.status = self.kernel_message.clone();
                self.edit_mode = false;
                self.focused_editor_id = None;
                return;
            }
            self.run_cell(index);
            if self.status.starts_with("Execution failed:") {
                self.edit_mode = false;
                self.focused_editor_id = None;
                return;
            }
        } else if kind == "markdown" {
            if self.markdown_editing.remove(&index) {
                self.dirty = true;
                self.mark_session_dirty();
            }
        }
        let next = index + 1;
        self.edit_mode = false;
        self.focused_editor_id = None;
        if next < self.notebook.cells.len() {
            self.selected_cell = Some(next);
        } else {
            self.selected_cell = Some(index);
            self.add_cell("code");
        }
        self.mark_session_dirty();
        self.status = format!("Ran cell {} | selected next cell", index + 1);
    }

    fn run_cell(&mut self, index: usize) {
        if index >= self.notebook.cells.len() {
            self.status = "Cannot run cell: the selected cell no longer exists".into();
            return;
        }
        if self.notebook.cells[index].cell_type != "code" {
            self.status = "Only Python code cells can be executed".into();
            return;
        }
        if self
            .tab_kernels
            .get(self.active_tab)
            .and_then(Option::as_ref)
            .is_none()
        {
            self.kernel_message = "Start a kernel before running code".into();
            self.status = self.kernel_message.clone();
            return;
        }
        let code = self.notebook.cells[index].source_text();
        self.notebook.cells[index].outputs.clear();
        self.notebook.cells[index].execution_count = None;
        self.dirty = true;
        self.mark_session_dirty();
        let result = self
            .tab_kernels
            .get_mut(self.active_tab)
            .and_then(Option::as_mut)
            .ok_or_else(|| anyhow::anyhow!("Kernel stopped before execution"))
            .and_then(|kernel| kernel.execute(&code));
        match result {
            Ok((outputs, count)) => {
                self.notebook.cells[index].outputs = outputs;
                self.notebook.cells[index].execution_count = count.map(|n| json!(n));
                self.execution_counter = self.execution_counter.saturating_add(1);
                self.dirty = true;
                self.mark_session_dirty();
                self.status = format!("Cell {} executed", index + 1);
            }
            Err(error) => {
                self.kernel_message = format!("Execution failed: {error:#}");
                self.status = self.kernel_message.clone();
            }
        }
    }

    fn add_cell(&mut self, kind: &str) {
        let index = self
            .selected_cell
            .map_or(self.notebook.cells.len(), |i| i + 1);
        shift_markdown_indices_after_insert(&mut self.markdown_editing, index);
        self.notebook.cells.insert(index, Cell::new(kind));
        if kind == "markdown" {
            self.markdown_editing.insert(index);
        }
        self.selected_cell = Some(index);
        self.dirty = true;
        self.mark_session_dirty();
    }

    fn duplicate_cell(&mut self, index: usize) {
        if index >= self.notebook.cells.len() {
            return;
        }
        let mut duplicate = self.notebook.cells[index].clone();
        duplicate.execution_count = None;
        if duplicate.cell_type == "code" {
            duplicate.outputs.clear();
        }
        let insert_at = index + 1;
        shift_markdown_indices_after_insert(&mut self.markdown_editing, insert_at);
        if duplicate.cell_type == "markdown" && self.markdown_editing.contains(&index) {
            self.markdown_editing.insert(insert_at);
        }
        self.notebook.cells.insert(insert_at, duplicate);
        self.selected_cell = Some(insert_at);
        self.dirty = true;
        self.mark_session_dirty();
        self.status = format!("Duplicated cell {}", index + 1);
    }

    fn delete_cell(&mut self, index: usize) {
        if index >= self.notebook.cells.len() {
            return;
        }
        self.notebook.cells.remove(index);
        shift_markdown_indices_after_remove(&mut self.markdown_editing, index);
        self.selected_cell = if self.notebook.cells.is_empty() {
            None
        } else {
            Some(index.min(self.notebook.cells.len() - 1))
        };
        self.dirty = true;
        self.mark_session_dirty();
        self.status = "Cell deleted".into();
    }

    fn run_all_cells(&mut self) {
        if self
            .tab_kernels
            .get(self.active_tab)
            .and_then(Option::as_ref)
            .is_none()
        {
            self.kernel_message = "Start a kernel before running code".into();
            self.status = self.kernel_message.clone();
            return;
        }
        let code_indices: Vec<usize> = self
            .notebook
            .cells
            .iter()
            .enumerate()
            .filter_map(|(i, cell)| (cell.cell_type == "code").then_some(i))
            .collect();
        for index in code_indices {
            self.run_cell(index);
            if self.status.starts_with("Execution failed:") {
                let error = self.status.clone();
                self.status = format!("Run all stopped | {error}");
                return;
            }
            if self
                .tab_kernels
                .get(self.active_tab)
                .and_then(Option::as_ref)
                .is_none()
            {
                self.status = "Stopped running cells because the kernel is no longer active".into();
                return;
            }
        }
        self.status = "Finished running all code cells".into();
    }

    fn autosave_if_due(&mut self) {
        if self.last_autosave.elapsed() < self.autosave_interval {
            return;
        }
        self.store_active_tab();
        let mut saved_paths = Vec::new();
        let mut errors = Vec::new();
        for tab in &mut self.tabs {
            if !tab.dirty {
                continue;
            }
            let Some(path) = tab.path.clone() else {
                continue;
            };
            match tab.notebook.save(&path) {
                Ok(()) => {
                    tab.dirty = false;
                    saved_paths.push(path);
                }
                Err(error) => errors.push(format!("{}: {error:#}", path.display())),
            }
        }
        if let Some(tab) = self.tabs.get(self.active_tab) {
            self.dirty = tab.dirty;
        }
        self.last_autosave = Instant::now();
        if !saved_paths.is_empty() {
            self.mark_session_dirty();
        }
        if !errors.is_empty() {
            self.status = format!("Autosave failed | {}", errors.join("; "));
        } else if !saved_paths.is_empty() {
            self.status = format!("Autosaved {} open notebook(s)", saved_paths.len());
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let escape_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let shift_enter = ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::Enter));

        if escape_pressed && self.edit_mode {
            if let Some(id) = self.focused_editor_id {
                ctx.memory_mut(|memory| memory.surrender_focus(id));
            }
            self.edit_mode = false;
            self.focused_editor_id = None;
            self.status = "Command mode".into();
            ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
            });
            return;
        }
        if enter_pressed && !shift_enter && !self.edit_mode {
            if let Some(id) = self.selected_editor_id {
                ctx.memory_mut(|memory| memory.request_focus(id));
                self.edit_mode = true;
                self.status = "Edit mode".into();
                ctx.input_mut(|input| {
                    input.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                });
                return;
            }
        }
        if shift_enter {
            if let Some(id) = self.focused_editor_id {
                ctx.memory_mut(|memory| memory.surrender_focus(id));
            }
            ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter);
            });
            self.run_selected_and_advance();
            return;
        }

        let command = ctx.input(|i| i.modifiers.command);
        let show_shortcuts = ctx.input(|i| i.key_pressed(egui::Key::F1));
        if show_shortcuts {
            self.shortcuts_open = true;
            ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::F1);
            });
        }
        let ctrl_s = command && ctx.input(|i| i.key_pressed(egui::Key::S));
        let ctrl_o = command && ctx.input(|i| i.key_pressed(egui::Key::O));
        let run_selected = command && ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let duplicate = command && ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::D));
        let delete =
            command && ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::Backspace));
        let move_up =
            command && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp));
        let move_down =
            command && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown));

        if ctrl_s {
            ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::S);
            });
            self.save_notebook(false);
        } else if ctrl_o {
            ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::O);
            });
            self.open_notebook();
        } else if run_selected {
            ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter);
            });
            if let Some(index) = self.selected_cell {
                if self
                    .notebook
                    .cells
                    .get(index)
                    .is_some_and(|c| c.cell_type == "code")
                {
                    self.run_cell(index);
                }
            }
        } else if let Some(index) = self.selected_cell {
            if duplicate {
                self.duplicate_cell(index);
            } else if delete {
                self.delete_cell(index);
            } else if move_up {
                self.move_cell(index, -1);
            } else if move_down {
                self.move_cell(index, 1);
            }
        }
    }

    fn transform_selected_cell<F>(&mut self, transform: F)
    where
        F: FnMut(&str) -> String,
    {
        let Some(index) = self
            .selected_cell
            .filter(|&i| i < self.notebook.cells.len())
        else {
            self.status = "Select a cell first".into();
            return;
        };
        if self.notebook.cells[index].cell_type != "code" {
            self.status = "Editor transforms apply to code cells".into();
            return;
        }
        let source = self.notebook.cells[index].source_text();
        let updated = transform_cell_lines(&source, transform);
        self.notebook.cells[index].set_source_text(updated);
        self.dirty = true;
        self.mark_session_dirty();
        self.status = "Selected cell updated".into();
    }

    fn move_cell(&mut self, index: usize, offset: isize) {
        let target = index as isize + offset;
        if target < 0 || target >= self.notebook.cells.len() as isize {
            return;
        }
        self.notebook.cells.swap(index, target as usize);
        shift_markdown_indices_after_swap(&mut self.markdown_editing, index, target as usize);
        self.selected_cell = Some(target as usize);
        self.dirty = true;
        self.mark_session_dirty();
    }
}

fn shift_markdown_indices_after_insert(indices: &mut HashSet<usize>, at: usize) {
    *indices = indices
        .iter()
        .map(|&i| if i >= at { i + 1 } else { i })
        .collect();
}

fn shift_markdown_indices_after_remove(indices: &mut HashSet<usize>, at: usize) {
    *indices = indices
        .iter()
        .filter_map(|&i| {
            if i == at {
                None
            } else if i > at {
                Some(i - 1)
            } else {
                Some(i)
            }
        })
        .collect();
}

fn shift_markdown_indices_after_swap(indices: &mut HashSet<usize>, a: usize, b: usize) {
    *indices = indices
        .iter()
        .map(|&i| {
            if i == a {
                b
            } else if i == b {
                a
            } else {
                i
            }
        })
        .collect();
}

fn python_layout_job(code: &str, visuals: &egui::Visuals, font_size: f32) -> egui::text::LayoutJob {
    use egui::{Color32, FontId, TextFormat};
    let mut job = egui::text::LayoutJob::default();
    let normal = TextFormat {
        font_id: FontId::monospace(font_size.clamp(10.0, 24.0)),
        color: visuals.text_color(),
        ..Default::default()
    };
    let keyword = TextFormat {
        color: Color32::from_rgb(198, 120, 221),
        ..normal.clone()
    };
    let string = TextFormat {
        color: Color32::from_rgb(152, 195, 121),
        ..normal.clone()
    };
    let comment = TextFormat {
        color: Color32::from_rgb(125, 135, 145),
        italics: true,
        ..normal.clone()
    };
    let number = TextFormat {
        color: Color32::from_rgb(209, 154, 102),
        ..normal.clone()
    };
    let builtins = TextFormat {
        color: Color32::from_rgb(86, 182, 194),
        ..normal.clone()
    };
    let keywords = [
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
        "elif", "else", "except", "False", "finally", "for", "from", "global", "if", "import",
        "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try",
        "while", "with", "yield", "None",
    ];
    let builtin_names = [
        "print",
        "len",
        "range",
        "str",
        "int",
        "float",
        "list",
        "dict",
        "set",
        "tuple",
        "sum",
        "min",
        "max",
        "enumerate",
        "zip",
        "type",
        "isinstance",
        "open",
    ];
    let chars: Vec<(usize, char)> = code.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let start = chars[i].0;
        let ch = chars[i].1;
        let (end_i, format) = if ch == '#' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].1 != '\n' {
                j += 1;
            }
            (j, comment.clone())
        } else if ch == '\'' || ch == '"' {
            let quote = ch;
            let mut j = i + 1;
            while j < chars.len() {
                if chars[j].1 == '\\' {
                    j = (j + 2).min(chars.len());
                    continue;
                }
                if chars[j].1 == quote {
                    j += 1;
                    break;
                }
                j += 1;
            }
            (j, string.clone())
        } else if ch.is_ascii_digit() {
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j].1.is_ascii_alphanumeric() || "._".contains(chars[j].1))
            {
                j += 1;
            }
            (j, number.clone())
        } else if ch == '_' || ch.is_ascii_alphabetic() {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].1 == '_' || chars[j].1.is_ascii_alphanumeric()) {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                code.len()
            };
            let word = &code[start..end];
            let fmt = if keywords.contains(&word) {
                keyword.clone()
            } else if builtin_names.contains(&word) {
                builtins.clone()
            } else {
                normal.clone()
            };
            (j, fmt)
        } else {
            (i + 1, normal.clone())
        };
        let end = if end_i < chars.len() {
            chars[end_i].0
        } else {
            code.len()
        };
        if end > start {
            job.append(&code[start..end], 0.0, format);
        }
        i = end_i;
    }
    job
}

fn render_markdown(ui: &mut egui::Ui, source: &str) {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    let parser = Parser::new_ext(source, Options::all());
    let mut heading: Option<usize> = None;
    let mut paragraph = String::new();
    let mut in_code = false;
    let mut code = String::new();
    let mut list_depth = 0usize;
    let mut item = false;
    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(match level {
                    pulldown_cmark::HeadingLevel::H1 => 1,
                    pulldown_cmark::HeadingLevel::H2 => 2,
                    pulldown_cmark::HeadingLevel::H3 => 3,
                    _ => 4,
                });
                paragraph.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                match heading.take().unwrap_or(3) {
                    1 => ui.heading(paragraph.clone()),
                    2 => ui.heading(egui::RichText::new(paragraph.clone()).size(22.0)),
                    3 => ui.heading(egui::RichText::new(paragraph.clone()).size(18.0)),
                    _ => ui.label(egui::RichText::new(paragraph.clone()).strong()),
                };
                paragraph.clear();
            }
            Event::Start(Tag::Paragraph) => paragraph.clear(),
            Event::End(TagEnd::Paragraph) => {
                if !paragraph.is_empty() {
                    ui.label(paragraph.clone());
                }
                paragraph.clear();
            }
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                code.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(code.clone()).monospace()).wrap());
                });
                in_code = false;
            }
            Event::Start(Tag::List(_)) => list_depth += 1,
            Event::End(TagEnd::List(_)) => list_depth = list_depth.saturating_sub(1),
            Event::Start(Tag::Item) => {
                item = true;
                paragraph.clear();
            }
            Event::End(TagEnd::Item) => {
                if item {
                    ui.horizontal(|ui| {
                        ui.label("-");
                        ui.label(paragraph.clone());
                    });
                }
                item = false;
                paragraph.clear();
            }
            Event::Text(text) | Event::Code(text) => {
                if in_code {
                    code.push_str(&text);
                } else {
                    paragraph.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if in_code {
                    code.push('\n');
                } else {
                    paragraph.push('\n');
                }
            }
            Event::Rule => {
                ui.separator();
            }
            Event::Html(html) => paragraph.push_str(&html),
            _ => {}
        }
    }
    if !paragraph.trim().is_empty() {
        ui.label(paragraph);
    }
    let _ = list_depth;
}

impl eframe::App for NotebookApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        if let Some(id) = self.focused_editor_id {
            if !ctx.memory(|memory| memory.has_focus(id)) {
                self.focused_editor_id = None;
                self.edit_mode = false;
            }
        }
        self.autosave_if_due();
        if self.session_dirty && self.last_state_persist.elapsed() >= Duration::from_millis(500) {
            self.persist_workspace();
            self.last_state_persist = Instant::now();
        }
        // Own the title string so the UI closures below can safely mutate `self`
        // (opening/saving a notebook) without holding an immutable borrow of self.path.
        let title = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled notebook".to_owned());
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{}{} - NotebookX",
            if self.dirty { "[unsaved] " } else { "" },
            title
        )));

        if self.find_replace_open {
            let mut open = self.find_replace_open;
            egui::Window::new("Find and replace")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(380.0)
                .show(ctx, |ui| {
                    ui.label("Find in the active notebook");
                    ui.text_edit_singleline(&mut self.find_query);
                    ui.label("Replace with");
                    ui.text_edit_singleline(&mut self.replace_query);
                    ui.horizontal(|ui| {
                        if ui.button("Find next").clicked() && !self.find_query.is_empty() {
                            let count = self.notebook.cells.len();
                            if count > 0 {
                                let start = self.find_from_cell.min(count - 1);
                                let found = (0..count).map(|offset| (start + offset) % count).find(
                                    |&index| {
                                        self.notebook.cells[index]
                                            .source_text()
                                            .contains(&self.find_query)
                                    },
                                );
                                if let Some(index) = found {
                                    self.selected_cell = Some(index);
                                    self.mark_session_dirty();
                                    self.find_from_cell = (index + 1) % count;
                                    self.status = format!("Found match in cell {}", index + 1);
                                } else {
                                    self.status = "No matches found".into();
                                }
                            }
                        }
                        if ui.button("Replace all").clicked() && !self.find_query.is_empty() {
                            let mut replacements = 0usize;
                            for cell in &mut self.notebook.cells {
                                let source = cell.source_text();
                                let count = source.matches(&self.find_query).count();
                                if count > 0 {
                                    let updated =
                                        source.replace(&self.find_query, &self.replace_query);
                                    cell.set_source_text(updated);
                                    replacements += count;
                                }
                            }
                            if replacements > 0 {
                                self.dirty = true;
                                self.mark_session_dirty();
                                self.status = format!("Replaced {replacements} occurrence(s)");
                            } else {
                                self.status = "No matches to replace".into();
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new("Search covers code and Markdown cells.")
                            .weak()
                            .small(),
                    );
                });
            self.find_replace_open = open;
        }

        if self.shortcuts_open {
            let mut open = self.shortcuts_open;
            egui::Window::new("NotebookX keyboard shortcuts")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(440.0)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("Notebook actions").strong());
                    egui::Grid::new("notebookx_shortcuts_grid")
                        .num_columns(2)
                        .spacing([28.0, 9.0])
                        .show(ui, |ui| {
                            ui.label("Save notebook");
                            ui.monospace("Ctrl + S");
                            ui.end_row();
                            ui.label("Open notebook");
                            ui.monospace("Ctrl + O");
                            ui.end_row();
                            ui.label("Run cell and select next");
                            ui.monospace("Shift + Enter");
                            ui.end_row();
                            ui.label("Run selected cell without advancing");
                            ui.monospace("Ctrl + Enter");
                            ui.end_row();
                            ui.label("Enter command mode");
                            ui.monospace("Esc");
                            ui.end_row();
                            ui.label("Enter edit mode");
                            ui.monospace("Enter");
                            ui.end_row();
                            ui.label("Duplicate selected cell");
                            ui.monospace("Ctrl + Shift + D");
                            ui.end_row();
                            ui.label("Delete selected cell");
                            ui.monospace("Ctrl + Shift + Backspace");
                            ui.end_row();
                            ui.label("Move selected cell up");
                            ui.monospace("Ctrl + Alt + Up");
                            ui.end_row();
                            ui.label("Move selected cell down");
                            ui.monospace("Ctrl + Alt + Down");
                            ui.end_row();
                            ui.label("Show this shortcuts guide");
                            ui.monospace("F1");
                            ui.end_row();
                        });
                    ui.separator();
                    ui.label(
                        egui::RichText::new(
                            "Tip: Select a cell before using cell-management shortcuts.",
                        )
                        .weak()
                        .small(),
                    );
                });
            self.shortcuts_open = open;
        }

        if self.settings_open {
            let mut open = self.settings_open;
            let previous_theme = self.settings.theme;
            let previous_font_size = self.settings.editor_font_size;
            let previous_autosave = self.settings.autosave_seconds;
            let detected_python = self
                .environment
                .python_path
                .as_ref()
                .map(|path| path.display().to_string());
            let detected_python_version = self.environment.python_version.clone();
            let detected_jupyter_version = self.environment.jupyter_version.clone();
            let detected_ipykernel = self.environment.ipykernel_available;
            let environment_error = self.environment.jupyter_error.clone();
            let mut browse_python = false;
            let mut apply_python = false;
            let mut auto_detect_python = false;

            egui::Window::new("NotebookX Settings")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(560.0)
                .show(ctx, |ui| {
                    ui.heading("Appearance");
                    ui.label("Choose the look used across the notebook interface.");
                    egui::ComboBox::from_label("Theme")
                        .selected_text(self.settings.theme.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.settings.theme, ThemeChoice::Dark, ThemeChoice::Dark.label());
                            ui.selectable_value(&mut self.settings.theme, ThemeChoice::Light, ThemeChoice::Light.label());
                            ui.selectable_value(&mut self.settings.theme, ThemeChoice::Midnight, ThemeChoice::Midnight.label());
                        });
                    ui.separator();
                    ui.heading("Editor");
                    ui.horizontal(|ui| {
                        ui.label("Code font size");
                        ui.add(egui::Slider::new(&mut self.settings.editor_font_size, 10.0..=24.0).suffix(" pt"));
                    });
                    ui.label(egui::RichText::new("Applies to Python code cells and the code editor text style.").weak());
                    ui.separator();
                    ui.heading("Python environment");
                    ui.label("Choose the Python executable that NotebookX will use for its Jupyter bridge and kernels.");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.python_path_draft)
                            .desired_width(390.0)
                            .hint_text(if cfg!(windows) { r"C:\Users\you\notebookx-python\Scripts\python.exe" } else { "/home/you/notebookx-python/bin/python" }));
                        if ui.button("Browse…").clicked() {
                            browse_python = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Test & Apply").clicked() {
                            apply_python = true;
                        }
                        if ui.button("Auto-detect").clicked() {
                            auto_detect_python = true;
                        }
                    });
                    if let Some(path) = detected_python.as_deref() {
                        ui.label(format!("Active interpreter: {path}"));
                    } else {
                        ui.label(egui::RichText::new("No Python interpreter detected.").color(ui.visuals().error_fg_color));
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Python: {}", detected_python_version.as_deref().unwrap_or("not available")));
                        ui.separator();
                        ui.label(format!("Jupyter client: {}", detected_jupyter_version.as_deref().unwrap_or("not installed")));
                        ui.separator();
                        ui.label(format!("ipykernel: {}", if detected_ipykernel { "installed" } else { "not installed" }));
                    });
                    if let Some(error) = environment_error.as_deref() {
                        ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color).small());
                    }
                    ui.label(egui::RichText::new("The selected interpreter is saved with your settings. You do not need to activate its virtual environment in a terminal. Install jupyter_client and ipykernel into that interpreter if they are missing.").weak().small());
                    ui.label(egui::RichText::new("Changing the interpreter affects kernels started afterward. Restart an already-running notebook kernel to use the new Python.").weak().small());
                    ui.separator();
                    ui.heading("Saving");
                    ui.horizontal(|ui| {
                        ui.label("Notebook autosave interval");
                        egui::ComboBox::from_id_salt("autosave_interval")
                            .selected_text(format!("{} seconds", self.settings.autosave_seconds))
                            .show_ui(ui, |ui| {
                                for seconds in [15_u64, 30, 60, 120, 300] {
                                    ui.selectable_value(&mut self.settings.autosave_seconds, seconds, format!("{seconds} seconds"));
                                }
                            });
                    });
                    ui.label(egui::RichText::new("Saved notebooks are autosaved. Unsaved notebooks are preserved in the local workspace session.").weak());
                    ui.separator();
                    ui.label(egui::RichText::new("Workspace session is stored locally on this computer. Kernel processes are always restarted after reopening NotebookX.").weak());
                });
            self.settings_open = open;

            if browse_python {
                let mut dialog = rfd::FileDialog::new().set_title("Select Python executable");
                #[cfg(windows)]
                {
                    dialog = dialog.add_filter("Python executable", &["exe"]);
                }
                if let Some(path) = dialog.pick_file() {
                    self.python_path_draft = path.display().to_string();
                }
            }

            if auto_detect_python {
                // Clear the old selection first, then detect using the current
                // VIRTUAL_ENV/CONDA_PREFIX and the standard per-user venv path.
                // Persist the discovered launcher path exactly as returned by
                // the probe; do not replace a venv symlink with sys.executable.
                self.settings.python_executable = None;
                self.python_path_draft.clear();
                self.refresh_environment();
                if let Some(path) = self.environment.python_path.clone() {
                    self.settings.python_executable = Some(path.clone());
                    self.python_path_draft = path.display().to_string();
                    self.status = format!("Auto-detected Python: {}", path.display());
                }
                self.mark_session_dirty();
            } else if apply_python {
                let raw_path = self.python_path_draft.trim();
                if raw_path.is_empty() {
                    self.status = "Choose a Python executable or use Auto-detect".into();
                } else {
                    let candidate_path = PathBuf::from(raw_path);
                    let candidate_environment =
                        PythonEnvironment::detect_with_python(Some(&candidate_path));
                    if let Some(resolved_path) = candidate_environment.python_path.clone() {
                        self.settings.python_executable = Some(resolved_path.clone());
                        self.python_path_draft = resolved_path.display().to_string();
                        self.environment = candidate_environment;
                        self.mark_session_dirty();
                        self.status = if let Some(error) = self.environment.jupyter_error.as_deref()
                        {
                            format!(
                                "Python selected, but the Jupyter environment needs setup: {error}"
                            )
                        } else {
                            format!("Python interpreter selected: {}", resolved_path.display())
                        };
                    } else {
                        self.status = candidate_environment.jupyter_error.unwrap_or_else(|| {
                            "Could not use the selected Python interpreter".into()
                        });
                    }
                }
            }

            let appearance_changed = previous_theme != self.settings.theme
                || (previous_font_size - self.settings.editor_font_size).abs() > f32::EPSILON;
            let autosave_changed = previous_autosave != self.settings.autosave_seconds;
            if autosave_changed {
                self.mark_session_dirty();
                self.autosave_interval =
                    Duration::from_secs(self.settings.autosave_seconds.clamp(10, 300));
                self.last_autosave = Instant::now();
                self.status = format!(
                    "Autosave interval set to {} seconds",
                    self.settings.autosave_seconds
                );
            }
            if appearance_changed {
                self.mark_session_dirty();
                apply_notebookx_theme(ctx, &self.settings);
                self.status = format!("{} theme applied", self.settings.theme.label());
            }
        }

        // Jupyter-style document header, menu bar and compact notebook toolbar.
        egui::TopBottomPanel::top("jupyter_chrome").show(ctx, |ui| {
            egui::Frame::new()
                .fill(ui.visuals().panel_fill)
                .show(ui, |ui| {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        let (logo_rect, _) =
                            ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                        ui.painter().circle_filled(
                            logo_rect.center(),
                            8.5,
                            egui::Color32::from_rgb(242, 120, 36),
                        );
                        ui.painter().circle_filled(
                            logo_rect.center(),
                            3.2,
                            ui.visuals().panel_fill,
                        );
                        ui.label(egui::RichText::new("NotebookX").size(19.0).strong());
                        ui.separator();
                        ui.label(egui::RichText::new(&title).size(16.0));
                        if self.dirty {
                            ui.label(
                                egui::RichText::new("(unsaved changes)")
                                    .color(egui::Color32::from_rgb(180, 105, 25))
                                    .small(),
                            );
                        } else {
                            ui.label(egui::RichText::new("Saved").weak().small());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let kernel_state = if self
                                .tab_kernels
                                .get(self.active_tab)
                                .is_some_and(Option::is_some)
                            {
                                "Kernel: Python 3 (ipykernel)"
                            } else {
                                "Kernel: not started"
                            };
                            ui.label(egui::RichText::new(kernel_state).small().weak());
                            ui.separator();
                            let mode_label = if self.edit_mode {
                                "Edit Mode"
                            } else {
                                "Command Mode"
                            };
                            ui.label(egui::RichText::new(mode_label).small().weak());
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!("{} cells", self.notebook.cells.len()))
                                    .small()
                                    .weak(),
                            );
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.menu_button("File", |ui| {
                            if ui.button("New Notebook").clicked() {
                                self.new_notebook_tab();
                                ui.close_menu();
                            }
                            if ui.button("Open Notebook...").clicked() {
                                self.open_notebook();
                                ui.close_menu();
                            }
                            if ui.button("Open Workspace Folder...").clicked() {
                                self.choose_workspace();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Save  Ctrl+S").clicked() {
                                self.save_notebook(false);
                                ui.close_menu();
                            }
                            if ui.button("Save As...").clicked() {
                                self.save_notebook(true);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Close Notebook Tab").clicked() {
                                let index = self.active_tab;
                                self.request_close_tab(index);
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Edit", |ui| {
                            if ui.button("Find and Replace...").clicked() {
                                self.find_replace_open = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Duplicate Selected Cell").clicked() {
                                if let Some(index) = self.selected_cell {
                                    self.duplicate_cell(index);
                                }
                                ui.close_menu();
                            }
                            if ui.button("Delete Selected Cell").clicked() {
                                if let Some(index) = self.selected_cell {
                                    self.delete_cell(index);
                                }
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Indent Selected Cell").clicked() {
                                self.transform_selected_cell(|line| format!("    {line}"));
                                ui.close_menu();
                            }
                            if ui.button("Outdent Selected Cell").clicked() {
                                self.transform_selected_cell(|line| {
                                    let remove =
                                        line.chars().take_while(|c| *c == ' ').count().min(4);
                                    line[remove..].to_owned()
                                });
                                ui.close_menu();
                            }
                            if ui.button("Comment Selected Cell").clicked() {
                                self.transform_selected_cell(|line| {
                                    if line.trim().is_empty() {
                                        line.to_owned()
                                    } else {
                                        let indent = line.len() - line.trim_start().len();
                                        format!("{}# {}", &line[..indent], &line[indent..])
                                    }
                                });
                                ui.close_menu();
                            }
                            if ui.button("Uncomment Selected Cell").clicked() {
                                self.transform_selected_cell(|line| {
                                    let indent = line.len() - line.trim_start().len();
                                    let trimmed = &line[indent..];
                                    if let Some(rest) = trimmed.strip_prefix("# ") {
                                        format!("{}{}", &line[..indent], rest)
                                    } else if let Some(rest) = trimmed.strip_prefix('#') {
                                        format!(
                                            "{}{}",
                                            &line[..indent],
                                            rest.strip_prefix(' ').unwrap_or(rest)
                                        )
                                    } else {
                                        line.to_owned()
                                    }
                                });
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("View", |ui| {
                            if ui.button("Python Environment Details").clicked() {
                                self.refresh_environment();
                                ui.close_menu();
                            }
                            if ui.button("Keyboard Shortcuts").clicked() {
                                self.shortcuts_open = true;
                                ui.close_menu();
                            }
                            if ui.button("Settings...").clicked() {
                                self.settings_open = true;
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Run", |ui| {
                            if ui.button("Run Selected Cell  Shift+Enter").clicked() {
                                self.run_selected_and_advance();
                                ui.close_menu();
                            }
                            if ui.button("Run All Cells").clicked() {
                                self.run_all_cells();
                                ui.close_menu();
                            }
                            if ui.button("Clear All Outputs").clicked() {
                                self.clear_all_outputs();
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Kernel", |ui| {
                            let running = self
                                .tab_kernels
                                .get(self.active_tab)
                                .is_some_and(Option::is_some);
                            if !running {
                                if ui.button("Start Kernel").clicked() {
                                    self.start_kernel();
                                    ui.close_menu();
                                }
                            } else {
                                if ui.button("Restart Kernel...").clicked() {
                                    self.restart_kernel();
                                    ui.close_menu();
                                }
                                if ui.button("Shut Down Kernel").clicked() {
                                    self.stop_kernel();
                                    ui.close_menu();
                                }
                            }
                            if ui.button("Refresh Python Environment").clicked() {
                                self.refresh_environment();
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Settings", |ui| {
                            if ui.button("NotebookX Settings...").clicked() {
                                self.settings_open = true;
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Help", |ui| {
                            if ui.button("Keyboard Shortcuts").clicked() {
                                self.shortcuts_open = true;
                                ui.close_menu();
                            }
                            if ui.button("About NotebookX").clicked() {
                                self.status = "NotebookX | Native Jupyter notebook client".into();
                                ui.close_menu();
                            }
                        });
                    });
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button("Save")
                            .on_hover_text("Save notebook (Ctrl+S)")
                            .clicked()
                        {
                            self.save_notebook(false);
                        }
                        if ui
                            .button("+ Code")
                            .on_hover_text("Insert a new code cell")
                            .clicked()
                        {
                            self.add_cell("code");
                        }
                        if ui
                            .button("Move Up")
                            .on_hover_text("Move selected cell up")
                            .clicked()
                        {
                            if let Some(index) = self.selected_cell {
                                self.move_cell(index, -1);
                            }
                        }
                        if ui
                            .button("Move Down")
                            .on_hover_text("Move selected cell down")
                            .clicked()
                        {
                            if let Some(index) = self.selected_cell {
                                self.move_cell(index, 1);
                            }
                        }
                        if ui
                            .button("Run")
                            .on_hover_text(
                                "Run selected cell and select the next cell (Shift+Enter)",
                            )
                            .clicked()
                        {
                            self.run_selected_and_advance();
                        }
                        if ui.button("Run All").clicked() {
                            self.run_all_cells();
                        }
                        if self
                            .tab_kernels
                            .get(self.active_tab)
                            .is_some_and(Option::is_some)
                        {
                            if ui
                                .button("Stop Kernel")
                                .on_hover_text("Shut down kernel")
                                .clicked()
                            {
                                self.stop_kernel();
                            }
                            if ui
                                .button("Restart")
                                .on_hover_text("Restart kernel")
                                .clicked()
                            {
                                self.restart_kernel();
                            }
                        } else if ui.button("Start Kernel").clicked() {
                            self.start_kernel();
                        }
                        ui.separator();
                        let mut cell_type = self
                            .selected_cell
                            .and_then(|index| self.notebook.cells.get(index))
                            .map(|cell| {
                                (if cell.cell_type == "markdown" {
                                    "Markdown"
                                } else if cell.cell_type == "raw" {
                                    "Raw"
                                } else {
                                    "Code"
                                })
                                .to_owned()
                            })
                            .unwrap_or_else(|| "Code".to_owned());
                        let previous_cell_type = cell_type.clone();
                        egui::ComboBox::from_id_salt("jupyter_cell_type")
                            .selected_text(&cell_type)
                            .width(104.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut cell_type, "Code".to_owned(), "Code");
                                ui.selectable_value(
                                    &mut cell_type,
                                    "Markdown".to_owned(),
                                    "Markdown",
                                );
                                ui.selectable_value(&mut cell_type, "Raw".to_owned(), "Raw");
                            });
                        if cell_type != previous_cell_type {
                            if let Some(index) = self
                                .selected_cell
                                .filter(|&i| i < self.notebook.cells.len())
                            {
                                self.notebook.cells[index].cell_type = cell_type.to_lowercase();
                                self.dirty = true;
                                self.mark_session_dirty();
                            }
                        }
                        ui.separator();
                        if ui
                            .small_button("Find")
                            .on_hover_text("Find and replace in this notebook")
                            .clicked()
                        {
                            self.find_replace_open = true;
                        }
                        if ui
                            .button("Shortcuts")
                            .on_hover_text("Keyboard shortcuts and settings")
                            .clicked()
                        {
                            self.shortcuts_open = true;
                        }
                    });
                    ui.add_space(2.0);
                });
        });

        egui::TopBottomPanel::top("document_tabs").show(ctx, |ui| {
            egui::ScrollArea::horizontal()
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut activate = None;
                        let mut close = None;
                        for (index, tab) in self.tabs.iter().enumerate() {
                            let selected = index == self.active_tab;
                            let marker = if tab.dirty { " [unsaved]" } else { "" };
                            let label = format!("{}{}", tab.title(), marker);
                            let response = ui.selectable_label(selected, label);
                            if response.clicked() {
                                activate = Some(index);
                            }
                            response.on_hover_text(
                                tab.path
                                    .as_ref()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_else(|| "Unsaved notebook".into()),
                            );
                            if ui.small_button("x").on_hover_text("Close tab").clicked() {
                                close = Some(index);
                            }
                            ui.add_space(3.0);
                        }
                        if ui
                            .button("+ New tab")
                            .on_hover_text("New notebook tab")
                            .clicked()
                        {
                            self.new_notebook_tab();
                        }
                        if let Some(index) = activate {
                            self.activate_tab(index);
                        }
                        if let Some(index) = close {
                            self.request_close_tab(index);
                        }
                    });
                });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("NotebookX").strong());
                ui.separator();
                ui.label(&self.status);
                ui.label(
                    egui::RichText::new(
                        "Shift+Enter run | Esc command mode | Enter edit mode | Ctrl+S save",
                    )
                    .weak()
                    .small(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("Python notebook | local Jupyter kernel")
                            .weak()
                            .small(),
                    );
                });
            });
        });

        let mut requested_open: Option<PathBuf> = None;
        let mut requested_folder: Option<PathBuf> = None;
        egui::SidePanel::left("workspace_explorer")
            .resizable(true)
            .default_width(230.0)
            .min_width(170.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("File Browser");
                    if ui
                        .button("Refresh")
                        .on_hover_text("Refresh folder")
                        .clicked()
                    {
                        self.refresh_explorer();
                    }
                });
                if let Some(root) = &self.workspace_root {
                    ui.label(
                        egui::RichText::new(root.display().to_string())
                            .weak()
                            .small(),
                    );
                    ui.separator();
                    if ui.button("Parent folder").clicked() {
                        requested_folder = root.parent().map(PathBuf::from);
                    }
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            for entry in &self.explorer_entries {
                                let name = entry
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| entry.display().to_string());
                                if entry.is_dir() {
                                    if ui
                                        .selectable_label(false, format!("Folder  {name}"))
                                        .clicked()
                                    {
                                        requested_folder = Some(entry.clone());
                                    }
                                } else if ui
                                    .selectable_label(false, format!("Notebook  {name}"))
                                    .clicked()
                                {
                                    requested_open = Some(entry.clone());
                                }
                            }
                        });
                    if let Some(error) = &self.explorer_error {
                        ui.label(
                            egui::RichText::new(error)
                                .color(ui.visuals().error_fg_color)
                                .small(),
                        );
                    }
                } else {
                    ui.label(egui::RichText::new("Your notebooks will appear here").strong());
                    ui.label(
                        egui::RichText::new("Choose a project folder to browse .ipynb files.")
                            .weak()
                            .small(),
                    );
                    if ui.button("Choose workspace folder...").clicked() {
                        self.choose_workspace();
                    }
                }
                ui.separator();
                ui.heading("Recent");
                if self.recent_files.is_empty() {
                    ui.label(
                        egui::RichText::new("No recent notebooks yet")
                            .weak()
                            .small(),
                    );
                } else {
                    for path in &self.recent_files {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.display().to_string());
                        if ui
                            .selectable_label(
                                self.path.as_ref() == Some(path),
                                format!("Notebook  {name}"),
                            )
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            requested_open = Some(path.clone());
                        }
                    }
                }
            });
        if let Some(folder) = requested_folder {
            self.navigate_workspace(folder);
        }
        if let Some(path) = requested_open {
            self.open_notebook_path(path);
        }

        if let Some(index) = self.pending_close_tab {
            let mut decision = None;
            egui::Window::new("Unsaved changes")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!(
                        "Save changes to {} before closing?",
                        self.tabs
                            .get(index)
                            .map(NotebookTab::title)
                            .unwrap_or_else(|| "this notebook".into())
                    ));
                    ui.horizontal(|ui| {
                        if ui.button("Save and close").clicked() {
                            decision = Some(0);
                        }
                        if ui.button("Discard changes").clicked() {
                            decision = Some(1);
                        }
                        if ui.button("Cancel").clicked() {
                            decision = Some(2);
                        }
                    });
                });
            match decision {
                Some(0) => {
                    self.activate_tab(index);
                    self.save_notebook(false);
                    self.store_active_tab();
                    if !self.dirty {
                        self.remove_tab(index);
                    }
                }
                Some(1) => self.remove_tab(index),
                Some(2) => self.pending_close_tab = None,
                _ => {}
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::CollapsingHeader::new("Python environment | click to inspect")
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Python:");
                        ui.label(
                            self.environment
                                .python_version
                                .as_deref()
                                .unwrap_or("Not found"),
                        );
                        ui.separator();
                        ui.label("Jupyter:");
                        ui.label(
                            self.environment
                                .jupyter_version
                                .as_deref()
                                .unwrap_or("Not found"),
                        );
                    });
                    if let Some(path) = &self.environment.python_path {
                        ui.label(format!("Python executable: {}", path.display()));
                    }
                    if let Some(path) = &self.environment.jupyter_path {
                        ui.label(format!("Jupyter executable: {}", path.display()));
                    }
                    if !self.environment.kernels.is_empty() {
                        ui.label("Available kernels:");
                        for kernel in &self.environment.kernels {
                            ui.label(format!(
                                "- {} ({}) - {}",
                                kernel.display_name, kernel.name, kernel.language
                            ));
                            if let Some(path) = &kernel.resource_dir {
                                ui.label(
                                    egui::RichText::new(format!("  {}", path.display()))
                                        .weak()
                                        .small(),
                                );
                            }
                        }
                    } else if let Some(error) = &self.environment.jupyter_error {
                        ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color));
                    }
                });
            ui.horizontal(|ui| {
                ui.label("Kernel:");
                ui.label(&self.kernel_message);
            });
            ui.separator();
            if self.notebook.cells.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);
                    ui.heading("Welcome to NotebookX");
                    ui.label("A lightweight, native home for your Jupyter notebooks.");
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Open a notebook").clicked() {
                            self.open_notebook();
                        }
                        if ui.button("Create a code cell").clicked() {
                            self.add_cell("code");
                        }
                    });
                });
            } else {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for index in 0..self.notebook.cells.len() {
                            let mut source = self.notebook.cells[index].source_text();
                            let kind = self.notebook.cells[index].cell_type.clone();
                            let is_selected = self.selected_cell == Some(index);
                            let mut delete_requested = false;
                            let mut run_requested = false;
                            let mut move_requested = 0_isize;

                            let cell_stroke = if is_selected && self.edit_mode {
                                egui::Stroke::new(1.8, egui::Color32::from_rgb(46, 150, 94))
                            } else if is_selected {
                                egui::Stroke::new(1.8, egui::Color32::from_rgb(43, 125, 190))
                            } else {
                                egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color)
                            };
                            egui::Frame::group(ui.style())
                                .fill(ui.visuals().extreme_bg_color)
                                .stroke(cell_stroke)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let prompt = if kind == "markdown" {
                                            String::new()
                                        } else {
                                            self.notebook.cells[index].execution_count.as_ref()
                                                .and_then(serde_json::Value::as_u64)
                                                .map(|count| format!("In [{count}]:"))
                                                .unwrap_or_else(|| "In [ ]:".to_owned())
                                        };
                                        if ui.add_sized(
                                            [72.0, 22.0],
                                            egui::Label::new(egui::RichText::new(prompt).monospace().color(
                                                if is_selected { egui::Color32::from_rgb(35, 115, 185) }
                                                else { ui.visuals().weak_text_color() }
                                            )),
                                        ).interact(egui::Sense::click()).clicked() {
                                            self.selected_cell = Some(index);
                                            self.edit_mode = false;
                                            self.focused_editor_id = None;
                                            self.mark_session_dirty();
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if kind == "code"
                                                    && ui
                                                        .button("Run")
                                                        .on_hover_text("Run this cell")
                                                        .clicked()
                                                {
                                                    run_requested = true;
                                                }
                                                if ui
                                                    .small_button("Delete")
                                                    .on_hover_text("Delete cell")
                                                    .clicked()
                                                {
                                                    delete_requested = true;
                                                }
                                                if ui
                                                    .small_button("Down")
                                                    .on_hover_text("Move down")
                                                    .clicked()
                                                {
                                                    move_requested = 1;
                                                }
                                                if ui
                                                    .small_button("Up")
                                                    .on_hover_text("Move up")
                                                    .clicked()
                                                {
                                                    move_requested = -1;
                                                }
                                            },
                                        );
                                    });
                                    if kind == "markdown" && !self.markdown_editing.contains(&index)
                                    {
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Edit").clicked() {
                                                self.markdown_editing.insert(index);
                                                self.mark_session_dirty();
                                            }
                                            ui.label(
                                                egui::RichText::new("Rendered Markdown")
                                                    .weak()
                                                    .small(),
                                            );
                                        });
                                        render_markdown(ui, &source);
                                    } else {
                                        if kind == "markdown" {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    egui::RichText::new("Markdown editor")
                                                        .weak()
                                                        .small(),
                                                );
                                                if ui.small_button("Preview").clicked() {
                                                    self.markdown_editing.remove(&index);
                                                    self.mark_session_dirty();
                                                }
                                            });
                                        }
                                        let desired_rows = if source.is_empty() { 3 } else { 5 };
                                        if kind == "code" {
                                            // Construct the TextEdit only after the cell-tool
                                            // buttons have finished mutating `source`. Keeping
                                            // this borrow out of the toolbar closure avoids
                                            // overlapping mutable borrows (E0499).
                                            let editor_id = egui::Id::new(("notebookx_cell_editor", self.active_tab, index));
                                            if self.selected_cell == Some(index) {
                                                self.selected_editor_id = Some(editor_id);
                                            }
                                            let mut editor = egui::TextEdit::multiline(&mut source)
                                                .id(editor_id)
                                                .font(egui::TextStyle::Monospace)
                                                .desired_width(f32::INFINITY)
                                                .desired_rows(desired_rows);
                                            let mut layouter =
                                                |ui: &egui::Ui, text: &str, wrap_width: f32| {
                                                    let mut job =
                                                        python_layout_job(text, ui.visuals(), self.settings.editor_font_size);
                                                    job.wrap.max_width = wrap_width;
                                                    ui.fonts(|fonts| fonts.layout_job(job))
                                                };
                                            editor = editor.code_editor().layouter(&mut layouter);
                                            let response = ui.add(editor);
                                            if response.has_focus() {
                                                self.selected_cell = Some(index);
                                                self.edit_mode = true;
                                                self.focused_editor_id = Some(response.id);
                                            }
                                            if response.changed() {
                                                self.notebook.cells[index].set_source_text(source.clone());
                                                self.dirty = true;
                                                self.mark_session_dirty();
                                                self.selected_cell = Some(index);
                                            }
                                            let prefix = source
                                                .rsplit(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                                                .next()
                                                .unwrap_or("")
                                                .to_owned();
                                            if prefix.len() >= 2 {
                                                let suggestions = python_completions(&prefix);
                                                if !suggestions.is_empty() {
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.label(egui::RichText::new("Suggestions:").weak().small());
                                                        for suggestion in suggestions.iter().take(6) {
                                                            if ui.small_button(*suggestion).clicked() {
                                                                let start = source.len() - prefix.len();
                                                                source.replace_range(start.., suggestion);
                                                                self.notebook.cells[index].set_source_text(source.clone());
                                                                self.dirty = true;
                                                                self.mark_session_dirty();
                                                                self.selected_cell = Some(index);
                                                            }
                                                        }
                                                    });
                                                }
                                            }
                                            ui.horizontal_wrapped(|ui| {
                                                if ui.small_button("Python IntelliSense").on_hover_text("Ask the active Jupyter kernel for completions using the live Python namespace").clicked() {
                                                    self.request_kernel_completions(index, &source);
                                                }
                                                if self.completion_cell == Some(index) && !self.completion_suggestions.is_empty() {
                                                    ui.label(egui::RichText::new("Kernel:").weak().small());
                                                    let suggestions = self.completion_suggestions.clone();
                                                    for suggestion in suggestions.iter().take(12) {
                                                        let tooltip = self.completion_signatures
                                                            .get(suggestion)
                                                            .cloned()
                                                            .unwrap_or_else(|| "Insert this completion".to_owned());
                                                        if ui.small_button(suggestion.as_str()).on_hover_text(tooltip).clicked() {
                                                            self.apply_kernel_completion(index, suggestion);
                                                            break;
                                                        }
                                                    }
                                                }
                                            });
                                        } else {
                                            // Markdown edit mode uses its own editor; the code
                                            // editor above is intentionally scoped to code cells.
                                            let editor_id = egui::Id::new(("notebookx_cell_editor", self.active_tab, index));
                                            if self.selected_cell == Some(index) {
                                                self.selected_editor_id = Some(editor_id);
                                            }
                                            let response = ui.add(
                                                egui::TextEdit::multiline(&mut source)
                                                    .id(editor_id)
                                                    .font(egui::TextStyle::Monospace)
                                                    .desired_width(f32::INFINITY)
                                                    .desired_rows(desired_rows),
                                            );
                                            if response.has_focus() {
                                                self.selected_cell = Some(index);
                                                self.edit_mode = true;
                                                self.focused_editor_id = Some(response.id);
                                            }
                                            if response.changed() {
                                                self.notebook.cells[index].set_source_text(source);
                                                self.dirty = true;
                                                self.mark_session_dirty();
                                                self.selected_cell = Some(index);
                                            }
                                        }
                                    }
                                    if kind == "code" {
                                        let outputs = self.notebook.cells[index].outputs.len();
                                        if outputs > 0 {
                                            let output_prompt = self.notebook.cells[index]
                                                .execution_count
                                                .as_ref()
                                                .and_then(serde_json::Value::as_u64)
                                                .map(|count| format!("Out[{count}]:"))
                                                .unwrap_or_else(|| "Out[ ]:".to_owned());
                                            ui.horizontal(|ui| {
                                                ui.add_sized(
                                                    [72.0, 22.0],
                                                    egui::Label::new(egui::RichText::new(output_prompt).monospace().weak()),
                                                );
                                                ui.vertical(|ui| {
                                                    for output in &self.notebook.cells[index].outputs {
                                                        rich_output::render_output(
                                                            ui,
                                                            output,
                                                            &mut self.image_cache,
                                                        );
                                                    }
                                                });
                                            });
                                        }
                                    }
                                });
                            if run_requested {
                                self.run_cell(index);
                            }
                            if delete_requested {
                                self.delete_cell(index);
                                break;
                            }
                            if move_requested != 0 {
                                self.move_cell(index, move_requested);
                                break;
                            }
                            ui.add_space(8.0);
                        }
                    });
            }
        });
        self.store_active_tab();
    }
}

fn char_offset_to_byte(source: &str, char_offset: usize) -> usize {
    source
        .char_indices()
        .nth(char_offset)
        .map(|(byte_index, _)| byte_index)
        .unwrap_or(source.len())
}

fn transform_cell_lines<F>(source: &str, mut transform: F) -> String
where
    F: FnMut(&str) -> String,
{
    source
        .split_inclusive('\n')
        .map(|line| {
            let (body, newline) = line
                .strip_suffix('\n')
                .map_or((line, ""), |body| (body, "\n"));
            format!("{}{newline}", transform(body))
        })
        .collect()
}

fn python_completions(prefix: &str) -> Vec<&'static str> {
    const WORDS: &[&str] = &[
        "abs",
        "all",
        "any",
        "append",
        "bool",
        "break",
        "class",
        "continue",
        "def",
        "dict",
        "elif",
        "else",
        "enumerate",
        "except",
        "False",
        "filter",
        "finally",
        "float",
        "for",
        "from",
        "if",
        "import",
        "in",
        "input",
        "int",
        "isinstance",
        "lambda",
        "len",
        "list",
        "map",
        "max",
        "min",
        "None",
        "not",
        "open",
        "print",
        "range",
        "return",
        "set",
        "str",
        "sum",
        "True",
        "try",
        "tuple",
        "while",
        "with",
        "zip",
    ];
    let needle = prefix.to_ascii_lowercase();
    WORDS
        .iter()
        .copied()
        .filter(|word| word.trim_start().to_ascii_lowercase().starts_with(&needle))
        .collect()
}

#[cfg(test)]
mod workspace_state_tests {
    use super::*;

    #[test]
    fn workspace_state_round_trips_tabs_and_settings() {
        let mut notebook = Notebook::new();
        notebook.cells[0].set_source_text("# preserved session".into());
        let state = WorkspaceState {
            version: 1,
            tabs: vec![PersistedTab {
                notebook,
                path: None,
                dirty: true,
                selected_cell: Some(0),
                markdown_editing: vec![0],
            }],
            active_tab: 0,
            workspace_root: None,
            recent_files: Vec::new(),
            settings: AppSettings {
                theme: ThemeChoice::Light,
                editor_font_size: 16.0,
                autosave_seconds: 60,
                python_executable: Some(PathBuf::from("/opt/notebookx-python/bin/python")),
            },
        };

        let encoded = serde_json::to_string(&state).expect("workspace state should serialize");
        let decoded: WorkspaceState =
            serde_json::from_str(&encoded).expect("workspace state should deserialize");
        assert_eq!(decoded.tabs.len(), 1);
        assert!(decoded.tabs[0].dirty);
        assert_eq!(
            decoded.tabs[0].notebook.cells[0].source_text(),
            "# preserved session"
        );
        assert_eq!(decoded.settings.theme, ThemeChoice::Light);
        assert_eq!(decoded.settings.autosave_seconds, 60);
        assert_eq!(
            decoded.settings.python_executable,
            Some(PathBuf::from("/opt/notebookx-python/bin/python"))
        );
    }

    #[test]
    fn completion_offsets_handle_multibyte_text() {
        let source = "é = pri";
        assert_eq!(char_offset_to_byte(source, 0), 0);
        assert_eq!(char_offset_to_byte(source, 1), 2);
        assert_eq!(char_offset_to_byte(source, 7), source.len());
    }

    #[test]
    fn static_python_completions_are_case_insensitive() {
        assert!(python_completions("PR").contains(&"print"));
        assert!(python_completions("ran").contains(&"range"));
    }

    #[test]
    fn old_or_partial_settings_use_safe_defaults() {
        let settings: AppSettings =
            serde_json::from_str("{}").expect("defaults should deserialize");
        assert_eq!(settings.theme, ThemeChoice::Light);
        assert_eq!(settings.autosave_seconds, 30);
        assert!(settings.python_executable.is_none());
    }
}

#[cfg(test)]
mod command_line_path_tests {
    use super::is_notebook_path;
    use std::path::Path;

    #[test]
    fn recognizes_notebook_extensions_case_insensitively() {
        assert!(is_notebook_path(Path::new("analysis.ipynb")));
        assert!(is_notebook_path(Path::new("ANALYSIS.IPYNB")));
        assert!(!is_notebook_path(Path::new("analysis.py")));
        assert!(!is_notebook_path(Path::new("notebook.ipynb.txt")));
    }
}
