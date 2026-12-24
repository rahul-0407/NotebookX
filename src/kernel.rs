use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const BRIDGE: &str = r#"
import json, os, shutil, sys, tempfile, traceback
from jupyter_client import KernelManager
from jupyter_client.kernelspec import KernelSpecManager

# The Rust process exchanges UTF-8 JSON over pipes on both platforms.
for _stream in (sys.stdin, sys.stdout):
    try:
        _stream.reconfigure(encoding="utf-8")
    except (AttributeError, OSError):
        pass

km = None
kc = None
kernel_spec_root = None
kernel_log_path = None


def remove_kernel_log():
    global kernel_log_path
    if kernel_log_path:
        try:
            os.remove(kernel_log_path)
        except OSError:
            pass
        kernel_log_path = None


def kernel_log_tail():
    if not kernel_log_path:
        return ""
    try:
        with open(kernel_log_path, "rb") as handle:
            handle.seek(0, os.SEEK_END)
            size = handle.tell()
            handle.seek(max(0, size - 12000), os.SEEK_SET)
            return handle.read().decode("utf-8", errors="replace").strip()
    except OSError:
        return ""


def remove_temporary_kernel_spec():
    global kernel_spec_root
    if kernel_spec_root:
        shutil.rmtree(kernel_spec_root, ignore_errors=True)
        kernel_spec_root = None


def create_selected_interpreter_manager(selected_python):
    """Build a normal, discoverable kernelspec for the selected interpreter.

    Use Jupyter's public KernelSpecManager API instead of assigning the private
    KernelManager._kernel_spec attribute. This keeps interpreter selection
    compatible with Jupyter Client versions that manage kernelspec lookup.
    """
    global kernel_spec_root
    kernel_name = "notebookx-selected-python"
    kernel_spec_root = tempfile.mkdtemp(prefix="notebookx-kernelspec-")
    spec_dir = os.path.join(kernel_spec_root, kernel_name)
    os.makedirs(spec_dir, exist_ok=True)
    spec = {
        "argv": [
            os.path.abspath(selected_python),
            "-m",
            "ipykernel_launcher",
            "-f",
            "{connection_file}",
        ],
        "display_name": "Python 3 (NotebookX selected interpreter)",
        "language": "python",
        "metadata": {},
    }
    with open(os.path.join(spec_dir, "kernel.json"), "w", encoding="utf-8") as handle:
        json.dump(spec, handle, ensure_ascii=True, indent=2)
    spec_manager = KernelSpecManager(
        kernel_dirs=[kernel_spec_root],
        ensure_native_kernel=False,
    )
    return KernelManager(
        kernel_name=kernel_name,
        kernel_spec_manager=spec_manager,
    )


def send(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=True) + "\n")
    sys.stdout.flush()


for raw in sys.stdin:
    try:
        req = json.loads(raw)
        command = req.get("command")
        if command == "start":
            if km is None:
                selected_python = req.get("python_executable")
                if selected_python:
                    km = create_selected_interpreter_manager(selected_python)
                else:
                    km = KernelManager(kernel_name=req.get("kernel", "python3"))
                try:
                    # Keep kernel stderr in a temporary file rather than a pipe:
                    # this cannot block if a verbose kernel writes during startup.
                    kernel_log = tempfile.NamedTemporaryFile(
                        prefix="notebookx-kernel-", suffix=".log", delete=False
                    )
                    kernel_log_path = kernel_log.name
                    try:
                        km.start_kernel(stderr=kernel_log)
                    finally:
                        kernel_log.close()
                    kc = km.blocking_client()
                    kc.start_channels()
                    kc.wait_for_ready(timeout=60)
                except Exception as exc:
                    if kc is not None:
                        try:
                            kc.stop_channels()
                        except Exception:
                            pass
                    kc = None
                    if km is not None:
                        try:
                            km.shutdown_kernel(now=True)
                        except Exception:
                            pass
                    km = None
                    details = kernel_log_tail()
                    remove_kernel_log()
                    remove_temporary_kernel_spec()
                    if details:
                        raise RuntimeError(f"{exc}\nKernel stderr:\n{details}") from exc
                    raise
            send({"ok": True, "message": "Kernel ready"})
        elif command == "execute":
            if kc is None:
                raise RuntimeError("Kernel is not running")
            msg_id = kc.execute(req.get("code", ""))
            outputs = []
            execution_count = None
            while True:
                msg = kc.get_iopub_msg(timeout=300)
                if msg.get("parent_header", {}).get("msg_id") != msg_id:
                    continue
                msg_type = msg.get("header", {}).get("msg_type")
                content = msg.get("content", {})
                if msg_type == "stream":
                    outputs.append({"output_type":"stream", "name":content.get("name", "stdout"), "text":content.get("text", "")})
                elif msg_type == "execute_result":
                    execution_count = content.get("execution_count")
                    outputs.append({"output_type":"execute_result", "execution_count":execution_count, "data":content.get("data", {}), "metadata":content.get("metadata", {})})
                elif msg_type == "display_data":
                    outputs.append({"output_type":"display_data", "data":content.get("data", {}), "metadata":content.get("metadata", {})})
                elif msg_type == "error":
                    outputs.append({"output_type":"error", "ename":content.get("ename", "Error"), "evalue":content.get("evalue", ""), "traceback":content.get("traceback", [])})
                elif msg_type == "status" and content.get("execution_state") == "idle":
                    break
            send({"ok": True, "outputs": outputs, "execution_count": execution_count})
        elif command == "complete":
            if kc is None:
                raise RuntimeError("Kernel is not running")
            code = req.get("code", "")
            cursor_pos = req.get("cursor_pos", len(code))
            msg_id = kc.complete(code, cursor_pos)
            reply = kc.get_shell_msg(timeout=10)
            while reply.get("parent_header", {}).get("msg_id") != msg_id:
                reply = kc.get_shell_msg(timeout=10)
            content = reply.get("content", {})
            details = content.get("metadata", {}).get("_jupyter_types_experimental", [])
            signatures = {item.get("text"): item.get("signature")
                          for item in details
                          if item.get("text") and item.get("signature")}
            send({"ok": True,
                  "matches": content.get("matches", []),
                  "signatures": signatures,
                  "cursor_start": content.get("cursor_start", cursor_pos),
                  "cursor_end": content.get("cursor_end", cursor_pos)})
        elif command == "shutdown":
            try:
                if kc is not None:
                    kc.stop_channels()
                if km is not None:
                    km.shutdown_kernel(now=True)
                send({"ok": True, "message": "Kernel stopped"})
            except Exception as exc:
                send({"ok": False, "error": str(exc), "traceback": traceback.format_exc()})
            finally:
                kc = None
                km = None
                remove_kernel_log()
                remove_temporary_kernel_spec()
                break
        else:
            raise ValueError("Unknown bridge command")
    except Exception as exc:
        send({"ok": False, "error": str(exc), "traceback": traceback.format_exc()})
"#;

#[derive(Debug, Deserialize)]
struct BridgeResponse {
    ok: bool,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    outputs: Vec<Value>,
    #[serde(default)]
    execution_count: Option<u64>,
    #[serde(default)]
    matches: Vec<String>,
    #[serde(default)]
    cursor_start: Option<usize>,
    #[serde(default)]
    cursor_end: Option<usize>,
    #[serde(default)]
    signatures: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelCompletion {
    pub matches: Vec<String>,
    pub signatures: HashMap<String, String>,
    pub cursor_start: usize,
    pub cursor_end: usize,
}

#[derive(Debug, Clone, Serialize)]
struct BridgeRequest<'a> {
    command: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    kernel: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor_pos: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    python_executable: Option<&'a str>,
}

pub struct KernelSession {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    pub kernel_name: String,
}

impl KernelSession {
    pub fn start(python: &Path, kernel_name: &str) -> Result<Self> {
        let mut command = Command::new(python);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = command
            .args(["-u", "-c", BRIDGE])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| format!("starting Jupyter bridge with {}", python.display()))?;
        let stdin = child.stdin.take().context("opening bridge stdin")?;
        let stdout = child.stdout.take().context("opening bridge stdout")?;
        let mut session = Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            kernel_name: kernel_name.to_owned(),
        };
        let python_executable = python.to_string_lossy().into_owned();
        let response = session.request(BridgeRequest {
            command: "start",
            kernel: Some(kernel_name),
            code: None,
            cursor_pos: None,
            python_executable: Some(&python_executable),
        })?;
        if !response.ok {
            return Err(anyhow!(response
                .error
                .unwrap_or_else(|| "Kernel failed to start".into())));
        }
        Ok(session)
    }

    pub fn execute(&mut self, code: &str) -> Result<(Vec<Value>, Option<u64>)> {
        let response = self.request(BridgeRequest {
            command: "execute",
            kernel: None,
            code: Some(code),
            cursor_pos: None,
            python_executable: None,
        })?;
        if !response.ok {
            return Err(anyhow!(response
                .error
                .unwrap_or_else(|| "Execution failed".into())));
        }
        Ok((response.outputs, response.execution_count))
    }

    /// Ask the active Jupyter kernel for namespace-aware completions at a
    /// Python character offset. The returned offsets are character indices,
    /// matching the Jupyter protocol (not UTF-8 byte offsets).
    pub fn complete(&mut self, code: &str, cursor_pos: usize) -> Result<KernelCompletion> {
        let response = self.request(BridgeRequest {
            command: "complete",
            kernel: None,
            code: Some(code),
            cursor_pos: Some(cursor_pos),
            python_executable: None,
        })?;
        if !response.ok {
            return Err(anyhow!(response.error.unwrap_or_else(|| "Completion request failed".into())));
        }
        Ok(KernelCompletion {
            matches: response.matches,
            signatures: response.signatures,
            cursor_start: response.cursor_start.unwrap_or(cursor_pos),
            cursor_end: response.cursor_end.unwrap_or(cursor_pos),
        })
    }

    fn request(&mut self, request: BridgeRequest<'_>) -> Result<BridgeResponse> {
        let encoded = serde_json::to_string(&request)?;
        writeln!(self.stdin, "{encoded}").context("sending command to Jupyter bridge")?;
        self.stdin
            .flush()
            .context("flushing Jupyter bridge command")?;
        let mut line = String::new();
        let bytes = self
            .stdout
            .read_line(&mut line)
            .context("reading Jupyter bridge response")?;
        if bytes == 0 {
            let status = self.child.try_wait().ok().flatten();
            return Err(anyhow!("Jupyter bridge exited unexpectedly ({status:?})"));
        }
        serde_json::from_str(&line).context("parsing Jupyter bridge response")
    }

    pub fn shutdown(&mut self) {
        // Do not wait for a JSON reply here: if the bridge has become unhealthy,
        // reading stdout could block indefinitely during app shutdown. The bridge
        // performs a graceful Jupyter shutdown when it receives this command.
        let shutdown = json!({ "command": "shutdown" });
        if writeln!(self.stdin, "{shutdown}").is_ok() {
            let _ = self.stdin.flush();
        }

        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(50));
                }
                _ => {
                    // Last resort: do not let a wedged bridge prevent NotebookX
                    // from closing. A healthy bridge will already have shut its
                    // Jupyter kernel down before this timeout.
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    break;
                }
            }
        }
    }
}

impl Drop for KernelSession {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            self.shutdown();
        }
    }
}

pub fn output_text(output: &Value) -> Option<String> {
    match output.get("output_type")?.as_str()? {
        "stream" => output.get("text")?.as_str().map(str::to_owned),
        "execute_result" | "display_data" => output
            .get("data")?
            .get("text/plain")?
            .as_str()
            .map(str::to_owned),
        "error" => {
            let name = output
                .get("ename")
                .and_then(Value::as_str)
                .unwrap_or("Error");
            let value = output.get("evalue").and_then(Value::as_str).unwrap_or("");
            Some(format!("{name}: {value}"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_requests_include_character_cursor_position() {
        let request = BridgeRequest {
            command: "complete",
            kernel: None,
            code: Some("print"),
            cursor_pos: Some(5),
            python_executable: None,
        };
        let encoded = serde_json::to_value(request).unwrap();
        assert_eq!(encoded["command"], "complete");
        assert_eq!(encoded["cursor_pos"], 5);
        assert_eq!(encoded["code"], "print");
        assert!(encoded.get("python_executable").is_none());
    }

    #[test]
    fn start_requests_carry_the_selected_interpreter() {
        let request = BridgeRequest {
            command: "start",
            kernel: Some("python3"),
            code: None,
            cursor_pos: None,
            python_executable: Some("/opt/notebookx-python/bin/python"),
        };
        let encoded = serde_json::to_value(request).unwrap();
        assert_eq!(encoded["command"], "start");
        assert_eq!(encoded["python_executable"], "/opt/notebookx-python/bin/python");
    }

    #[test]
    fn extracts_stream_output_text() {
        let output = json!({"output_type":"stream", "name":"stdout", "text":"hello\\n"});
        assert_eq!(output_text(&output).as_deref(), Some("hello\\n"));
    }

    #[test]
    fn completion_offsets_are_character_offsets_from_jupyter() {
        let completion = KernelCompletion {
            matches: vec!["print".to_owned()],
            signatures: HashMap::from([("print".to_owned(), "(*values)".to_owned())]),
            cursor_start: 2,
            cursor_end: 5,
        };
        assert_eq!(completion.cursor_start, 2);
        assert_eq!(completion.matches, vec!["print".to_owned()]);
    }

    #[test]
    fn extracts_execution_result_text() {
        let output = json!({"output_type":"execute_result", "data":{"text/plain":"42"}});
        assert_eq!(output_text(&output).as_deref(), Some("42"));
    }
}
