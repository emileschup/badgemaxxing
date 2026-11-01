use std::{fs, path::PathBuf, sync::OnceLock};

use axum::{
    body::{to_bytes, Body},
    http::{header, Method, Request, StatusCode},
    response::Response,
    Router,
};
use tower::ServiceExt;

/// Tests run in parallel, so the fixture files are created exactly once; rewriting
/// them per test lets one test read a file while another has just truncated it.
fn static_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("badgemaxxing-test-{}", std::process::id()));
        fs::create_dir_all(dir.join("badges")).unwrap();
        fs::write(
            dir.join("index.html"),
            "<!doctype html><title>gallery</title>",
        )
        .unwrap();
        fs::write(dir.join("badges/license-mit.svg"), "<svg/>").unwrap();
        dir
    })
    .clone()
}

fn app() -> Router {
    badgemaxxing_server::app(static_dir())
}

async fn call(method: Method, uri: &str) -> Response {
    app()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn get(uri: &str) -> Response {
    call(Method::GET, uri).await
}

async fn text(res: Response) -> String {
    String::from_utf8(
        to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn header_of(res: &Response, name: header::HeaderName) -> &str {
    res.headers().get(name).unwrap().to_str().unwrap()
}

#[tokio::test]
async fn path_form_serves_cacheable_locked_down_svg() {
    let res = get("/badge/hello-world-ec4899.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"));
    assert!(header_of(&res, header::CACHE_CONTROL).contains("s-maxage"));
    assert!(header_of(&res, header::CONTENT_SECURITY_POLICY).contains("default-src 'none'"));
    assert_eq!(header_of(&res, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    assert_eq!(header_of(&res, header::ACCESS_CONTROL_ALLOW_ORIGIN), "*");
    let body = text(res).await;
    assert!(
        body.starts_with("<svg")
            && body.contains("hello")
            && body.contains("world")
            && body.contains("#ec4899")
    );
}

#[tokio::test]
async fn query_form_works_and_style_applies() {
    let res = get("/badge.svg?label=hello&message=world&color=ec4899&style=pill").await;
    assert_eq!(res.status(), StatusCode::OK);
    let body = text(res).await;
    assert!(body.contains("hello: world"));
    assert!(body.contains("height=\"22\""), "pill is 22px tall");
}

#[tokio::test]
async fn query_overrides_path() {
    let body = text(get("/badge/a-b-red.svg?message=override&color=blue").await).await;
    assert!(body.contains("a: override") && body.contains("#007ec6"));
}

#[tokio::test]
async fn percent_encoded_text_and_emoji() {
    let body =
        text(get("/badge/made_with-caf%C3%A9-e5534b.svg?emoji=%E2%9D%A4%EF%B8%8F").await).await;
    assert!(body.contains("made with") && body.contains("café") && body.contains("❤️"));
}

#[tokio::test]
async fn svg_extension_is_optional() {
    assert_eq!(get("/badge/a-b-red").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn errors_are_badges() {
    let res = get("/badge.svg?label=x").await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"));
    let body = text(res).await;
    assert!(body.starts_with("<svg") && body.contains("message required"));

    // %E0%A4 is not valid UTF-8
    let res = get("/badge/%E0%A4%A-red.svg").await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("bad url"));
}

#[tokio::test]
async fn wrong_methods_are_rejected() {
    assert_eq!(
        call(Method::POST, "/badge/a-b-red.svg").await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        call(Method::DELETE, "/badge.svg?message=x").await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
}

#[tokio::test]
async fn head_has_headers_but_no_body() {
    let res = call(Method::HEAD, "/badge/a-b-red.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"));
    assert!(text(res).await.is_empty());
}

#[tokio::test]
async fn abuse_is_neutralised() {
    let xss = text(
        get("/badge.svg?label=%3Cscript%3Ealert(1)%3C/script%3E&message=%22%3E%3Csvg%20onload=alert(1)%3E&color=%22%20onload=%22x").await,
    )
    .await;
    assert!(
        !xss.contains("<script") && !xss.contains("<svg onload") && !xss.contains("\" onload"),
        "{xss}"
    );
    assert_eq!(xss.matches("<svg").count(), 1);

    let huge = text(get(&format!("/badge.svg?message={}", "x".repeat(50_000))).await).await;
    assert!(huge.len() < 4_000, "response was {} bytes", huge.len());
}

#[tokio::test]
async fn static_files_and_index() {
    let res = get("/").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(text(res).await.contains("gallery"));

    let res = get("/badges/license-mit.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(header_of(&res, header::CONTENT_TYPE), "image/svg+xml");
    assert!(res.headers().contains_key(header::CACHE_CONTROL));
}

#[tokio::test]
async fn unknown_paths_404_and_traversal_is_blocked() {
    assert_eq!(get("/nope").await.status(), StatusCode::NOT_FOUND);
    assert_ne!(get("/../Cargo.toml").await.status(), StatusCode::OK);
    assert_ne!(get("/%2e%2e/Cargo.toml").await.status(), StatusCode::OK);
    assert_ne!(
        get("/badges/..%2f..%2fCargo.toml").await.status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn healthz() {
    let res = get("/healthz").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(text(res).await, "ok");
}

#[tokio::test]
async fn animated_badges() {
    let res = get("/badge/live-now-red.svg?anim=blink,shine,typing,pulse,gradient,bounce").await;
    assert_eq!(res.status(), StatusCode::OK);
    // inline <style> must be allowed by the CSP, or the animations wouldn't play
    assert!(header_of(&res, header::CONTENT_SECURITY_POLICY).contains("style-src 'unsafe-inline'"));
    let body = text(res).await;
    assert_eq!(body.matches("@keyframes").count(), 6, "{body}");
    assert!(body.contains("prefers-reduced-motion"));

    // unknown names are ignored: still a working (still) badge, not an error
    let res = get("/badge/a-b-red.svg?anim=nonsense").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(!text(res).await.contains("@keyframes"));
}

#[tokio::test]
async fn versioned_links() {
    // the version sits in the path; both forms draw the same badge as the unversioned link
    let v1 = text(get("/badge/v1/build-passing-green.svg").await).await;
    let latest = text(get("/badge/build-passing-green.svg").await).await;
    let query = text(get("/badge/v1.svg?label=build&message=passing&color=green").await).await;
    assert!(v1.contains("build: passing"));
    assert_eq!(v1, latest);
    assert_eq!(v1, query);
    // a message that only looks like a version is still a message
    let res = get("/badge/v1.2.3-blue.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(text(res).await.contains("v1.2.3"));
    assert_eq!(
        get("/badge/v1/a/b.svg").await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_logo_lives_at_its_own_address() {
    for path in [
        "/badgemaxxing.svg",
        "/badgemaxxing",
        "/badgemaxxing.svg?size=4",
    ] {
        let res = get(path).await;
        assert_eq!(res.status(), StatusCode::OK, "{path}");
        assert!(
            header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"),
            "{path}"
        );
        assert!(
            text(res).await.contains("aria-label=\"badgemaxxing\""),
            "{path}"
        );
    }
    // a badge link with the same words is just a badge, without the logo's effect
    let plain = text(get("/badge/v1/badge-maxxing-blue.svg?anim=shine").await).await;
    assert!(!plain.contains("@keyframes lx"));
}

#[tokio::test]
async fn the_level_badges_hide_behind_tokens() {
    for level in 1..=6 {
        let path = badgemaxxing_core::levels::badge_path(level).unwrap();
        for url in [format!("/{path}"), format!("/{path}?size=2")] {
            let res = get(&url).await;
            assert_eq!(res.status(), StatusCode::OK, "{url}");
            assert!(text(res).await.contains("badgemaxxer"), "{url}");
        }
    }
    // guessing the level number gets nothing
    for path in [
        "/badgemaxxer/1.svg",
        "/badgemaxxer/6.svg",
        "/badgemaxxer/6",
        "/badgemaxxer/x.svg",
    ] {
        assert_eq!(get(path).await.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn unique_badges_are_served_by_name() {
    for e in &badgemaxxing_core::unique::BADGES {
        let res = get(&format!("/unique/{}.svg?size=2", e.slug)).await;
        assert_eq!(res.status(), StatusCode::OK, "{}", e.slug);
        assert!(header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"));
        assert!(header_of(&res, header::CONTENT_SECURITY_POLICY).contains("default-src 'none'"));
        assert!(text(res).await.starts_with("<svg"), "{}", e.slug);
    }
    assert_eq!(
        get("/unique/nope.svg").await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn badges_are_compressed_for_browsers_that_ask() {
    let uri = "/badge/v1/vibes-immaculate-ec4899.svg?anim=fire,sparkle";
    for enc in ["br", "gzip"] {
        let res = app()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .header(header::ACCEPT_ENCODING, enc)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(header_of(&res, header::CONTENT_ENCODING), enc);
        assert!(header_of(&res, header::VARY).contains("accept-encoding"));
        // still the same locked-down SVG
        assert!(header_of(&res, header::CONTENT_TYPE).starts_with("image/svg+xml"));
        assert!(header_of(&res, header::CONTENT_SECURITY_POLICY).contains("default-src 'none'"));
    }
    // and plain for those that don't
    let res = get(uri).await;
    assert!(res.headers().get(header::CONTENT_ENCODING).is_none());
    assert!(text(res).await.starts_with("<svg"));
}

#[tokio::test]
async fn llms_txt_documents_the_url_format() {
    for path in ["/llms.txt", "/llms-full.txt"] {
        let res = get(path).await;
        assert_eq!(res.status(), StatusCode::OK, "{path}");
        assert!(header_of(&res, header::CONTENT_TYPE).starts_with("text/plain"));
        let body = text(res).await;
        assert!(body.starts_with("# badgemaxxing"));
        assert!(body.contains("https://badgemaxxing.com/badge/v1/"));
    }
}

#[tokio::test]
async fn public_url_goes_into_the_docs() {
    let res = badgemaxxing_server::app_with_url(static_dir(), "http://localhost:8787")
        .oneshot(Request::get("/llms.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(text(res).await.contains("http://localhost:8787/badge/v1/"));
}

#[tokio::test]
async fn json_form_describes_a_badge() {
    for uri in [
        "/badge/v1/build-passing-brightgreen.json?anim=fire",
        "/badge/v1.json?label=build&message=passing&color=brightgreen&anim=fire",
        "/badge.json?label=build&message=passing&color=brightgreen&anim=fire",
    ] {
        let res = get(uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert!(header_of(&res, header::CONTENT_TYPE).starts_with("application/json"));
        assert_eq!(header_of(&res, header::ACCESS_CONTROL_ALLOW_ORIGIN), "*");
        let body = text(res).await;
        assert!(
            body.contains(r#""url":"https://badgemaxxing.com/badge/v1/build-passing-brightgreen.svg?anim=fire""#),
            "{uri}: {body}"
        );
    }
}

#[tokio::test]
async fn json_form_errors_are_json() {
    let res = get("/badge/v1.json?label=x").await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(text(res).await, r#"{"error":"message required"}"#);
}
