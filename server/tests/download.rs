use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use server::{
    AppState, app,
    config::Config,
    download::{MAX_CONCURRENT_DOWNLOADS, PUBLIC_APK_FILENAME},
};
use std::path::Path;
use tower::ServiceExt;

fn test_app(download_dir: &Path) -> axum::Router {
    let config = Config {
        download_dir: download_dir.to_path_buf(),
        ..Default::default()
    };
    app(AppState::new(config))
}

#[tokio::test]
async fn missing_apk_returns_unavailable_meta_and_404_binary() {
    let tmp = tempfile::tempdir().unwrap();
    let router = test_app(tmp.path());

    let meta_res = router
        .clone()
        .oneshot(
            Request::get("/download/meta.json")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(meta_res.status(), StatusCode::OK);
    assert_eq!(meta_res.headers()[header::CACHE_CONTROL], "no-store");
    let meta_bytes = meta_res.into_body().collect().await.unwrap().to_bytes();
    let meta: serde_json::Value = serde_json::from_slice(&meta_bytes).unwrap();
    assert_eq!(meta["available"], false);
    assert_eq!(meta["filename"], PUBLIC_APK_FILENAME);
    assert!(meta["download_url"].is_null());
    assert!(meta["version_code"].is_null());
    assert_eq!(meta["min_sdk"], 26);
    assert_eq!(meta["guest_only"], false);

    let apk_res = router
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(apk_res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn serves_versioned_apk_with_headers_head_and_range_resume() {
    let tmp = tempfile::tempdir().unwrap();
    let payload: Vec<u8> = (0..150_000u32).map(|i| (i % 251) as u8).collect();
    let apk_name = "trickcal-mahjong-v6-1a808323.apk";
    let sha = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";
    std::fs::write(tmp.path().join(apk_name), &payload).unwrap();
    std::fs::write(
        tmp.path().join("player-app.json"),
        serde_json::json!({
            "apk_file": apk_name,
            "version_code": 6,
            "version_name": "0.1.11-alpha",
            "size_bytes": payload.len(),
            "sha256": sha,
            "built_at": 1796580000u64,
            "commit": "1a808323991e961b659de4c3f0a4de0e9b4a836e",
            "game_url": "https://usermic-5aoinhp.tail53203b.ts.net/",
            "min_sdk": 26,
            "guest_only": true,
        })
        .to_string(),
    )
    .unwrap();

    let router = test_app(tmp.path());

    // 1. Metadata endpoint
    let meta_res = router
        .clone()
        .oneshot(
            Request::get("/download/meta.json")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(meta_res.status(), StatusCode::OK);
    let meta: serde_json::Value =
        serde_json::from_slice(&meta_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(meta["available"], true);
    assert_eq!(meta["download_url"], "/download/trickcal-mahjong.apk");
    assert_eq!(meta["version_code"], 6);
    assert_eq!(meta["version_name"], "0.1.11-alpha");
    assert_eq!(meta["size_bytes"], payload.len() as u64);
    assert_eq!(meta["sha256"], sha);

    // 2. Full GET (streams across >2 chunks of 64 KiB)
    let full_res = router
        .clone()
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(full_res.status(), StatusCode::OK);
    assert_eq!(
        full_res.headers()[header::CONTENT_TYPE],
        "application/vnd.android.package-archive"
    );
    assert_eq!(
        full_res.headers()[header::CONTENT_DISPOSITION],
        "attachment; filename=\"trickcal-mahjong.apk\""
    );
    assert_eq!(full_res.headers()[header::ACCEPT_RANGES], "bytes");
    assert_eq!(
        full_res.headers()[header::X_CONTENT_TYPE_OPTIONS],
        "nosniff"
    );
    assert_eq!(
        full_res.headers()[header::ETAG],
        format!("\"{sha}\"").as_str()
    );
    assert_eq!(
        full_res.headers()[header::CONTENT_LENGTH],
        payload.len().to_string().as_str()
    );
    let body = full_res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body.as_ref(), payload.as_slice());

    // 3. HEAD request
    let head_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::HEAD)
                .uri("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(head_res.status(), StatusCode::OK);
    assert_eq!(
        head_res.headers()[header::CONTENT_LENGTH],
        payload.len().to_string().as_str()
    );
    assert!(
        head_res
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty()
    );

    // 4. Valid Range resume with matching If-Range
    let range_res = router
        .clone()
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .header(header::RANGE, "bytes=1000-70999")
                .header(header::IF_RANGE, format!("\"{sha}\""))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(range_res.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        range_res.headers()[header::CONTENT_RANGE],
        format!("bytes 1000-70999/{}", payload.len()).as_str()
    );
    assert_eq!(range_res.headers()[header::CONTENT_LENGTH], "70000");
    let slice = range_res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(slice.as_ref(), &payload[1000..=70999]);

    // 5. Mismatched If-Range falls back to full 200 OK
    let stale_range = router
        .clone()
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .header(header::RANGE, "bytes=1000-1999")
                .header(header::IF_RANGE, "\"old-etag\"")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(stale_range.status(), StatusCode::OK);

    // 6. Out-of-bounds Range -> 416
    let bad_range = router
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .header(header::RANGE, "bytes=999999-1000000")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_range.status(), StatusCode::RANGE_NOT_SATISFIABLE);
}

#[tokio::test]
async fn manual_apk_without_manifest_falls_back_and_rejects_traversal_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join(PUBLIC_APK_FILENAME), b"manual-apk-bytes").unwrap();
    let router = test_app(tmp.path());

    let meta_res = router
        .clone()
        .oneshot(
            Request::get("/download/meta.json")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let meta: serde_json::Value =
        serde_json::from_slice(&meta_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(meta["available"], true);
    assert_eq!(meta["size_bytes"], 16);
    assert!(meta["version_name"].is_null());

    // Now write a malicious player-app.json attempting path traversal
    std::fs::write(
        tmp.path().join("player-app.json"),
        r#"{"apk_file":"../secret.apk","version_code":1,"version_name":"0.1.0","size_bytes":16}"#,
    )
    .unwrap();
    let blocked = router
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn concurrent_download_semaphore_caps_streams_with_503_retry_after() {
    let tmp = tempfile::tempdir().unwrap();
    let big = vec![7u8; 200_000];
    std::fs::write(tmp.path().join(PUBLIC_APK_FILENAME), &big).unwrap();
    let router = test_app(tmp.path());

    let mut active_bodies = Vec::new();
    for _ in 0..MAX_CONCURRENT_DOWNLOADS {
        let res = router
            .clone()
            .oneshot(
                Request::get("/download/trickcal-mahjong.apk")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        // Keep the response body alive without draining it yet, holding the semaphore permit.
        active_bodies.push(res.into_body());
    }

    let overflow = router
        .clone()
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(overflow.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(overflow.headers()[header::RETRY_AFTER], "5");

    // Dropping one active stream immediately frees a slot.
    active_bodies.pop();
    let recovered = router
        .oneshot(
            Request::get("/download/trickcal-mahjong.apk")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(recovered.status(), StatusCode::OK);
}
