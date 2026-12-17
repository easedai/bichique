use std::path::Path;
use std::process::Command;
use std::time::Duration;

use bichique_sandbox::{DockerConfig, DockerSandbox, Sandbox, SandboxError};

fn config() -> DockerConfig {
    DockerConfig::new(
        std::env::var("BICHIQUE_TEST_DOCKER_IMAGE").unwrap_or_else(|_| "alpine:3.22".into()),
    )
}

fn assert_removed(id: &str) {
    let output = Command::new("docker")
        .args(["container", "inspect", id])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("No such"));
}

#[tokio::test]
#[ignore = "requires a local Docker daemon and test image"]
async fn docker_task_uses_one_bounded_container_and_preserves_worktree_files() {
    let root = tempfile::tempdir().unwrap();
    let workspace = root.path().join("task, a");
    std::fs::create_dir(&workspace).unwrap();
    let mut sandbox = DockerSandbox::start(&workspace, config()).await.unwrap();
    let id = sandbox.exec("hostname").await.unwrap().stdout;
    let id = id.trim();
    let inspect = Command::new("docker")
        .args(["inspect", "--format", "{{.HostConfig.NetworkMode}} {{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.ReadonlyRootfs}}", id])
        .output()
        .unwrap();
    assert!(inspect.status.success());
    assert_eq!(
        String::from_utf8_lossy(&inspect.stdout).trim(),
        "none 1000000000 536870912 true"
    );
    assert_eq!(sandbox.exec("pwd").await.unwrap().stdout, "/workspace\n");

    let path = Path::new("a file's contents.bin");
    let bytes = [0, 0xff, b'\n', 4];
    sandbox.write_file(path, &bytes).await.unwrap();
    assert_eq!(sandbox.read_file(path).await.unwrap(), bytes);
    assert_eq!(std::fs::read(workspace.join(path)).unwrap(), bytes);
    let failed = sandbox
        .exec("printf out; printf err >&2; exit 7")
        .await
        .unwrap();
    assert_eq!(
        (
            failed.status,
            failed.stdout.as_str(),
            failed.stderr.as_str()
        ),
        (Some(7), "out", "err")
    );

    sandbox.teardown().await.unwrap();
    sandbox.teardown().await.unwrap();
    assert!(matches!(
        sandbox.exec("pwd").await,
        Err(SandboxError::Closed)
    ));
    assert_removed(id);
    assert_eq!(std::fs::read(workspace.join(path)).unwrap(), bytes);
}

#[tokio::test]
#[ignore = "requires a local Docker daemon and test image"]
async fn timeout_removes_the_task_container() {
    let workspace = tempfile::tempdir().unwrap();
    let mut policy = config();
    policy.command_timeout = Duration::from_secs(2);
    let mut sandbox = DockerSandbox::start(workspace.path(), policy)
        .await
        .unwrap();
    let id = sandbox.exec("hostname").await.unwrap().stdout;
    assert!(matches!(
        sandbox.exec("sleep 60").await,
        Err(SandboxError::Timeout)
    ));
    assert_removed(id.trim());
    sandbox.teardown().await.unwrap();
}

#[tokio::test]
#[ignore = "requires a local Docker daemon"]
async fn missing_local_image_reports_startup_failure() {
    let workspace = tempfile::tempdir().unwrap();
    let unavailable = DockerConfig::new(format!(
        "bichique-missing:{}",
        bichique_proto::TaskId::new()
    ));
    assert!(matches!(
        DockerSandbox::start(workspace.path(), unavailable).await,
        Err(SandboxError::Docker {
            operation: "run",
            ..
        })
    ));
}

#[tokio::test]
#[ignore = "requires a local Docker daemon and test image"]
async fn teardown_after_container_lifetime_expires() {
    let workspace = tempfile::tempdir().unwrap();
    let mut policy = config();
    policy.lifetime = Duration::from_secs(4);
    let mut sandbox = DockerSandbox::start(workspace.path(), policy)
        .await
        .unwrap();
    let id = sandbox.exec("hostname").await.unwrap().stdout;
    tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            let inspect = tokio::process::Command::new("docker")
                .args(["container", "inspect", id.trim()])
                .output()
                .await
                .unwrap();
            if !inspect.status.success() {
                assert!(String::from_utf8_lossy(&inspect.stderr).contains("No such"));
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    })
    .await
    .unwrap();
    sandbox.teardown().await.unwrap();
}
