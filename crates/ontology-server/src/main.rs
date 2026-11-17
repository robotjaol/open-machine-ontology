use ontology_server::demo::mode_from_text;
use ontology_server::{build_app, new_store, store_from_file_mode, Auth, Runner};
use std::path::{Path, PathBuf};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

fn env_flag(name: &str) -> bool {
    matches!(std::env::var(name).as_deref(), Ok("1") | Ok("true"))
}

fn token(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

// used by container health check
fn healthcheck() -> ! {
    use std::io::{Read, Write};
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let ok = std::net::TcpStream::connect(format!("127.0.0.1:{}", port))
        .and_then(|mut stream| {
            stream.set_read_timeout(Some(std::time::Duration::from_secs(2)))?;
            stream.write_all(b"GET /healthz HTTP/1.0\r\n\r\n")?;
            let mut reply = String::new();
            stream.read_to_string(&mut reply)?;
            Ok(reply.starts_with("HTTP/1.0 200") || reply.starts_with("HTTP/1.1 200"))
        })
        .unwrap_or(false);
    std::process::exit(if ok { 0 } else { 1 });
}

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--healthcheck") {
        healthcheck();
    }
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web/dist".to_string());
    let demo = mode_from_text(&std::env::var("SEED_DEMO").unwrap_or_default());

    // access tokens
    let auth = Auth {
        write_token: token("API_TOKEN"),
        read_token: token("READ_TOKEN"),
    };
    if auth.write_token.is_none() && !env_flag("AUTH_DISABLED") {
        eprintln!("API_TOKEN is not set. Set it, or set AUTH_DISABLED=1 for local use.");
        std::process::exit(1);
    }
    if let Some(value) = &auth.write_token {
        if value.len() < 16 {
            eprintln!("API_TOKEN must have at least 16 characters.");
            std::process::exit(1);
        }
    }
    if auth.write_token.is_none() && auth.read_token.is_some() {
        eprintln!("READ_TOKEN needs API_TOKEN as well.");
        std::process::exit(1);
    }

    // storage
    let store = match std::env::var("DATA_FILE") {
        Ok(file) if !file.is_empty() => match store_from_file_mode(PathBuf::from(&file), demo) {
            Ok(store) => store,
            Err(error) => {
                eprintln!("cannot load {}: {}", file, error);
                std::process::exit(1);
            }
        },
        _ => {
            let store = new_store();
            let mut data = store.write().unwrap();
            ontology_server::demo::fill_mode(&mut data, demo);
            drop(data);
            store
        }
    };

    // start data sources
    let runner = Runner::new(store.clone());
    runner.start_all();

    let mut app = build_app(store, runner, auth).layer(CorsLayer::permissive());
    // serve built ui
    if Path::new(&web_dir).exists() {
        app = app.fallback_service(ServeDir::new(web_dir));
    }

    let address = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();
    println!("listening on {}", address);
    axum::serve(listener, app).await.unwrap();
}
