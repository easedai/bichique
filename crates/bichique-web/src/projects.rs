use topcoat::context::{Cx, context};
use topcoat::router::page;
use topcoat::view::{View, view};

use crate::state::AppState;

/// GET /projects
#[page]
pub async fn projects(cx: &Cx) -> topcoat::Result<impl View> {
    let state = context::<AppState>(cx);
    let (projects, error) = match &state.control {
        Some(control) => match control.list_projects(state.org_id).await {
            Ok(projects) => (projects, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        },
        None => (
            Vec::new(),
            Some(
                "No database configured. Run docker compose up and set BICHIQUE_DATABASE_URL."
                    .to_string(),
            ),
        ),
    };

    Ok(view! {
        <section class="page">
            <div class="page-heading">
                <h1>"Projects"</h1>
                <p class="muted">"Work managed by this organization."</p>
            </div>

            if let Some(error) = error {
                <div class="notice error">(error)</div>
            }

            if projects.is_empty() {
                <div class="empty">
                    <p>"No projects yet."</p>
                </div>
            } else {
                <div class="grid">
                    for project in projects.iter() {
                        <article class="card">
                            <h2>(project.name.as_str())</h2>
                            <p class="muted"><code>(project.slug.as_str())</code></p>
                            if let Some(repo_url) = project.repo_url.as_deref() {
                                <p><a href=(repo_url)>(repo_url)</a></p>
                            }
                            <p class="meta">"Created " (project.created_at.to_string())</p>
                        </article>
                    }
                </div>
            }
        </section>
    })
}
