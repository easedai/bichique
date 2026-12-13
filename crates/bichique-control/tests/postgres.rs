use bichique_control::{ControlPlane, demo_org_id};
use bichique_proto::{ListSessionsRequest, OrgId};

#[tokio::test]
#[ignore = "requires BICHIQUE_TEST_DATABASE_URL and a Postgres database with pgvector"]
async fn migrations_apply_and_rls_scopes_rows_by_org() {
    let url = std::env::var("BICHIQUE_TEST_DATABASE_URL")
        .expect("set BICHIQUE_TEST_DATABASE_URL to an empty Postgres database");
    let control = ControlPlane::connect_and_migrate(&url)
        .await
        .expect("migrations apply");

    let demo_projects = control
        .list_projects(demo_org_id())
        .await
        .expect("list demo projects");
    assert!(
        !demo_projects.is_empty(),
        "the initial migration should seed a demo project"
    );

    let other_org = OrgId::new();
    let other_projects = control
        .list_projects(other_org)
        .await
        .expect("list projects for another org");
    assert!(
        other_projects.is_empty(),
        "RLS must hide rows from other orgs"
    );

    let sessions = control
        .list_sessions(ListSessionsRequest {
            org_id: demo_org_id(),
            project_id: None,
            limit: Some(10),
        })
        .await
        .expect("list demo sessions");
    assert_ne!(sessions.sessions.len(), 0);
}
