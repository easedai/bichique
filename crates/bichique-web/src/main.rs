mod health;
mod projects;
mod sessions;
mod state;

use std::env;

use topcoat::context::Cx;
use topcoat::router::{Slot, layout, module_router, page};
use topcoat::view::{View, view};
use tracing_subscriber::EnvFilter;

use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let state = AppState::from_env().await;
    let router = module_router!().with(state).build();
    let address = env::var("BICHIQUE_WEB_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!("bichique web listening on http://{address}");
    topcoat::serve(listener, router).await?;
    Ok(())
}

#[layout]
async fn root_layout(cx: &Cx, slot: Slot<'_>) -> topcoat::Result<impl View> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"bichique"</title>
                <style>
                    ":root{color-scheme:dark;--bg:#11151c;--panel:#18202b;--text:#e8edf4;--muted:#8f9bad;--line:#2a3544;--accent:#6ee7b7;--bad:#fb7185}"
                    "*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--text);font:16px/1.55 ui-sans-serif,system-ui,-apple-system,sans-serif}"
                    "header{border-bottom:1px solid var(--line);background:#0c1015}"
                    "nav{max-width:1100px;margin:0 auto;padding:16px 24px;display:flex;gap:20px;align-items:center}"
                    "nav strong{color:var(--accent);letter-spacing:.02em}nav a{color:var(--text);text-decoration:none}nav a:hover{color:var(--accent)}"
                    "main{max-width:1100px;margin:0 auto;padding:32px 24px 64px}"
                    "h1{font-size:28px;margin:0 0 4px}h2{font-size:18px;margin:0 0 8px}.muted{color:var(--muted)}"
                    ".page-heading{margin-bottom:24px}.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:16px}"
                    ".card{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:18px}"
                    ".notice{border:1px solid var(--line);border-radius:10px;padding:12px 14px;margin:16px 0;background:var(--panel)}"
                    ".notice.error{border-color:var(--bad);color:#fecdd3}.empty{border:1px dashed var(--line);border-radius:12px;padding:32px;text-align:center;color:var(--muted)}"
                    "table{width:100%;border-collapse:collapse;background:var(--panel);border:1px solid var(--line);border-radius:12px;overflow:hidden}"
                    "th,td{text-align:left;padding:12px 14px;border-bottom:1px solid var(--line)}th{color:var(--muted);font-weight:600}tr:last-child td{border-bottom:0}"
                    "code{font:14px ui-monospace,SFMono-Regular,Menlo,monospace;color:var(--accent)}a{color:var(--accent)}.meta{color:var(--muted);font-size:13px}"
                    ".status{border:1px solid var(--line);border-radius:999px;padding:2px 8px;font-size:13px}.hero{padding:32px 0}.hero h1{font-size:40px}.hero p{max-width:680px;color:var(--muted)}"
                </style>
            </head>
            <body>
                <header>
                    <nav>
                        <strong>"bichique"</strong>
                        <a href="/">"Home"</a>
                        <a href="/projects">"Projects"</a>
                        <a href="/sessions">"Sessions"</a>
                    </nav>
                </header>
                <main>(slot)</main>
            </body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> topcoat::Result<impl View> {
    let _ = cx;
    Ok(view! {
        <section class="hero">
            <h1>"AI coding harness for developer teams"</h1>
            <p>
                "bichique runs coding agents in isolated worktrees, streams typed events, "
                "and keeps humans in control of risky tool calls."
            </p>
            <p>
                <a href="/projects">"Browse projects"</a>
                " · "
                <a href="/sessions">"Inspect sessions"</a>
            </p>
        </section>
    })
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("BICHIQUE_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();
}
