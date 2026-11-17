use axum::extract::{Request, State};
use axum::http::{header, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;

// tokens for write and read
#[derive(Clone, Default)]
pub struct Auth {
    pub write_token: Option<String>,
    pub read_token: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Writer,
    Reader,
    Open,
}

impl Auth {
    pub fn open() -> Auth {
        Auth::default()
    }

    pub fn is_open(&self) -> bool {
        self.write_token.is_none() && self.read_token.is_none()
    }

    fn role_of(&self, presented: &str) -> Option<Role> {
        if let Some(token) = &self.write_token {
            if same(token, presented) {
                return Some(Role::Writer);
            }
        }
        if let Some(token) = &self.read_token {
            if same(token, presented) {
                return Some(Role::Reader);
            }
        }
        None
    }
}

// no early exit on mismatch
fn same(left: &str, right: &str) -> bool {
    let a = left.as_bytes();
    let b = right.as_bytes();
    let mut diff = a.len() ^ b.len();
    for index in 0..a.len().max(b.len()) {
        let x = a.get(index).copied().unwrap_or(0);
        let y = b.get(index).copied().unwrap_or(0);
        diff |= (x ^ y) as usize;
    }
    diff == 0
}

fn deny(status: StatusCode, text: &str) -> Response {
    (status, Json(serde_json::json!({ "error": text }))).into_response()
}

// guards every /v1 route
pub async fn guard(State(auth): State<Auth>, mut request: Request, next: Next) -> Response {
    if auth.is_open() {
        request.extensions_mut().insert(Role::Open);
        return next.run(request).await;
    }
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("");
    let Some(role) = auth.role_of(presented) else {
        return deny(StatusCode::UNAUTHORIZED, "token needed");
    };
    if role == Role::Reader && request.method() != Method::GET {
        return deny(StatusCode::FORBIDDEN, "read only token");
    }
    request.extensions_mut().insert(role);
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_checks_length_and_content() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "abcd"));
        assert!(!same("", "x"));
    }

    #[test]
    fn roles_follow_tokens() {
        let auth = Auth { write_token: Some("w".repeat(16)), read_token: Some("r".repeat(16)) };
        assert_eq!(auth.role_of(&"w".repeat(16)), Some(Role::Writer));
        assert_eq!(auth.role_of(&"r".repeat(16)), Some(Role::Reader));
        assert_eq!(auth.role_of("nope"), None);
    }
}
