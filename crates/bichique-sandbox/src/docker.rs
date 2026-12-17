//! Docker CLI backend for a task workspace on the daemon host.
use std::path::{Component, Path};
use std::process::{Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use bichique_proto::TaskId;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::timeout;

use crate::{CommandOutput, Result, Sandbox, SandboxError};

const CONTROL_TIMEOUT: Duration = Duration::from_secs(30);
const OUTPUT_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DockerNetwork {
    #[default]
    None,
    Bridge,
}

/// Trusted operator policy, independent of tool permission decisions.
#[derive(Debug, Clone)]
pub struct DockerConfig {
    pub image: String,
    pub network: DockerNetwork,
    pub cpus: u32,
    pub memory_bytes: u64,
    pub command_timeout: Duration,
    pub lifetime: Duration,
}

impl DockerConfig {
    pub fn new(image: impl Into<String>) -> Self {
        Self {
            image: image.into(),
            network: DockerNetwork::None,
            cpus: 1,
            memory_bytes: 512 * 1024 * 1024,
            command_timeout: Duration::from_secs(30),
            lifetime: Duration::from_mins(15),
        }
    }
}

/// One container for the sandbox's lifetime. The worktree survives teardown.
#[derive(Debug)]
pub struct DockerSandbox {
    name: String,
    command_timeout: Duration,
    closed: AtomicBool,
}

impl DockerSandbox {
    /// The image must already exist on the local Docker daemon.
    pub async fn start(workspace: &Path, config: DockerConfig) -> Result<Self> {
        if config.image.is_empty()
            || config.cpus == 0
            || config.memory_bytes == 0
            || config.command_timeout.is_zero()
            || config.lifetime.as_secs() == 0
        {
            return Err(SandboxError::InvalidConfig(
                "supply an image, positive limits, and a lifetime of at least one second",
            ));
        }
        let workspace = tokio::fs::canonicalize(workspace).await?;
        let metadata = tokio::fs::metadata(&workspace).await?;
        if workspace.parent().is_none() || !metadata.is_dir() {
            return Err(SandboxError::InvalidConfig(
                "workspace must be a dedicated directory",
            ));
        }
        let source = workspace.to_str().ok_or(SandboxError::InvalidConfig(
            "Docker mount paths must be UTF-8",
        ))?;
        // --mount is parsed as CSV. Quote the complete source field.
        let mount = format!(
            "type=bind,\"source={}\",target=/workspace",
            source.replace('"', "\"\"")
        );
        let sandbox = Self {
            name: format!("bichique-{}", TaskId::new()),
            command_timeout: config.command_timeout,
            closed: AtomicBool::new(false),
        };
        let mut cmd = Command::new("docker");
        cmd.arg("run");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            cmd.arg("--user")
                .arg(format!("{}:{}", metadata.uid(), metadata.gid()));
        }
        cmd.args([
            "--detach",
            "--rm",
            "--pull=never",
            "--name",
            &sandbox.name,
            "--mount",
            &mount,
            "--workdir",
            "/workspace",
            "--read-only",
            "--tmpfs",
            "/tmp",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--cpus",
            &config.cpus.to_string(),
            "--memory",
            &config.memory_bytes.to_string(),
            "--memory-swap",
            &config.memory_bytes.to_string(),
            "--network",
            match config.network {
                DockerNetwork::None => "none",
                DockerNetwork::Bridge => "bridge",
            },
            "--entrypoint",
            "sleep",
            "--",
            &config.image,
            &config.lifetime.as_secs().to_string(),
        ]);
        if let Err(error) = control(cmd, "run").await {
            let _ = sandbox.remove().await;
            return Err(error);
        }
        // Detached start can return before the entrypoint exits. Confirm exec is available.
        let probe = sandbox.execute(&["sh", "-c", ":"], &[]).await;
        if let Err(error) = probe.and_then(|output| checked(output, "startup probe")) {
            let _ = sandbox.remove().await;
            return Err(error);
        }
        Ok(sandbox)
    }

    async fn remove(&self) -> Result<()> {
        let mut cmd = Command::new("docker");
        cmd.args(["rm", "--force", &self.name]);
        control(cmd, "rm").await
    }

    async fn execute(&self, args: &[&str], input: &[u8]) -> Result<Output> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(SandboxError::Closed);
        }
        let mut cmd = Command::new("docker");
        cmd.args(["exec", "-i", &self.name]).args(args);
        let result = timeout(self.command_timeout, run(cmd, input)).await;
        match result {
            Ok(Ok(output)) => Ok(output),
            other => {
                // Killing only the CLI would leave the process running in the container.
                self.remove().await?;
                self.closed.store(true, Ordering::Relaxed);
                other.unwrap_or(Err(SandboxError::Timeout))
            }
        }
    }
}

async fn control(cmd: Command, operation: &'static str) -> Result<()> {
    let output = timeout(CONTROL_TIMEOUT, run(cmd, &[]))
        .await
        .map_err(|_| SandboxError::Timeout)??;
    checked(output, operation).map(|_| ())
}

fn checked(output: Output, operation: &'static str) -> Result<Output> {
    if !output.status.success() {
        return Err(SandboxError::Docker {
            operation,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(output)
}

async fn bounded(reader: impl AsyncRead + Unpin) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    reader.take(OUTPUT_LIMIT + 1).read_to_end(&mut data).await?;
    if data.len() as u64 > OUTPUT_LIMIT {
        return Err(SandboxError::OutputLimit);
    }
    Ok(data)
}

async fn run(mut cmd: Command, input: &[u8]) -> Result<Output> {
    let mut child = cmd
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let send = async {
        let result = stdin.write_all(input).await;
        drop(stdin);
        Ok::<_, SandboxError>(result)
    };
    let (written, stdout, stderr, status) =
        tokio::try_join!(send, bounded(stdout), bounded(stderr), async {
            child.wait().await.map_err(SandboxError::from)
        })?;
    if status.success() {
        written?;
    }
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

fn relative(path: &Path) -> Result<&str> {
    if path.as_os_str().is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(SandboxError::InvalidPath(path.to_owned()));
    }
    path.to_str()
        .ok_or_else(|| SandboxError::InvalidPath(path.to_owned()))
}

// Enter the physical parent before addressing the leaf. Keeping this work
// inside the container also gives a task the identical mount view as exec.
const FILE_DIR: &str = r#"
set -eu
path="/workspace/$1"
cd -P "${path%/*}"
case "$PWD/" in /workspace/*) ;; *) exit 1 ;; esac
file="./${path##*/}"
test ! -L "$file"
"#;
const READ_FILE: &str = r#"test -f "$file" && cat "$file""#;
const WRITE_FILE: &str = r#"
test ! -e "$file" || test -f "$file"
tmp=$(mktemp ./.bichique-write.XXXXXX)
trap 'rm -f "$tmp"' EXIT
if test -f "$file"; then cp -p "$file" "$tmp"; fi
cat > "$tmp"
mv -f "$tmp" "$file"
"#;

#[async_trait]
impl Sandbox for DockerSandbox {
    async fn exec(&self, command: &str) -> Result<CommandOutput> {
        let output = self.execute(&["sh", "-c", command], &[]).await?;
        Ok(CommandOutput {
            status: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    async fn read_file(&self, path: &Path) -> Result<Vec<u8>> {
        let output = self
            .execute(
                &[
                    "sh",
                    "-c",
                    &format!("{FILE_DIR}{READ_FILE}"),
                    "read_file",
                    relative(path)?,
                ],
                &[],
            )
            .await?;
        Ok(checked(output, "read_file")?.stdout)
    }

    async fn write_file(&self, path: &Path, contents: &[u8]) -> Result<()> {
        let output = self
            .execute(
                &[
                    "sh",
                    "-c",
                    &format!("{FILE_DIR}{WRITE_FILE}"),
                    "write_file",
                    relative(path)?,
                ],
                contents,
            )
            .await?;
        checked(output, "write_file").map(|_| ())
    }

    async fn teardown(&mut self) -> Result<()> {
        if !self.closed.load(Ordering::Relaxed) {
            self.remove().await?;
            self.closed.store(true, Ordering::Relaxed);
        }
        Ok(())
    }
}
