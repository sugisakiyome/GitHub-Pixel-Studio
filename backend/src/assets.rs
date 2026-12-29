//! Serve the compile-time frontend bundle from the standalone executable.

use axum::{
    Router,
    body::Bytes,
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

pub fn router() -> Router {
    Router::new()
        .route("/", get(asset))
        .route("/{*path}", get(asset))
}

async fn asset(uri: Uri, headers: axum::http::HeaderMap) -> Response {
    asset_response(uri.path(), accepts_gzip(&headers))
}

fn accepts_gzip(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(',').any(|part| part.trim().starts_with("gzip")))
}

fn decoded(bytes: &[u8], gzipped: bool) -> Vec<u8> {
    if !gzipped {
        return bytes.to_vec();
    }
    let mut decoder = flate2::read::GzDecoder::new(bytes);
    let mut decoded = Vec::new();
    std::io::Read::read_to_end(&mut decoder, &mut decoded).unwrap_or_default();
    decoded
}

fn asset_response(path: &str, gzip: bool) -> Response {
    let name = if path == "/" {
        "index.html"
    } else {
        path.strip_prefix('/').unwrap_or(path)
    };
    let Some((_, bytes, gzipped)) = ASSETS.iter().find(|(asset_name, _, _)| *asset_name == name)
    else {
        return (StatusCode::NOT_FOUND, "Asset not found").into_response();
    };
    let cache = if fingerprinted(name) {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    if gzip && *gzipped {
        (
            [
                (header::CONTENT_TYPE, mime_type(name)),
                (header::CACHE_CONTROL, cache),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (header::CONTENT_ENCODING, "gzip"),
                (header::VARY, "Accept-Encoding"),
            ],
            Bytes::from_static(bytes),
        )
            .into_response()
    } else {
        let body = decoded(bytes, *gzipped);
        (
            [
                (header::CONTENT_TYPE, mime_type(name)),
                (header::CACHE_CONTROL, cache),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            body,
        )
            .into_response()
    }
}

fn mime_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("json" | "map") => "application/json",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn fingerprinted(name: &str) -> bool {
    let Some((stem, _)) = name.rsplit_once('.') else {
        return false;
    };
    let Some((_, hash)) = stem.trim_end_matches("_bg").rsplit_once('-') else {
        return false;
    };
    hash.len() >= 8 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn serves_index_and_all_embedded_assets_with_correct_bytes() {
        let response = asset_response("/", false);
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-cache");
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert!(
            std::str::from_utf8(&body)
                .unwrap()
                .contains("GitHub Pixel Studio")
        );

        for (name, expected, gzipped) in ASSETS {
            let response = asset_response(&format!("/{name}"), false);
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[header::CONTENT_TYPE], mime_type(name));
            assert_eq!(
                response.headers()[header::X_CONTENT_TYPE_OPTIONS],
                "nosniff"
            );
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            assert_eq!(body.as_ref(), decoded(expected, *gzipped));
        }
    }

    #[test]
    fn correct_mime_and_cache_policy_for_trunk_output() {
        assert_eq!(mime_type("studio-bg.wasm"), "application/wasm");
        assert_eq!(mime_type("studio.js"), "text/javascript; charset=utf-8");
        assert_eq!(mime_type("style.css"), "text/css; charset=utf-8");
        assert_eq!(mime_type("logo-mark.svg"), "image/svg+xml");
        assert!(fingerprinted("studio-12345678.js"));
        assert!(fingerprinted("studio-12345678_bg.wasm"));
        assert!(!fingerprinted("index.html"));
        assert!(!fingerprinted("logo-mark.svg"));
        for (name, _, _) in ASSETS.iter().filter(|(name, _, _)| fingerprinted(name)) {
            assert_eq!(
                asset_response(&format!("/{name}"), false).headers()[header::CACHE_CONTROL],
                "public, max-age=31536000, immutable"
            );
        }
    }

    #[test]
    fn unknown_and_nested_paths_return_not_found() {
        for path in [
            "/missing.js",
            "/api/missing",
            "/../index.html",
            "/%2e%2e/index.html",
            "/assets/index.html",
            "/.trunk-lock",
        ] {
            assert_eq!(asset_response(path, false).status(), StatusCode::NOT_FOUND);
        }
    }
}
