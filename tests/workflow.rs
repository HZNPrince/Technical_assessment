use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use task_system::{app, config::Config};
use tower::ServiceExt;

async fn json_request(
    router: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request: Request<Body> = builder.body(Body::from(body.to_string())).unwrap();
    let response = router
        .clone()
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, value)
}

async fn get_json(router: &axum::Router, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method("GET").uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request: Request<Body> = builder.body(Body::empty()).unwrap();
    let response = router
        .clone()
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, value)
}

#[tokio::test]
#[ignore = "requires a running Postgres from docker-compose.yml and DATABASE_URL"]
async fn full_assignment_workflow() {
    dotenvy::dotenv().ok();
    let config = Config::from_env().expect("valid env");
    let state = app::AppState::new(config).await.expect("app state");
    let router = app::router(state);

    let (status, _) = json_request(&router, "POST", "/seed/users", None, json!({})).await;
    assert_eq!(status, StatusCode::OK);

    let (_, admin_login) = json_request(
        &router,
        "POST",
        "/auth/login",
        None,
        json!({"email":"admin@example.com","password":"password123"}),
    )
    .await;
    let admin_challenge = admin_login["login_challenge_id"].as_str().unwrap();
    let (_, latest) = get_json(&router, "/dev/email-logs/latest", None).await;
    let admin_code = latest["code"].as_str().unwrap();
    let (_, admin_verify) = json_request(
        &router,
        "POST",
        "/auth/verify-2fa",
        None,
        json!({"login_challenge_id": admin_challenge, "code": admin_code}),
    )
    .await;
    let admin_token = admin_verify["access_token"].as_str().unwrap().to_string();

    let mut task_ids = Vec::new();
    for (i, priority) in ["high", "medium", "low", "high", "medium"].iter().enumerate() {
        let (_, task) = json_request(
            &router,
            "POST",
            "/tasks",
            Some(&admin_token),
            json!({
                "title": format!("Task {}", i + 1),
                "description": format!("Validation task {}", i + 1),
                "status": "todo",
                "priority": priority
            }),
        )
        .await;
        task_ids.push(task["id"].as_str().unwrap().to_string());
    }

    let (status, assign) = json_request(
        &router,
        "POST",
        "/tasks/assign",
        Some(&admin_token),
        json!({"task_ids": &task_ids[0..3], "assignee_email": "jamesbond@example.com"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(assign["assigned_count"], 3);

    let (_, james_login) = json_request(
        &router,
        "POST",
        "/auth/login",
        None,
        json!({"email":"jamesbond@example.com","password":"password123"}),
    )
    .await;
    let james_challenge = james_login["login_challenge_id"].as_str().unwrap();
    let (_, latest) = get_json(&router, "/dev/email-logs/latest", None).await;
    let james_code = latest["code"].as_str().unwrap();
    let (_, james_verify) = json_request(
        &router,
        "POST",
        "/auth/verify-2fa",
        None,
        json!({"login_challenge_id": james_challenge, "code": james_code}),
    )
    .await;
    let james_token = james_verify["access_token"].as_str().unwrap().to_string();

    let (status, _) = json_request(
        &router,
        "POST",
        "/tasks",
        Some(&james_token),
        json!({"title":"Blocked","description":"Should fail","status":"todo","priority":"low"}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (_, first) = get_json(&router, "/tasks/view-my-tasks", Some(&james_token)).await;
    assert_eq!(first["summary"]["total_assigned_tasks"], 3);
    assert_eq!(first["cache"]["hit"], false);

    let (_, second) = get_json(&router, "/tasks/view-my-tasks", Some(&james_token)).await;
    assert_eq!(second["summary"]["total_assigned_tasks"], 3);
    assert_eq!(second["cache"]["hit"], true);
}
