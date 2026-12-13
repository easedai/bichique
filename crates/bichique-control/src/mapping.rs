use bichique_proto as proto;
use bichique_proto::{PermissionDecision, SessionStatus, TaskStatus};

use crate::error::{ControlError, Result};
use crate::models;

pub(crate) fn team(row: models::Team) -> proto::Team {
    proto::Team {
        id: proto::TeamId::from(row.id),
        org_id: proto::OrgId::from(row.org_id),
        name: row.name,
        slug: row.slug,
        created_at: row.created_at,
    }
}

pub(crate) fn project(row: models::Project) -> proto::Project {
    proto::Project {
        id: proto::ProjectId::from(row.id),
        org_id: proto::OrgId::from(row.org_id),
        team_id: row.team_id.map(proto::TeamId::from),
        name: row.name,
        slug: row.slug,
        repo_url: row.repo_url,
        default_branch: row.default_branch,
        created_at: row.created_at,
    }
}

pub(crate) fn task(row: models::Task) -> Result<proto::Task> {
    let status = TaskStatus::parse(&row.status)
        .ok_or_else(|| ControlError::InvalidData(format!("unknown task status: {}", row.status)))?;
    Ok(proto::Task {
        id: proto::TaskId::from(row.id),
        org_id: proto::OrgId::from(row.org_id),
        project_id: proto::ProjectId::from(row.project_id),
        title: row.title,
        description: row.description,
        status,
        created_by: row.created_by.map(proto::UserId::from),
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub(crate) fn session(row: models::Session) -> Result<proto::SessionSummary> {
    let status = SessionStatus::parse(&row.status).ok_or_else(|| {
        ControlError::InvalidData(format!("unknown session status: {}", row.status))
    })?;
    Ok(proto::SessionSummary {
        id: proto::SessionId::from(row.id),
        org_id: proto::OrgId::from(row.org_id),
        project_id: proto::ProjectId::from(row.project_id),
        task_id: row.task_id.map(proto::TaskId::from),
        runner_id: row.runner_id.map(proto::RunnerId::from),
        status,
        created_at: row.created_at,
        started_at: row.started_at,
        ended_at: row.ended_at,
    })
}

pub(crate) fn policy(row: models::Policy) -> Result<proto::PolicyRule> {
    let decision = PermissionDecision::parse(&row.decision).ok_or_else(|| {
        ControlError::InvalidData(format!("unknown policy decision: {}", row.decision))
    })?;
    Ok(proto::PolicyRule {
        id: proto::PolicyId::from(row.id),
        tool_pattern: row.tool_pattern,
        decision,
        priority: row.priority,
        description: row.description,
    })
}
