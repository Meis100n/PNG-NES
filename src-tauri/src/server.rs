use crate::core::Core;
use crate::pack::mime_for;
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::Router;
use futures_util::stream::{self, Stream, StreamExt};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_stream::wrappers::BroadcastStream;

const HTML: &str = include_str!("../../overlay/index.html");
const CSS: &str = include_str!("../../overlay/overlay.css");
const JS: &str = include_str!("../../overlay/overlay.js");
const STARTING_SVG: &str = include_str!("../../overlay/assets/starting.svg");
const BRB_SVG: &str = include_str!("../../overlay/assets/brb.svg");
const ENDING_SVG: &str = include_str!("../../overlay/assets/ending.svg");

pub async fn serve(core: Arc<Core>) {
    let app = Router::new()
        .route("/", get(root))
        .route("/overlay", get(overlay))
        .route("/overlay.css", get(css))
        .route("/overlay.js", get(js))
        .route("/events", get(events))
        .route("/voice", get(voice))
        .route("/pack/{*path}", get(pack_file))
        .route("/assets/starting.svg", get(starting_svg))
        .route("/assets/brb.svg", get(brb_svg))
        .route("/assets/ending.svg", get(ending_svg))
        .route("/health", get(health))
        .with_state(core.clone());

    for port in 17890u16..17900 {
        match TcpListener::bind(("127.0.0.1", port)).await {
            Ok(listener) => {
                core.set_port(port);
                core.set_server_error(None);
                core.publish_state();
                eprintln!("[png-nes] overlay server on http://127.0.0.1:{port}");
                if let Err(err) = axum::serve(listener, app.clone()).await {
                    core.set_server_error(Some(err.to_string()));
                }
                return;
            }
            Err(err) => {
                eprintln!("[png-nes] port {port} unavailable: {err}");
            }
        }
    }
    core.set_server_error(Some("не удалось занять порт 17890–17899".to_string()));
}

async fn root() -> Redirect {
    Redirect::temporary("/overlay?scene=live")
}

async fn overlay(State(core): State<Arc<Core>>) -> Response {
    let state = core.state_json().replace("</", "<\\/");
    let html = HTML.replace(
        "<!--STATE-->",
        &format!("<script>window.__INITIAL_STATE__={state};</script>"),
    );
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        html,
    )
        .into_response()
}

async fn css() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        CSS,
    )
        .into_response()
}

async fn js() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        JS,
    )
        .into_response()
}

async fn health() -> &'static str {
    "ok"
}

fn themed_svg(svg: &'static str, core: &Core) -> String {
    let accent = core.settings_snapshot().overlay.accent;
    svg.replace("#3dd6c4", &accent)
}

fn svg_response(body: String) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

async fn starting_svg(State(core): State<Arc<Core>>) -> Response {
    svg_response(themed_svg(STARTING_SVG, &core))
}

async fn brb_svg(State(core): State<Arc<Core>>) -> Response {
    svg_response(themed_svg(BRB_SVG, &core))
}

async fn ending_svg(State(core): State<Arc<Core>>) -> Response {
    svg_response(themed_svg(ENDING_SVG, &core))
}

async fn events(
    State(core): State<Arc<Core>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let initial = core.state_json();
    let receiver = core.subscribe_state();
    let live = BroadcastStream::new(receiver).filter_map(|item| async move {
        match item {
            Ok(json) => Some(Ok(Event::default().data(json.as_str()))),
            Err(_) => None,
        }
    });
    let stream = stream::once(async move { Ok(Event::default().data(initial)) }).chain(live);
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn voice(
    State(core): State<Arc<Core>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let initial = core.voice_json();
    let receiver = core.subscribe_voice();
    let live = BroadcastStream::new(receiver).filter_map(|item| async move {
        match item {
            Ok(json) => Some(Ok(Event::default().data(json.as_str()))),
            Err(_) => None,
        }
    });
    let stream = stream::once(async move { Ok(Event::default().data(initial)) }).chain(live);
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn pack_file(State(core): State<Arc<Core>>, Path(path): Path<String>) -> Response {
    let Some(info) = core.pack_snapshot() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let relative = path.trim_start_matches('/');
    if relative.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let candidate = info.dir.join(relative);
    let Ok(canonical) = candidate.canonicalize() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !canonical.starts_with(&info.dir) || !canonical.is_file() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(bytes) = std::fs::read(&canonical) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, mime_for(&canonical)),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
        .into_response()
}
