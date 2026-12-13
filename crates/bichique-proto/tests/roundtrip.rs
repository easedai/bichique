use bichique_proto::*;
use jiff::Timestamp;
use serde_json::json;

fn timestamp() -> Timestamp {
    Timestamp::from_second(1_700_000_000).unwrap()
}

fn meta(seq: u64) -> EventMeta {
    EventMeta {
        session_id: SessionId::new(),
        seq,
        timestamp: timestamp(),
    }
}

fn events() -> Vec<Event> {
    let approval_id = ApprovalId::new();
    let memory_id = MemoryId::new();
    let user_id = UserId::new();
    let team_id = TeamId::new();
    vec![
        Event::SessionStarted {
            meta: meta(1),
            task_id: Some(TaskId::new()),
            runner_id: Some(RunnerId::new()),
        },
        Event::Message {
            meta: meta(2),
            role: MessageRole::Assistant,
            content: "hello".to_string(),
        },
        Event::ToolCall {
            meta: meta(3),
            call_id: "call-1".to_string(),
            tool: "Bash".to_string(),
            arguments: json!({"command": "git status"}),
        },
        Event::ToolResult {
            meta: meta(4),
            call_id: "call-1".to_string(),
            ok: true,
            output: json!({"stdout": "clean"}),
            duration_ms: Some(12),
        },
        Event::ApprovalRequested {
            meta: meta(5),
            approval_id,
            call_id: "call-2".to_string(),
            tool: "Bash".to_string(),
            arguments: json!({"command": "rm -rf target"}),
            reason: Some("destructive command".to_string()),
        },
        Event::ApprovalResolved {
            meta: meta(6),
            approval_id,
            decision: PermissionDecision::Deny,
            resolved_by: Some(user_id),
        },
        Event::DiffProduced {
            meta: meta(7),
            path: "src/main.rs".to_string(),
            diff: "--- a/src/main.rs\n+++ b/src/main.rs\n".to_string(),
        },
        Event::MemoryRead {
            meta: meta(8),
            memory_id,
            scope: MemoryScope::Personal { owner: user_id },
        },
        Event::MemoryWritten {
            meta: meta(9),
            memory_id,
            scope: MemoryScope::Team { team_id },
            author: user_id,
        },
        Event::Error {
            meta: meta(10),
            code: "model_error".to_string(),
            message: "provider unavailable".to_string(),
            retryable: true,
        },
        Event::SessionEnded {
            meta: meta(11),
            reason: SessionEndReason::Completed,
            summary: Some("done".to_string()),
        },
    ]
}

#[test]
fn every_event_round_trips() {
    for event in events() {
        let json = serde_json::to_string(&event).unwrap();
        let decoded: Event = serde_json::from_str(&json).unwrap();
        assert_eq!(event, decoded, "failed round trip for {json}");
    }
}

#[test]
fn event_json_is_flat_and_tagged() {
    let event = Event::Message {
        meta: EventMeta {
            session_id: SessionId::from_uuid(uuid::Uuid::nil()),
            seq: 7,
            timestamp: timestamp(),
        },
        role: MessageRole::User,
        content: "hi".to_string(),
    };
    let value: serde_json::Value = serde_json::to_value(event).unwrap();
    assert_eq!(value["type"], "message");
    assert_eq!(value["seq"], 7);
    assert_eq!(value["role"], "user");
    assert_eq!(value["content"], "hi");
    assert!(value.get("meta").is_none());
}

#[test]
fn control_messages_round_trip() {
    let org_id = OrgId::new();
    let project = Project {
        id: ProjectId::new(),
        org_id,
        team_id: Some(TeamId::new()),
        name: "bichique".to_string(),
        slug: "bichique".to_string(),
        repo_url: Some("https://example.com/bichique".to_string()),
        default_branch: Some("main".to_string()),
        created_at: timestamp(),
    };
    let task = Task {
        id: TaskId::new(),
        org_id,
        project_id: project.id,
        title: "Implement protocol".to_string(),
        description: Some("Add typed events".to_string()),
        status: TaskStatus::InProgress,
        created_by: Some(UserId::new()),
        created_at: timestamp(),
        updated_at: timestamp(),
    };
    let session = SessionSummary {
        id: SessionId::new(),
        org_id,
        project_id: project.id,
        task_id: Some(task.id),
        runner_id: Some(RunnerId::new()),
        status: SessionStatus::AwaitingApproval,
        created_at: timestamp(),
        started_at: Some(timestamp()),
        ended_at: None,
    };

    let requests = vec![
        serde_json::to_value(CreateProjectRequest {
            org_id,
            team_id: project.team_id,
            name: project.name.clone(),
            slug: project.slug.clone(),
            repo_url: project.repo_url.clone(),
            default_branch: project.default_branch.clone(),
        })
        .unwrap(),
        serde_json::to_value(CreateTaskRequest {
            org_id,
            project_id: project.id,
            title: task.title.clone(),
            description: task.description.clone(),
            created_by: task.created_by,
        })
        .unwrap(),
        serde_json::to_value(ListSessionsRequest {
            org_id,
            project_id: Some(project.id),
            limit: Some(50),
        })
        .unwrap(),
        serde_json::to_value(ResolveApprovalRequest {
            org_id,
            session_id: session.id,
            approval_id: ApprovalId::new(),
            decision: PermissionDecision::Allow,
        })
        .unwrap(),
    ];

    for value in requests {
        let encoded = serde_json::to_string(&value).unwrap();
        let _decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    }

    for value in [
        serde_json::to_value(project).unwrap(),
        serde_json::to_value(task).unwrap(),
        serde_json::to_value(session).unwrap(),
    ] {
        let encoded = serde_json::to_string(&value).unwrap();
        let _decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    }
}

#[test]
fn ids_are_uuid_v7() {
    let id = SessionId::new();
    assert_eq!(id.as_uuid().get_version_num(), 7);
    assert_ne!(id, SessionId::new());
}

#[test]
fn protocol_version_is_stable() {
    assert_eq!(PROTOCOL_VERSION, 1);
    assert_eq!(PROTOCOL_VERSION_STR, "1");
}
