use bichique_memory::{
    InMemoryStore, MemoryFilter, MemoryPrincipal, MemoryStore, WriteMemoryRequest,
};
use bichique_proto::{AclVisibility, MemoryAcl, MemoryScope, OrgId, TeamId, UserId};

fn acl(visibility: AclVisibility) -> MemoryAcl {
    MemoryAcl {
        visibility,
        allow_users: Vec::new(),
        allow_teams: Vec::new(),
    }
}

fn request(org_id: OrgId, scope: MemoryScope, acl: MemoryAcl, content: &str) -> WriteMemoryRequest {
    WriteMemoryRequest {
        org_id,
        scope,
        acl,
        content: content.to_string(),
        tags: vec!["test".to_string()],
    }
}

#[tokio::test]
async fn personal_memory_is_private_to_its_owner() {
    let store = InMemoryStore::new();
    let org = OrgId::new();
    let owner = UserId::new();
    let other = UserId::new();
    let owner_principal = MemoryPrincipal::new(owner, org);
    let other_principal = MemoryPrincipal::new(other, org);

    let entry = store
        .write(
            &owner_principal,
            request(
                org,
                MemoryScope::Personal { owner },
                acl(AclVisibility::Private),
                "secret",
            ),
        )
        .await
        .unwrap();

    assert!(
        store
            .read(&owner_principal, entry.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .read(&other_principal, entry.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn team_memory_is_visible_to_members_only() {
    let store = InMemoryStore::new();
    let org = OrgId::new();
    let team = TeamId::new();
    let member = UserId::new();
    let outsider = UserId::new();
    let member_principal = MemoryPrincipal::new(member, org).with_teams([team]);
    let outsider_principal = MemoryPrincipal::new(outsider, org);

    let entry = store
        .write(
            &member_principal,
            request(
                org,
                MemoryScope::Team { team_id: team },
                acl(AclVisibility::Team),
                "team notes",
            ),
        )
        .await
        .unwrap();

    assert!(
        store
            .read(&member_principal, entry.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .read(&outsider_principal, entry.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn acl_grants_and_org_visibility_work() {
    let store = InMemoryStore::new();
    let org = OrgId::new();
    let owner = UserId::new();
    let allowed = UserId::new();
    let org_member = UserId::new();
    let owner_principal = MemoryPrincipal::new(owner, org);
    let allowed_principal = MemoryPrincipal::new(allowed, org);
    let org_member_principal = MemoryPrincipal::new(org_member, org);

    let mut granted = acl(AclVisibility::Private);
    granted.allow_users.push(allowed);
    let entry = store
        .write(
            &owner_principal,
            request(
                org,
                MemoryScope::Personal { owner },
                granted,
                "shared with one person",
            ),
        )
        .await
        .unwrap();
    assert!(
        store
            .read(&allowed_principal, entry.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .read(&org_member_principal, entry.id)
            .await
            .unwrap()
            .is_none()
    );

    let entry = store
        .write(
            &owner_principal,
            request(
                org,
                MemoryScope::Personal { owner },
                acl(AclVisibility::Org),
                "shared with the org",
            ),
        )
        .await
        .unwrap();
    assert!(
        store
            .read(&org_member_principal, entry.id)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn cross_org_access_is_hidden() {
    let store = InMemoryStore::new();
    let org = OrgId::new();
    let other_org = OrgId::new();
    let owner = UserId::new();
    let owner_principal = MemoryPrincipal::new(owner, org);
    let other_principal = MemoryPrincipal::new(UserId::new(), other_org);

    let entry = store
        .write(
            &owner_principal,
            request(
                org,
                MemoryScope::Personal { owner },
                acl(AclVisibility::Org),
                "org secret",
            ),
        )
        .await
        .unwrap();

    assert!(
        store
            .read(&other_principal, entry.id)
            .await
            .unwrap()
            .is_none()
    );
    let entries = store
        .query(&other_principal, MemoryFilter::default())
        .await
        .unwrap();
    assert_eq!(entries.len(), 0);
}

#[tokio::test]
async fn writes_are_checked_against_scope() {
    let store = InMemoryStore::new();
    let org = OrgId::new();
    let owner = UserId::new();
    let intruder = UserId::new();
    let intruder_principal = MemoryPrincipal::new(intruder, org);

    let error = store
        .write(
            &intruder_principal,
            request(
                org,
                MemoryScope::Personal { owner },
                acl(AclVisibility::Private),
                "not mine",
            ),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("personal memory"));
}
