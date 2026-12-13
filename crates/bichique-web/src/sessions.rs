use bichique_proto::ListSessionsRequest;
use topcoat::context::{Cx, context};
use topcoat::router::page;
use topcoat::view::{View, view};

use crate::state::AppState;

/// GET /sessions
#[page]
pub async fn sessions(cx: &Cx) -> topcoat::Result<impl View> {
    let state = context::<AppState>(cx);
    let (sessions, error) = match &state.control {
        Some(control) => match control
            .list_sessions(ListSessionsRequest {
                org_id: state.org_id,
                project_id: None,
                limit: Some(50),
            })
            .await
        {
            Ok(response) => (response.sessions, None),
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
                <h1>"Sessions"</h1>
                <p class="muted">"Agent sessions and their approval state."</p>
            </div>

            if let Some(error) = error {
                <div class="notice error">(error)</div>
            }

            if sessions.is_empty() {
                <div class="empty">
                    <p>"No sessions yet."</p>
                </div>
            } else {
                <table>
                    <thead>
                        <tr>
                            <th>"Session"</th>
                            <th>"Project"</th>
                            <th>"Status"</th>
                            <th>"Created"</th>
                        </tr>
                    </thead>
                    <tbody>
                        for session in sessions.iter() {
                            <tr>
                                <td><code>(session.id.to_string())</code></td>
                                <td><code>(session.project_id.to_string())</code></td>
                                <td><span class="status">(session.status.as_str())</span></td>
                                <td>(session.created_at.to_string())</td>
                            </tr>
                        }
                    </tbody>
                </table>
            }
        </section>
    })
}
