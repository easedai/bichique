CREATE TABLE "projects" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "team_id" UUID,
    "name" TEXT NOT NULL,
    "slug" TEXT NOT NULL,
    "repo_url" TEXT,
    "default_branch" TEXT,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_projects_by_org_id_and_slug" ON "projects" ("org_id", "slug");
CREATE INDEX "index_projects_by_org_id" ON "projects" ("org_id");
CREATE INDEX "index_projects_by_team_id" ON "projects" ("team_id");
CREATE TABLE "tasks" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "project_id" UUID NOT NULL,
    "title" TEXT NOT NULL,
    "description" TEXT,
    "status" TEXT NOT NULL,
    "created_by" UUID,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_tasks_by_org_id" ON "tasks" ("org_id");
CREATE INDEX "index_tasks_by_project_id" ON "tasks" ("project_id");
CREATE TABLE "teams" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "slug" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_teams_by_org_id_and_slug" ON "teams" ("org_id", "slug");
CREATE INDEX "index_teams_by_org_id" ON "teams" ("org_id");
CREATE TABLE "memory_entries" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "scope" TEXT NOT NULL,
    "team_id" UUID,
    "owner_user_id" UUID,
    "author_id" UUID NOT NULL,
    "content" TEXT NOT NULL,
    "acl" JSONB NOT NULL,
    "tags" TEXT[] NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_memory_entries_by_org_id" ON "memory_entries" ("org_id");
CREATE INDEX "index_memory_entries_by_team_id" ON "memory_entries" ("team_id");
CREATE INDEX "index_memory_entries_by_author_id" ON "memory_entries" ("author_id");
CREATE TABLE "sessions" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "project_id" UUID NOT NULL,
    "task_id" UUID,
    "runner_id" UUID,
    "status" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "started_at" TIMESTAMPTZ(6),
    "ended_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);
CREATE INDEX "index_sessions_by_org_id" ON "sessions" ("org_id");
CREATE INDEX "index_sessions_by_project_id" ON "sessions" ("project_id");
CREATE INDEX "index_sessions_by_task_id" ON "sessions" ("task_id");
CREATE TABLE "memberships" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "team_id" UUID,
    "user_id" UUID NOT NULL,
    "role" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_memberships_by_org_id" ON "memberships" ("org_id");
CREATE INDEX "index_memberships_by_team_id" ON "memberships" ("team_id");
CREATE INDEX "index_memberships_by_user_id" ON "memberships" ("user_id");
CREATE TABLE "users" (
    "id" UUID NOT NULL,
    "email" TEXT NOT NULL,
    "display_name" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_users_by_email" ON "users" ("email");
CREATE TABLE "audit_log" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "actor_id" UUID,
    "action" TEXT NOT NULL,
    "target_type" TEXT NOT NULL,
    "target_id" UUID,
    "metadata" JSONB NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_audit_log_by_org_id" ON "audit_log" ("org_id");
CREATE TABLE "orgs" (
    "id" UUID NOT NULL,
    "slug" TEXT NOT NULL,
    "name" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_orgs_by_slug" ON "orgs" ("slug");
CREATE TABLE "events" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "session_id" UUID NOT NULL,
    "seq" BIGINT NOT NULL,
    "kind" TEXT NOT NULL,
    "payload" JSONB NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_events_by_session_id_and_seq" ON "events" ("session_id", "seq");
CREATE INDEX "index_events_by_org_id" ON "events" ("org_id");
CREATE INDEX "index_events_by_session_id" ON "events" ("session_id");
CREATE TABLE "policies" (
    "id" UUID NOT NULL,
    "org_id" UUID NOT NULL,
    "name" TEXT NOT NULL,
    "tool_pattern" TEXT NOT NULL,
    "decision" TEXT NOT NULL,
    "priority" INTEGER NOT NULL,
    "description" TEXT,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_policies_by_org_id" ON "policies" ("org_id");

-- ---------------------------------------------------------------------------
-- bichique custom DDL: pgvector, row-level security, and demo seed data.
-- Toasty does not model PostgreSQL extension types or RLS policies, so these
-- statements are maintained by hand in the generated migration.
-- ---------------------------------------------------------------------------

CREATE EXTENSION IF NOT EXISTS vector;
ALTER TABLE "memory_entries" ADD COLUMN "embedding" vector(1536);
CREATE INDEX "index_memory_entries_embedding_hnsw"
    ON "memory_entries" USING hnsw ("embedding" vector_cosine_ops);

CREATE OR REPLACE FUNCTION app_current_org_id() RETURNS uuid
LANGUAGE sql STABLE AS $$
    SELECT nullif(current_setting('app.org_id', true), '')::uuid
$$;

-- Demo tenant. The web app falls back to this org when nothing is configured.
INSERT INTO "orgs" ("id", "slug", "name", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000001', 'demo', 'Demo Organization', now());
INSERT INTO "users" ("id", "email", "display_name", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000002', 'ada@example.com', 'Ada Lovelace', now());
INSERT INTO "teams" ("id", "org_id", "name", "slug", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000003', '00000000-0000-7000-8000-000000000001', 'Platform', 'platform', now());
INSERT INTO "memberships" ("id", "org_id", "team_id", "user_id", "role", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000009', '00000000-0000-7000-8000-000000000001', '00000000-0000-7000-8000-000000000003', '00000000-0000-7000-8000-000000000002', 'owner', now());
INSERT INTO "projects" ("id", "org_id", "team_id", "name", "slug", "repo_url", "default_branch", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000004', '00000000-0000-7000-8000-000000000001', '00000000-0000-7000-8000-000000000003', 'Bichique Core', 'bichique-core', 'https://github.com/preskater/bichique', 'main', now());
INSERT INTO "tasks" ("id", "org_id", "project_id", "title", "description", "status", "created_by", "created_at", "updated_at") VALUES
    ('00000000-0000-7000-8000-000000000005', '00000000-0000-7000-8000-000000000001', '00000000-0000-7000-8000-000000000004', 'Scaffold the agent protocol', 'Define typed events and control-plane messages.', 'in_progress', '00000000-0000-7000-8000-000000000002', now(), now());
INSERT INTO "sessions" ("id", "org_id", "project_id", "task_id", "runner_id", "status", "created_at", "started_at", "ended_at") VALUES
    ('00000000-0000-7000-8000-000000000006', '00000000-0000-7000-8000-000000000001', '00000000-0000-7000-8000-000000000004', '00000000-0000-7000-8000-000000000005', '00000000-0000-7000-8000-00000000000a', 'completed', now(), now(), now());
INSERT INTO "policies" ("id", "org_id", "name", "tool_pattern", "decision", "priority", "description", "created_at") VALUES
    ('00000000-0000-7000-8000-000000000008', '00000000-0000-7000-8000-000000000001', 'Ask before destructive git', 'Bash(git *)', 'ask', 100, 'Require confirmation for git commands.', now());
INSERT INTO "memory_entries" ("id", "org_id", "scope", "team_id", "owner_user_id", "author_id", "content", "acl", "tags", "created_at", "updated_at") VALUES
    ('00000000-0000-7000-8000-000000000007', '00000000-0000-7000-8000-000000000001', 'team', '00000000-0000-7000-8000-000000000003', NULL, '00000000-0000-7000-8000-000000000002', 'Run cargo fmt before every commit.', '{"visibility":"team","allow_users":[],"allow_teams":[]}'::jsonb, ARRAY['conventions'], now(), now());

ALTER TABLE "orgs" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "orgs" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "orgs"
    USING (id = app_current_org_id())
    WITH CHECK (id = app_current_org_id());

ALTER TABLE "teams" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "teams" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "teams"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "memberships" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "memberships" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "memberships"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "projects" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "projects" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "projects"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "tasks" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "tasks" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "tasks"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "sessions" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "sessions" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "sessions"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "events" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "events" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "events"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "memory_entries" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "memory_entries" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "memory_entries"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "policies" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "policies" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "policies"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

ALTER TABLE "audit_log" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "audit_log" FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON "audit_log"
    USING (org_id = app_current_org_id())
    WITH CHECK (org_id = app_current_org_id());

