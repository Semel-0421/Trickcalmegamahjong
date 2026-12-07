//! Public Android `player-app` APK metadata and chunked/resumable download routes.

use crate::AppState;
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::State,
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use std::{
    io::SeekFrom,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt},
    sync::OwnedSemaphorePermit,
};

pub const MAX_CONCURRENT_DOWNLOADS: usize = 4;
pub const PUBLIC_APK_FILENAME: &str = "trickcal-mahjong.apk";
const MANIFEST_FILENAME: &str = "player-app.json";
const CHUNK_BYTES: usize = 64 * 1024;
const APK_CONTENT_TYPE: &str = "application/vnd.android.package-archive";

#[derive(Debug, Clone, Deserialize)]
struct Manifest {
    apk_file: Option<String>,
    version_code: Option<i64>,
    version_name: Option<String>,
    size_bytes: Option<u64>,
    sha256: Option<String>,
    built_at: Option<u64>,
    #[serde(default = "default_min_sdk")]
    min_sdk: i64,
    #[serde(default = "default_guest_only")]
    guest_only: bool,
}

fn default_min_sdk() -> i64 {
    26
}

fn default_guest_only() -> bool {
    false
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/download/meta.json", get(meta_json))
        .route("/download/trickcal-mahjong.apk", get(download_apk))
}

fn is_safe_apk_filename(name: &str) -> bool {
    !name.is_empty()
        && name.ends_with(".apk")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
}

async fn resolve_target(download_dir: &Path) -> Option<(PathBuf, Option<Manifest>)> {
    let manifest_path = download_dir.join(MANIFEST_FILENAME);
    match tokio::fs::read_to_string(&manifest_path).await {
        Ok(text) => {
            let parsed: Manifest = serde_json::from_str(&text).ok()?;
            let file_name = parsed.apk_file.as_deref().unwrap_or(PUBLIC_APK_FILENAME);
            if !is_safe_apk_filename(file_name) {
                return None;
            }
            Some((download_dir.join(file_name), Some(parsed)))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Some((download_dir.join(PUBLIC_APK_FILENAME), None))
        }
        Err(_) => None,
    }
}

fn unavailable_json() -> serde_json::Value {
    serde_json::json!({
        "available": false,
        "filename": PUBLIC_APK_FILENAME,
        "download_url": null,
        "version_code": null,
        "version_name": null,
        "size_bytes": null,
        "sha256": null,
        "built_at": null,
        "min_sdk": 26,
        "guest_only": false,
    })
}

async fn meta_json(State(state): State<AppState>) -> Response {
    let payload = match resolve_target(&state.config.download_dir).await {
        Some((apk_path, manifest)) => match tokio::fs::metadata(&apk_path).await {
            Ok(fs_meta) if fs_meta.is_file() && fs_meta.len() > 0 => {
                let actual_len = fs_meta.len();
                let trusted_sha = manifest
                    .as_ref()
                    .filter(|m| m.size_bytes == Some(actual_len))
                    .and_then(|m| m.sha256.clone())
                    .filter(|s| !s.is_empty());
                let (version_code, version_name, built_at, min_sdk, guest_only) = match manifest {
                    Some(m) => (
                        m.version_code,
                        m.version_name,
                        m.built_at,
                        m.min_sdk,
                        m.guest_only,
                    ),
                    None => (None, None, None, 26, true),
                };
                serde_json::json!({
                    "available": true,
                    "filename": PUBLIC_APK_FILENAME,
                    "download_url": "/download/trickcal-mahjong.apk",
                    "version_code": version_code,
                    "version_name": version_name,
                    "size_bytes": actual_len,
                    "sha256": trusted_sha,
                    "built_at": built_at,
                    "min_sdk": min_sdk,
                    "guest_only": guest_only,
                })
            }
            _ => unavailable_json(),
        },
        None => unavailable_json(),
    };
    ([(header::CACHE_CONTROL, "no-store")], Json(payload)).into_response()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeDecision {
    Full,
    Partial { start: u64, end_inclusive: u64 },
    Unsatisfiable,
}

fn decide_range(headers: &HeaderMap, total_len: u64, etag: Option<&str>) -> RangeDecision {
    let Some(raw_range) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) else {
        return RangeDecision::Full;
    };
    if let Some(if_range) = headers.get(header::IF_RANGE).and_then(|v| v.to_str().ok()) {
        let trimmed = if_range.trim();
        match etag {
            Some(tag) if trimmed == tag => {}
            _ => return RangeDecision::Full,
        }
    }
    let Some(spec) = raw_range.trim().strip_prefix("bytes=") else {
        return RangeDecision::Full;
    };
    // Multi-range requests fall back to a full 200 response per RFC 9110.
    if spec.contains(',') {
        return RangeDecision::Full;
    }
    let Some((start_s, end_s)) = spec.trim().split_once('-') else {
        return RangeDecision::Unsatisfiable;
    };
    let (start_s, end_s) = (start_s.trim(), end_s.trim());
    if start_s.is_empty() {
        let Ok(suffix) = end_s.parse::<u64>() else {
            return RangeDecision::Unsatisfiable;
        };
        if suffix == 0 {
            return RangeDecision::Unsatisfiable;
        }
        let start = total_len.saturating_sub(suffix);
        return RangeDecision::Partial {
            start,
            end_inclusive: total_len - 1,
        };
    }
    let Ok(start) = start_s.parse::<u64>() else {
        return RangeDecision::Unsatisfiable;
    };
    if start >= total_len {
        return RangeDecision::Unsatisfiable;
    }
    let end_inclusive = if end_s.is_empty() {
        total_len - 1
    } else {
        let Ok(parsed_end) = end_s.parse::<u64>() else {
            return RangeDecision::Unsatisfiable;
        };
        if parsed_end < start {
            return RangeDecision::Unsatisfiable;
        }
        parsed_end.min(total_len - 1)
    };
    RangeDecision::Partial {
        start,
        end_inclusive,
    }
}

async fn download_apk(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    let permit = if method == Method::HEAD {
        None
    } else {
        match Arc::clone(&state.download_semaphore).try_acquire_owned() {
            Ok(p) => Some(p),
            Err(_) => {
                return (
                    StatusCode::SERVICE_UNAVAILABLE,
                    [(header::RETRY_AFTER, "5")],
                    "download slots busy, retry shortly",
                )
                    .into_response();
            }
        }
    };

    let Some((apk_path, manifest)) = resolve_target(&state.config.download_dir).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(mut file) = File::open(&apk_path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(fs_meta) = file.metadata().await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !fs_meta.is_file() || fs_meta.len() == 0 {
        return StatusCode::NOT_FOUND.into_response();
    }
    let total_len = fs_meta.len();
    let etag = manifest
        .as_ref()
        .filter(|m| m.size_bytes == Some(total_len))
        .and_then(|m| m.sha256.as_deref())
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\""));

    let (status, send_len, content_range) = match decide_range(&headers, total_len, etag.as_deref())
    {
        RangeDecision::Full => (StatusCode::OK, total_len, None),
        RangeDecision::Partial {
            start,
            end_inclusive,
        } => {
            if method != Method::HEAD && file.seek(SeekFrom::Start(start)).await.is_err() {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            let slice_len = end_inclusive - start + 1;
            (
                StatusCode::PARTIAL_CONTENT,
                slice_len,
                Some(format!("bytes {start}-{end_inclusive}/{total_len}")),
            )
        }
        RangeDecision::Unsatisfiable => {
            let mut err_headers = HeaderMap::new();
            if let Ok(v) = HeaderValue::from_str(&format!("bytes */{total_len}")) {
                err_headers.insert(header::CONTENT_RANGE, v);
            }
            return (StatusCode::RANGE_NOT_SATISFIABLE, err_headers).into_response();
        }
    };

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(APK_CONTENT_TYPE),
    );
    resp_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"trickcal-mahjong.apk\""),
    );
    resp_headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    resp_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    resp_headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if let Ok(v) = HeaderValue::from_str(&send_len.to_string()) {
        resp_headers.insert(header::CONTENT_LENGTH, v);
    }
    if let Some(tag) = etag
        && let Ok(v) = HeaderValue::from_str(&tag)
    {
        resp_headers.insert(header::ETAG, v);
    }
    if let Some(cr) = content_range
        && let Ok(v) = HeaderValue::from_str(&cr)
    {
        resp_headers.insert(header::CONTENT_RANGE, v);
    }

    if method == Method::HEAD {
        return (status, resp_headers, Body::empty()).into_response();
    }

    let body = Body::from_stream(stream_file(file, send_len, permit));
    (status, resp_headers, body).into_response()
}

fn stream_file(
    file: File,
    remaining: u64,
    permit: Option<OwnedSemaphorePermit>,
) -> impl futures_util::Stream<Item = Result<Bytes, std::io::Error>> + Send {
    futures_util::stream::unfold(
        (file, remaining, permit),
        |(mut file, remaining, permit)| async move {
            if remaining == 0 {
                return None;
            }
            let to_read = (remaining.min(CHUNK_BYTES as u64)) as usize;
            let mut buf = vec![0u8; to_read];
            match file.read(&mut buf).await {
                Ok(0) => None,
                Ok(n) => {
                    buf.truncate(n);
                    let next_rem = remaining.saturating_sub(n as u64);
                    Some((Ok(Bytes::from(buf)), (file, next_rem, permit)))
                }
                Err(e) => Some((Err(e), (file, 0, permit))),
            }
        },
    )
}
