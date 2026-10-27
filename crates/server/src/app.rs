//! The axum application.
//!
//! The server does the one thing a browser can't do for a README: turn a badge
//! URL into an SVG. Everything else (the gallery, search, the builder, previews,
//! link building) runs in the visitor's browser as WebAssembly, so the server
//! only has to hand out those static files.

use std::path::PathBuf;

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

/// `GET /badge/<label>-<message>-<color>.svg` and `GET /badge.svg?...`
async fn badge(uri: Uri) -> Response {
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
    // the page's files come compressed from the build (`.br`, `.gz`), so they're sent as is
    let files = ServeDir::new(static_dir.into())
        .append_index_html_on_directories(true)
        .precompressed_br()
        .precompressed_gzip();
    Router::new()
        .route("/healthz", get(healthz))
        .route("/badge.svg", get(badge))
        .route("/badgemaxxing.svg", get(logo))
        .route("/badgemaxxing", get(logo))
        .route("/badgemaxxer/{level}", get(level))
        .route("/unique/{name}", get(unique_badge))
        .route("/badge/{segment}", get(badge))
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
