use std::path::{Path, PathBuf};

use bichique_proto::TaskId;
use tokio::process::Command;

use crate::error::{Result, SandboxError};

/// Manages one git worktree and branch per task.
#[derive(Debug, Clone)]
pub struct WorktreeManager {
    repo_root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    task_id: TaskId,
    path: PathBuf,
    branch: String,
}

impl Worktree {
    #[must_use]
    pub const fn task_id(&self) -> TaskId {
        self.task_id
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn branch(&self) -> &str {
        &self.branch
    }
}

impl WorktreeManager {
    #[must_use]
    pub fn new(repo_root: impl Into<PathBuf>) -> Self {
        Self {
            repo_root: repo_root.into(),
        }
    }

    #[must_use]
    pub fn repo_root(&self) -> &Path {
        &self.repo_root
    }

    #[must_use]
    pub fn worktree_path(&self, task_id: TaskId) -> PathBuf {
        self.repo_root.join(".worktrees").join(task_id.to_string())
    }

    #[must_use]
    pub fn branch_name(task_id: TaskId) -> String {
        format!("bichique/{task_id}")
    }

    /// Create `.worktrees/{task_id}` on a new `bichique/{task_id}` branch.
    pub async fn create(&self, task_id: TaskId) -> Result<Worktree> {
        self.ensure_git_repository().await?;
        let path = self.worktree_path(task_id);
        if path.exists() {
            return Err(SandboxError::WorktreeExists(path));
        }

        tokio::fs::create_dir_all(self.repo_root.join(".worktrees")).await?;
        let branch = Self::branch_name(task_id);
        run_git(
            &self.repo_root,
            &[
                "worktree".to_string(),
                "add".to_string(),
                "--quiet".to_string(),
                "-b".to_string(),
                branch.clone(),
                path.to_string_lossy().into_owned(),
                "HEAD".to_string(),
            ],
        )
        .await?;

        Ok(Worktree {
            task_id,
            path,
            branch,
        })
    }

    /// Remove a task's worktree. The branch is intentionally left in place so a
    /// review can still be opened after teardown.
    pub async fn remove(&self, task_id: TaskId, force: bool) -> Result<()> {
        let path = self.worktree_path(task_id);
        if !path.exists() {
            return Ok(());
        }
        let mut args = vec!["worktree".to_string(), "remove".to_string()];
        if force {
            args.push("--force".to_string());
        }
        args.push(path.to_string_lossy().into_owned());
        run_git(&self.repo_root, &args).await?;
        Ok(())
    }

    async fn ensure_git_repository(&self) -> Result<()> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.repo_root)
            .args(["rev-parse", "--is-inside-work-tree"])
            .output()
            .await?;
        if !output.status.success() {
            return Err(SandboxError::NotAGitRepository(self.repo_root.clone()));
        }
        Ok(())
    }
}

async fn run_git(repo_root: &Path, args: &[String]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(args)
        .output()
        .await?;
    if !output.status.success() {
        return Err(SandboxError::Git {
            command: format!("git {}", args.join(" ")),
            status: output.status.to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use tempfile::TempDir;

    use super::*;

    fn git(repo: &Path, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    async fn repo() -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-b", "main"]);
        git(dir.path(), &["config", "user.email", "test@example.com"]);
        git(dir.path(), &["config", "user.name", "Bichique Test"]);
        tokio::fs::write(dir.path().join("README.md"), "hello")
            .await
            .unwrap();
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-m", "initial"]);
        dir
    }

    #[tokio::test]
    async fn creates_reads_and_removes_a_worktree() {
        let dir = repo().await;
        let manager = WorktreeManager::new(dir.path());
        let task_id = TaskId::new();

        let worktree = manager.create(task_id).await.unwrap();
        assert!(worktree.path().exists());
        assert_eq!(worktree.branch(), format!("bichique/{task_id}"));
        assert_eq!(
            tokio::fs::read_to_string(worktree.path().join("README.md"))
                .await
                .unwrap(),
            "hello"
        );

        let branches = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["branch", "--list", &format!("bichique/{task_id}")])
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&branches.stdout).contains(&task_id.to_string()));

        manager.remove(task_id, true).await.unwrap();
        assert!(!worktree.path().exists());
    }

    #[tokio::test]
    async fn rejects_duplicate_worktrees() {
        let dir = repo().await;
        let manager = WorktreeManager::new(dir.path());
        let task_id = TaskId::new();
        manager.create(task_id).await.unwrap();
        let error = manager.create(task_id).await.unwrap_err();
        assert!(matches!(error, SandboxError::WorktreeExists(_)));
    }
}
