//! The axum application.
//!
//! The server does the one thing a browser can't do for a README: turn a badge
//! URL into an SVG. Everything else (the gallery, search, the builder, previews,
//! link building) runs in the visitor's browser as WebAssembly, so the server
//! only has to hand out those static files.

use std::{path::PathBuf, sync::Arc};

use axum::{
    extract::Path,
    http::{
        header::{
            HeaderValue, ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_SECURITY_POLICY,
            CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
        },
        StatusCode, Uri,
    },
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use badgemaxxing_core::{
    ai,
    logo::render_logo,
    render,
    render::{parse_factor, SIZE_RANGE},
    trophies::render_secret,
    unique,
    uri::{parse_request, Parsed},
    BadgeOpts,
};
use tower_http::{
    compression::{CompressionLayer, CompressionLevel},
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
};

/// An SVG served on its own can never run script or load anything.
const CSP: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";
/// Badges are pure functions of their URL, so they cache hard.
const CACHE_OK: &str = "public, max-age=3600, s-maxage=86400, stale-while-revalidate=604800";
const CACHE_ERR: &str = "public, max-age=60";
/// The logo can change with the site, so it isn't cached as hard as a badge.
const CACHE_LOGO: &str = "public, max-age=3600";

fn svg(body: String, status: StatusCode, cache: &'static str) -> Response {
    (
        status,
        [
            (CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (CACHE_CONTROL, cache),
            (ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (CONTENT_SECURITY_POLICY, CSP),
        ],
        body,
    )
        .into_response()
}

/// Errors are badges too, so a typo gives a readable red badge, not a broken image.
fn error_badge(message: &str) -> Response {
    let body = render(&BadgeOpts {
        label: Some("badge".into()),
        message: Some(message.into()),
        color: Some("critical".into()),
        ..Default::default()
    });
    svg(body, StatusCode::BAD_REQUEST, CACHE_ERR)
}

/// Where links in `/llms.txt` and the JSON form point when `PUBLIC_URL` isn't set.
pub const DEFAULT_PUBLIC_URL: &str = "https://badgemaxxing.com/";

/// Same headers as a badge, as JSON: a pure function of the URL, readable from anywhere.
fn json(body: String, status: StatusCode, cache: &'static str) -> Response {
    (
        status,
        [
            (CONTENT_TYPE, "application/json; charset=utf-8"),
            (CACHE_CONTROL, cache),
            (ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (CONTENT_SECURITY_POLICY, CSP),
        ],
        body,
    )
        .into_response()
}

fn text(body: String) -> Response {
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CACHE_CONTROL, CACHE_LOGO),
            (ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
        ],
        body,
    )
        .into_response()
}

/// `GET /badge/....json`: what a badge link means, for AI agents (see `core::ai`).
/// The same link as the badge with `.json` in place of `.svg`.
fn badge_json(base: &str, path: &str, query: Option<&str>) -> Response {
    let svg_path = format!("{}.svg", &path[..path.len() - ".json".len()]);
    match parse_request(&svg_path, query) {
        Parsed::NotBadge => StatusCode::NOT_FOUND.into_response(),
        Parsed::BadUrl => json(
            ai::error_json("bad url"),
            StatusCode::BAD_REQUEST,
            CACHE_ERR,
        ),
        Parsed::Badge(opts) => {
            if opts.message.as_deref().is_none_or(|m| m.trim().is_empty()) {
                return json(
                    ai::error_json("message required"),
                    StatusCode::BAD_REQUEST,
                    CACHE_ERR,
                );
            }
            json(ai::describe_json(base, &opts), StatusCode::OK, CACHE_OK)
        }
    }
}

/// `GET /badge/<label>-<message>-<color>.svg` and `GET /badge.svg?...`
/// (and the `.json` form of either, see [`badge_json`])
async fn badge(base: Arc<str>, uri: Uri) -> Response {
    if uri.path().ends_with(".json") {
        return badge_json(&base, uri.path(), uri.query());
    }
    match parse_request(uri.path(), uri.query()) {
        Parsed::NotBadge => StatusCode::NOT_FOUND.into_response(),
        Parsed::BadUrl => error_badge("bad url"),
        Parsed::Badge(opts) => {
            if opts.message.as_deref().is_none_or(|m| m.trim().is_empty()) {
                return error_badge("message required");
            }
            svg(render(&opts), StatusCode::OK, CACHE_OK)
        }
    }
}

/// `GET /badgemaxxing.svg` (or `/badgemaxxing`): the logo, with its one-of-a-kind effect.
/// Only `?size=` is read; it isn't a badge link and isn't versioned, so it caches for less.
async fn logo(uri: Uri) -> Response {
    svg(render_logo(size_param(&uri)), StatusCode::OK, CACHE_LOGO)
}

/// `?size=` for the logo and the trophy; it's a plain number, so there's nothing to decode.
fn size_param(uri: &Uri) -> Option<u16> {
    uri.query().and_then(|q| {
        q.split('&')
            .find_map(|pair| pair.strip_prefix("size="))
            .and_then(|v| parse_factor(v, SIZE_RANGE))
    })
}

/// `GET /badgemaxxer/<token>.svg`: a secret badge (a README check level or an
/// achievement trophy), behind its token. Only `?size=` is read.
async fn level(Path(token): Path<String>, uri: Uri) -> Response {
    match render_secret(&token, size_param(&uri)) {
        Some(body) => svg(body, StatusCode::OK, CACHE_LOGO),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// `GET /unique/<name>.svg`: a unique badge from the gallery, drawn by hand. Only `?size=` is read.
async fn unique_badge(Path(name): Path<String>, uri: Uri) -> Response {
    match unique::render(&name, size_param(&uri)) {
        Some(body) => svg(body, StatusCode::OK, CACHE_LOGO),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn healthz() -> &'static str {
    "ok"
}

/// Build the router. `static_dir` is the folder produced by `cargo xtask web`.
pub fn app(static_dir: impl Into<PathBuf>) -> Router {
    app_with_url(static_dir, DEFAULT_PUBLIC_URL)
}

/// [`app`], with the site's public URL (`https://…/`) that the AI docs and the JSON
/// form write into links. It comes from config, never from the request's `Host`, since
/// these responses are cached by shared caches.
pub fn app_with_url(static_dir: impl Into<PathBuf>, public_url: &str) -> Router {
    let base: Arc<str> = if public_url.ends_with('/') {
        public_url.into()
    } else {
        format!("{public_url}/").into()
    };
    // made once: they only change with the binary
    let doc = |body: String| {
        let body: Arc<str> = body.into();
        move || {
            let body = body.clone();
            async move { text(body.to_string()) }
        }
    };
    let badge = {
        let base = base.clone();
        move |uri: Uri| badge(base.clone(), uri)
    };
    // the page's files come compressed from the build (`.br`, `.gz`), so they're sent as is
    let files = ServeDir::new(static_dir.into())
        .append_index_html_on_directories(true)
        .precompressed_br()
        .precompressed_gzip();
    Router::new()
        .route("/healthz", get(healthz))
        // for AI agents; nothing on the page links here except a <link rel> in <head>
        .route("/llms.txt", get(doc(ai::llms_txt(&base))))
        .route("/llms-full.txt", get(doc(ai::llms_full_txt(&base))))
        .route("/badge.svg", get(badge.clone()))
        .route("/badge.json", get(badge.clone()))
        .route("/badgemaxxing.svg", get(logo))
        .route("/badgemaxxing", get(logo))
        .route("/badgemaxxer/{level}", get(level))
        .route("/unique/{name}", get(unique_badge))
        .route("/badge/{segment}", get(badge.clone()))
        // `/badge/v1/<segment>`: `parse_request` reads the version (and rejects anything else)
        .route("/badge/{version}/{segment}", get(badge))
        .fallback_service(files)
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=300"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        // badges are compressed as they're made (a light level: they're small, and many);
        // anything already compressed is left alone
        .layer(CompressionLayer::new().quality(CompressionLevel::Precise(4)))
}
