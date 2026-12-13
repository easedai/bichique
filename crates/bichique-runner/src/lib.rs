use std::sync::Arc;

use bichique_core::demo::{FakeProvider, demo_tools};
use bichique_core::{AgentSession, ApprovalBroker, AskForTool, PermissionEngine};
use bichique_proto::{Event, SessionId};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoApproval {
    Allow,
    AskForEcho,
}

pub struct DemoHandle {
    pub session_id: SessionId,
    pub events: mpsc::Receiver<Event>,
    pub approvals: ApprovalBroker,
}

/// Start a deterministic demo session. The returned handle is used by the TUI
/// and by the runner binary's JSONL printer.
#[must_use]
pub fn start_demo(approval: DemoApproval) -> DemoHandle {
    let (sender, receiver) = mpsc::channel(128);
    let approvals = ApprovalBroker::default();
    let session_id = SessionId::new();
    let provider: Arc<dyn bichique_core::ModelProvider> = Arc::new(FakeProvider::scripted());
    let permissions: Arc<dyn PermissionEngine> = match approval {
        DemoApproval::Allow => Arc::new(bichique_core::AllowAll),
        DemoApproval::AskForEcho => Arc::new(AskForTool::new("echo")),
    };
    let session = AgentSession::new(
        session_id,
        provider,
        demo_tools(),
        permissions,
        approvals.clone(),
        sender,
    );

    tokio::spawn(async move {
        if let Err(error) = session.run("Demonstrate a bichique session").await {
            tracing::error!(%error, "demo session failed");
        }
    });

    DemoHandle {
        session_id,
        events: receiver,
        approvals,
    }
}

/// Run the embedded demo and print one protocol event per JSON line on stdout.
pub async fn run_demo_cli() -> anyhow::Result<()> {
    let mut handle = start_demo(DemoApproval::Allow);
    tracing::info!(session_id = %handle.session_id, "starting demo session");
    while let Some(event) = handle.events.recv().await {
        println!("{}", serde_json::to_string(&event)?);
    }
    Ok(())
}
