use std::cmp::Reverse;

use bichique_proto as proto;
use jiff::Timestamp;
use serde_json::json;

use crate::db::ControlPlane;
use crate::error::Result;
use crate::mapping;
use crate::models;

impl ControlPlane {
    pub async fn list_projects(&self, org_id: proto::OrgId) -> Result<Vec<proto::Project>> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, org_id).await?;
        let rows = models::Project::filter_by_org_id(org_id.into_uuid())
            .exec(&mut tx)
            .await?;
        tx.commit().await?;

        let mut projects: Vec<proto::Project> = rows.into_iter().map(mapping::project).collect();
        projects.sort_by_key(|project| Reverse(project.created_at));
        Ok(projects)
    }

    pub async fn list_teams(&self, org_id: proto::OrgId) -> Result<Vec<proto::Team>> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, org_id).await?;
        let rows = models::Team::filter_by_org_id(org_id.into_uuid())
            .exec(&mut tx)
            .await?;
        tx.commit().await?;
        Ok(rows.into_iter().map(mapping::team).collect())
    }

    pub async fn list_policies(&self, org_id: proto::OrgId) -> Result<Vec<proto::PolicyRule>> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, org_id).await?;
        let rows = models::Policy::filter_by_org_id(org_id.into_uuid())
            .exec(&mut tx)
            .await?;
        tx.commit().await?;

        let mut rules = rows
            .into_iter()
            .map(mapping::policy)
            .collect::<Result<Vec<_>>>()?;
        rules.sort_by_key(|rule| Reverse(rule.priority));
        Ok(rules)
    }

    pub async fn create_project(
        &self,
        request: proto::CreateProjectRequest,
    ) -> Result<proto::CreateProjectResponse> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, request.org_id).await?;

        let project = toasty::create!(models::Project {
            org_id: request.org_id.into_uuid(),
            team_id: request.team_id.map(proto::TeamId::into_uuid),
            name: request.name,
            slug: request.slug,
            repo_url: request.repo_url,
            default_branch: request.default_branch,
        })
        .exec(&mut tx)
        .await?;

        tx.commit().await?;
        Ok(proto::CreateProjectResponse {
            project: mapping::project(project),
        })
    }

    pub async fn create_task(
        &self,
        request: proto::CreateTaskRequest,
    ) -> Result<proto::CreateTaskResponse> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, request.org_id).await?;

        let task = toasty::create!(models::Task {
            org_id: request.org_id.into_uuid(),
            project_id: request.project_id.into_uuid(),
            title: request.title,
            description: request.description,
            status: proto::TaskStatus::Todo.as_str().to_string(),
            created_by: request.created_by.map(proto::UserId::into_uuid),
        })
        .exec(&mut tx)
        .await?;

        tx.commit().await?;
        Ok(proto::CreateTaskResponse {
            task: mapping::task(task)?,
        })
    }

    pub async fn list_sessions(
        &self,
        request: proto::ListSessionsRequest,
    ) -> Result<proto::ListSessionsResponse> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, request.org_id).await?;
        let rows = models::Session::filter_by_org_id(request.org_id.into_uuid())
            .exec(&mut tx)
            .await?;
        tx.commit().await?;

        let project_filter = request.project_id.map(proto::ProjectId::into_uuid);
        let limit = request
            .limit
            .and_then(|limit| usize::try_from(limit).ok())
            .unwrap_or(50);

        let mut sessions: Vec<proto::SessionSummary> = rows
            .into_iter()
            .filter(|session| {
                project_filter.is_none_or(|project_id| session.project_id == project_id)
            })
            .map(mapping::session)
            .collect::<Result<_>>()?;
        sessions.sort_by_key(|session| Reverse(session.created_at));
        sessions.truncate(limit);
        Ok(proto::ListSessionsResponse { sessions })
    }

    /// Persist an approval resolution as the next event in the session stream.
    /// Delivery to a live runner is a later task; this establishes the durable
    /// control-plane side of the handshake.
    pub async fn resolve_approval(
        &self,
        request: proto::ResolveApprovalRequest,
    ) -> Result<proto::ResolveApprovalResponse> {
        let mut db = self.db.clone();
        let mut tx = db.transaction().await?;
        Self::scope_to_org(&mut tx, request.org_id).await?;

        let events = models::EventRecord::filter_by_session_id(request.session_id.into_uuid())
            .exec(&mut tx)
            .await?;
        let seq = events.iter().map(|event| event.seq).max().unwrap_or(0) + 1;

        toasty::create!(models::EventRecord {
            org_id: request.org_id.into_uuid(),
            session_id: request.session_id.into_uuid(),
            seq,
            kind: "approval_resolved".to_string(),
            payload: json!({
                "approval_id": request.approval_id.to_string(),
                "decision": request.decision.as_str(),
            }),
        })
        .exec(&mut tx)
        .await?;

        tx.commit().await?;
        Ok(proto::ResolveApprovalResponse {
            approval_id: request.approval_id,
            decision: request.decision,
            resolved_at: Timestamp::now(),
        })
    }
}
