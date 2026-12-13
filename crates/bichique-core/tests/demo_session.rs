use std::sync::Arc;

use bichique_core::demo::{FakeProvider, demo_tools};
use bichique_core::{AgentSession, AllowAll, ApprovalBroker, AskForTool, ModelProvider};
use bichique_proto::{Event, MessageRole, PermissionDecision, SessionEndReason, SessionId};
use tokio::sync::mpsc;

async fn collect(mut receiver: mpsc::Receiver<Event>) -> Vec<Event> {
    let mut events = Vec::new();
    while let Some(event) = receiver.recv().await {
        events.push(event);
    }
    events
}

#[tokio::test]
async fn fake_session_runs_end_to_end() {
    let (sender, receiver) = mpsc::channel(64);
    let provider: Arc<dyn ModelProvider> = Arc::new(FakeProvider::scripted());
    let session = AgentSession::new(
        SessionId::new(),
        provider,
        demo_tools(),
        Arc::new(AllowAll),
        ApprovalBroker::default(),
        sender,
    );

    session.run("say hello").await.unwrap();
    let events = collect(receiver).await;

    let kinds: Vec<&str> = events.iter().map(Event::kind).collect();
    assert_eq!(
        kinds,
        vec![
            "session_started",
            "message",
            "message",
            "tool_call",
            "tool_result",
            "message",
            "session_ended",
        ]
    );

    let session_id = events[0].session_id();
    for (index, event) in events.iter().enumerate() {
        assert_eq!(event.session_id(), session_id);
        assert_eq!(event.seq(), u64::try_from(index).unwrap() + 1);
    }

    assert!(matches!(
        events[1],
        Event::Message {
            role: MessageRole::User,
            ..
        }
    ));
    assert!(matches!(
        events[5],
        Event::Message {
            role: MessageRole::Assistant,
            ..
        }
    ));
    assert!(matches!(
        events[6],
        Event::SessionEnded {
            reason: SessionEndReason::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn approval_is_requested_and_resolved() {
    let broker = ApprovalBroker::default();
    let (sender, mut receiver) = mpsc::channel(64);
    let provider: Arc<dyn ModelProvider> = Arc::new(FakeProvider::echo_script());
    let session = AgentSession::new(
        SessionId::new(),
        provider,
        demo_tools(),
        Arc::new(AskForTool::new("echo")),
        broker.clone(),
        sender,
    );

    let task = tokio::spawn(session.run("echo something"));
    let mut approval_id = None;
    while let Some(event) = receiver.recv().await {
        if let Event::ApprovalRequested {
            approval_id: id, ..
        } = event
        {
            approval_id = Some(id);
            break;
        }
    }
    let approval_id = approval_id.expect("approval requested");
    assert!(broker.resolve(approval_id, PermissionDecision::Allow).await);
    task.await.unwrap().unwrap();

    let mut rest = Vec::new();
    while let Some(event) = receiver.recv().await {
        rest.push(event);
    }
    assert!(rest.iter().any(|event| matches!(
        event,
        Event::ApprovalResolved {
            decision: PermissionDecision::Allow,
            ..
        }
    )));
    assert!(
        rest.iter()
            .any(|event| matches!(event, Event::ToolResult { ok: true, .. }))
    );
    assert!(matches!(
        rest.last(),
        Some(Event::SessionEnded {
            reason: SessionEndReason::Completed,
            ..
        })
    ));
}
