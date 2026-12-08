use super::*;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn start(platform: Platform, difficulty: Difficulty) -> StartRun {
    StartRun {
        platform,
        difficulty,
    }
}
fn score(token: String, name: &str, elapsed_ms: u64) -> SubmitScore {
    SubmitScore {
        run_token: token,
        name: name.into(),
        elapsed_ms,
    }
}
fn query(platform: Platform, difficulty: Difficulty) -> BoardQuery {
    BoardQuery {
        platform: Some(platform.as_str().into()),
        difficulty: Some(difficulty.as_str().into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn scores_are_partitioned_by_platform_and_difficulty_and_sorted() {
    let db = Database::open(":memory:").unwrap();
    for (platform, difficulty, name, ms) in [
        (Platform::Browser, Difficulty::Normal, "Slow", 90_000),
        (Platform::Desktop, Difficulty::Normal, "Desktop", 50_000),
        (Platform::Browser, Difficulty::Hard, "Hard", 40_000),
        (Platform::Browser, Difficulty::Normal, "Fast", 60_000),
    ] {
        let token = db
            .start(start(platform, difficulty), 1_000)
            .await
            .unwrap()
            .run_token;
        db.submit(score(token, name, ms), 100_000).await.unwrap();
    }
    let combined = db.board(BoardQuery::default()).await.unwrap();
    assert_eq!(
        combined
            .entries
            .iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>(),
        ["Hard", "Desktop", "Fast", "Slow"]
    );
    assert_eq!(combined.total, 4);
    let board = db
        .board(query(Platform::Browser, Difficulty::Normal))
        .await
        .unwrap();
    assert_eq!(
        board
            .entries
            .iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>(),
        ["Fast", "Slow"]
    );
    assert_eq!(
        db.board(query(Platform::Desktop, Difficulty::Normal))
            .await
            .unwrap()
            .entries
            .len(),
        1
    );
}
#[tokio::test]
async fn token_is_single_use_and_failed_submission_does_not_consume_it() {
    let db = Database::open(":memory:").unwrap();
    let token = db
        .start(start(Platform::Browser, Difficulty::Normal), 1_000)
        .await
        .unwrap()
        .run_token;
    assert!(
        db.submit(score(token.clone(), "<script>", 5_000), 10_000)
            .await
            .is_err()
    );
    assert!(
        db.submit(score(token.clone(), "Name", 5_000), 10_000)
            .await
            .is_ok()
    );
    assert_eq!(
        db.submit(score(token, "Name", 5_000), 10_000)
            .await
            .unwrap_err()
            .status,
        StatusCode::CONFLICT
    );
}
#[tokio::test]
async fn concurrent_submissions_cannot_reuse_a_token() {
    let db = Database::open(":memory:").unwrap();
    let token = db
        .start(start(Platform::Browser, Difficulty::Normal), 0)
        .await
        .unwrap()
        .run_token;
    let (a, b) = tokio::join!(
        db.submit(score(token.clone(), "Name", 5_000), 10_000),
        db.submit(score(token, "Name", 5_000), 10_000)
    );
    assert_eq!(usize::from(a.is_ok()) + usize::from(b.is_ok()), 1);
}
#[tokio::test]
async fn expired_unknown_impossible_times_and_unbounded_names_are_rejected() {
    let db = Database::open(":memory:").unwrap();
    let token = db
        .start(start(Platform::Browser, Difficulty::Normal), 10_000)
        .await
        .unwrap()
        .run_token;
    for (name, ms, now) in [
        ("Name", 20_000, 10_100),
        ("Name", 0, 20_000),
        ("Name", MAX_DURATION_MS + 1, 20_000),
        ("a", 1000, 20_000),
        ("line\nbreak", 1000, 20_000),
        ("Name", 1000, 10_000 + RUN_TTL_MS + 1),
    ] {
        assert!(
            db.submit(score(token.clone(), name, ms), now)
                .await
                .is_err()
        );
    }
    assert!(
        db.submit(score("0".repeat(32), "Name", 1000), 20_000)
            .await
            .is_err()
    );
}
#[tokio::test]
async fn database_survives_reopen_and_accepts_german_names() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("board.sqlite3");
    let db = Database::open(&path).unwrap();
    let token = db
        .start(start(Platform::Desktop, Difficulty::Easy), 0)
        .await
        .unwrap()
        .run_token;
    db.submit(score(token, "  Jürgen  ", 1000), 2000)
        .await
        .unwrap();
    drop(db);
    let db = Database::open(path).unwrap();
    assert_eq!(
        db.board(query(Platform::Desktop, Difficulty::Easy))
            .await
            .unwrap()
            .entries[0]
            .name,
        "Jürgen"
    );
}
#[tokio::test]
async fn api_routes_validate_json_reject_extra_platform_fields_and_return_cache_headers() {
    let app = router(
        Database::open(":memory:").unwrap(),
        PathBuf::from("does-not-exist"),
    );
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/runs")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"platform":"browser","difficulty":"normal"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.headers()[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let data: serde_json::Value =
        serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(data["run_token"].as_str().unwrap().len(), 32);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/leaderboard")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"run_token":"x","name":"Name","elapsed_ms":1000,"platform":"desktop"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/leaderboard?platform=wrong&difficulty=normal")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn public_board_paginates_without_losing_entries_and_api_body_is_bounded() {
    let db = Database::open(":memory:").unwrap();
    for i in 0..55 {
        let token = db
            .start(start(Platform::Browser, Difficulty::Normal), 0)
            .await
            .unwrap()
            .run_token;
        db.submit(score(token, &format!("Name{i}"), 1_000 + i), 10_000)
            .await
            .unwrap();
    }
    let entries = db
        .board(query(Platform::Browser, Difficulty::Normal))
        .await
        .unwrap()
        .entries;
    assert_eq!(entries.len(), 55);
    assert_eq!(entries.last().unwrap().elapsed_ms, 1_054);
    let app = router(db, PathBuf::from("does-not-exist"));
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/runs")
                .header("content-type", "application/json")
                .body(Body::from(" ".repeat(4097)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn server_serves_wasm_precompressed_download_and_404_without_spa_fallback() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "hello").unwrap();
    std::fs::write(dir.path().join("game.wasm"), b"\0asmexample").unwrap();
    // gzip("hello"): the service streams the prepared file, not a second encoding.
    std::fs::write(
        dir.path().join("game.wasm.gz"),
        b"pretend-precompressed-test-data",
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("downloads")).unwrap();
    std::fs::write(
        dir.path().join("downloads/bombdamoon.exe"),
        vec![b'X'; 1024],
    )
    .unwrap();
    let app = router(
        Database::open(":memory:").unwrap(),
        dir.path().to_path_buf(),
    );
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/game.wasm")
                .header("accept-encoding", "gzip")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/wasm");
    assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
    assert_eq!(
        &response.into_body().collect().await.unwrap().to_bytes()[..],
        b"pretend-precompressed-test-data"
    );
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/downloads/bombdamoon.exe")
                .header("accept-encoding", "gzip")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(response.headers().get(header::CONTENT_ENCODING).is_none());
    assert!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("attachment")
    );
    let response = app
        .oneshot(
            Request::builder()
                .uri("/missing.wasm")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn combined_board_filters_before_pagination_and_exposes_all_pages() {
    let db = Database::open(":memory:").unwrap();
    for i in 0..145 {
        let platform = if i % 2 == 0 {
            Platform::Browser
        } else {
            Platform::Desktop
        };
        let difficulty = match i % 3 {
            0 => Difficulty::Easy,
            1 => Difficulty::Normal,
            _ => Difficulty::Hard,
        };
        let token = db
            .start(start(platform, difficulty), 0)
            .await
            .unwrap()
            .run_token;
        db.submit(score(token, &format!("Name{i}"), 1_000 + i), 10_000)
            .await
            .unwrap();
    }
    let first = db.board(BoardQuery::default()).await.unwrap();
    assert_eq!(first.entries.len(), 100);
    assert_eq!(first.total, 145);
    assert_eq!(first.entries[0].name, "Name0");
    assert_eq!(first.entries[99].name, "Name99");
    let second = db
        .board(BoardQuery {
            offset: 100,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(second.entries.len(), 45);
    assert_eq!(second.total, 145);
    assert_eq!(second.entries[0].name, "Name100");
    assert_eq!(second.entries[44].name, "Name144");
    let selected = db
        .board(BoardQuery {
            platform: Some("desktop".into()),
            difficulty: Some("normal,hard".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(selected.total, 48);
    assert!(
        selected
            .entries
            .iter()
            .all(|e| e.platform == "desktop" && e.difficulty != "easy")
    );
    let none = db
        .board(BoardQuery {
            platform: Some(String::new()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(none.total, 0);
    assert!(none.entries.is_empty());
    assert!(
        db.board(BoardQuery {
            platform: Some("desktop,wrong".into()),
            ..Default::default()
        })
        .await
        .is_err()
    );
    assert!(
        db.board(BoardQuery {
            limit: 101,
            ..Default::default()
        })
        .await
        .is_err()
    );
    let app = router(db, PathBuf::from("does-not-exist"));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/leaderboard")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let page: Board =
        serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(page.total, 145);
    assert_eq!(page.entries.len(), 100);
}
