use axum::body::Body;
use axum::http::{Request, StatusCode};
use ontology_server::{build_app, new_store, Auth, Runner};
use tower::ServiceExt;

const WRITE: &str = "write-token-0123456789";
const READ: &str = "read-token-0123456789";

fn router() -> axum::Router {
    let store = new_store();
    let runner = Runner::new(store.clone());
    let auth = Auth {
        write_token: Some(WRITE.to_string()),
        read_token: Some(READ.to_string()),
    };
    build_app(store, runner, auth)
}

async fn status(router: &axum::Router, method: &str, uri: &str, token: Option<&str>) -> StatusCode {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(value) = token {
        builder = builder.header("authorization", format!("Bearer {}", value));
    }
    let request = builder.body(Body::from("{}")).unwrap();
    router.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn health_needs_no_token() {
    assert_eq!(status(&router(), "GET", "/healthz", None).await, StatusCode::OK);
}

#[tokio::test]
async fn missing_or_wrong_token_is_rejected() {
    let app = router();
    assert_eq!(status(&app, "GET", "/v1/ontology", None).await, StatusCode::UNAUTHORIZED);
    assert_eq!(status(&app, "GET", "/v1/ontology", Some("wrong")).await, StatusCode::UNAUTHORIZED);
    assert_eq!(status(&app, "GET", "/v1/ontology", Some("")).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn read_token_can_only_read() {
    let app = router();
    assert_eq!(status(&app, "GET", "/v1/ontology", Some(READ)).await, StatusCode::OK);
    assert_eq!(status(&app, "POST", "/v1/concepts", Some(READ)).await, StatusCode::FORBIDDEN);
    assert_eq!(status(&app, "DELETE", "/v1/sources/x", Some(READ)).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn write_token_can_write() {
    let app = router();
    assert_eq!(status(&app, "GET", "/v1/me", Some(WRITE)).await, StatusCode::OK);
    // body is empty json so handler refuses it
    let code = status(&app, "POST", "/v1/concepts", Some(WRITE)).await;
    assert!(code == StatusCode::UNPROCESSABLE_ENTITY || code == StatusCode::BAD_REQUEST);
}
