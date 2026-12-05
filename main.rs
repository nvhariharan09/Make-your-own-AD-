mod models;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, Method, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use models::*;
use std::{
    env, fs,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::RwLock;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
};

#[derive(Clone)]
struct AppState {
    users: Arc<RwLock<UsersMap>>,
    http_client: reqwest::Client,
    persistent_db_path: PathBuf,
    local_db_path: PathBuf,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn sanitize_channel(raw: Option<&str>) -> String {
    let ch = raw.unwrap_or(DEFAULT_CHANNEL);
    let cleaned: String = ch
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        DEFAULT_CHANNEL.to_string()
    } else {
        cleaned
    }
}

fn read_disk_db(persistent_path: &Path, local_path: &Path) -> UsersMap {
    let mut combined = default_admin_users();
    if let Ok(raw) = fs::read_to_string(local_path) {
        if let Ok(parsed) = serde_json::from_str::<UsersMap>(&raw) {
            combined = merge_users(&parsed, &combined);
        }
    }
    if let Ok(raw) = fs::read_to_string(persistent_path) {
        if let Ok(parsed) = serde_json::from_str::<UsersMap>(&raw) {
            combined = merge_users(&parsed, &combined);
        }
    }
    combined
}

fn write_disk_db(users: &UsersMap, persistent_path: &Path, local_path: &Path) {
    if let Ok(serialized) = serde_json::to_string_pretty(users) {
        let _ = fs::write(persistent_path, &serialized);
        let _ = fs::write(local_path, &serialized);
    }
}

fn encode_cloud_payload(users: &UsersMap) -> String {
    if let Ok(json_str) = serde_json::to_string(users) {
        let uri_encoded = urlencoding::encode(&json_str);
        return URL_SAFE_NO_PAD.encode(uri_encoded.as_bytes());
    }
    String::new()
}

fn decode_cloud_payload(encoded: &str) -> Option<UsersMap> {
    let trimmed = encoded.trim().trim_matches('"');
    if trimmed.is_empty() {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(trimmed.as_bytes()).ok()?;
    let uri_str = String::from_utf8(bytes).ok()?;
    let json_str = urlencoding::decode(&uri_str).ok()?;
    serde_json::from_str::<UsersMap>(&json_str).ok()
}

async fn pull_cloud_kv(client: &reqwest::Client, channel: &str) -> Option<UsersMap> {
    let url = format!(
        "https://keyvalue.immanuel.co/api/KeyVal/GetValue/{}/{}",
        GLOBAL_KV_APP_CODE, channel
    );
    let resp = client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    decode_cloud_payload(&text)
}

async fn push_cloud_kv(client: &reqwest::Client, channel: &str, users: &UsersMap) {
    let encoded = encode_cloud_payload(users);
    if encoded.is_empty() {
        return;
    }
    let url = format!(
        "https://keyvalue.immanuel.co/api/KeyVal/UpdateValue/{}/{}/{}",
        GLOBAL_KV_APP_CODE, channel, encoded
    );
    let _ = client.post(&url).send().await;
}

// GET /api/health
async fn health_handler() -> impl IntoResponse {
    let has_data = Path::new("/data").exists();
    Json(HealthResponse {
        ok: true,
        service: "MakeYourOwnAD Pro v41 — Rust Axum Live Server".to_string(),
        language: "Rust (Edition 2021)".to_string(),
        runtime: "Tokio Async + Axum 0.7".to_string(),
        persistent_disk: if has_data { "/data".to_string() } else { "local".to_string() },
        timestamp: Utc::now().to_rfc3339(),
    })
}

// GET /api/users
async fn get_users_handler(
    State(state): State<AppState>,
    Query(query): Query<ChannelQuery>,
) -> impl IntoResponse {
    let channel = sanitize_channel(query.channel.as_deref());

    let disk_users = read_disk_db(&state.persistent_db_path, &state.local_db_path);
    let mut current = {
        let mem = state.users.read().await;
        merge_users(&disk_users, &mem)
    };

    if let Some(cloud_map) = pull_cloud_kv(&state.http_client, &channel).await {
        current = merge_users(&cloud_map, &current);
    }

    {
        let mut mem = state.users.write().await;
        *mem = current.clone();
    }
    write_disk_db(&current, &state.persistent_db_path, &state.local_db_path);

    let total_users = current.len();
    let total_sign_ins: u64 = current.values().map(|u| u.sign_in_count.max(1)).sum();

    (
        StatusCode::OK,
        Json(UsersApiResponse {
            ok: true,
            server: "MakeYourOwnAD Rust Axum Live Server v41".to_string(),
            engine: "Rust (Axum + Tokio)".to_string(),
            total_users,
            total_sign_ins,
            users: current,
            timestamp: Utc::now().to_rfc3339(),
        }),
    )
}

// POST & PUT /api/users
async fn upsert_users_handler(
    State(state): State<AppState>,
    Query(query): Query<ChannelQuery>,
    headers: HeaderMap,
    Json(payload): Json<UpsertUsersPayload>,
) -> impl IntoResponse {
    let channel = sanitize_channel(query.channel.as_deref());
    let client_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("")
        .trim()
        .to_string();

    let disk_users = read_disk_db(&state.persistent_db_path, &state.local_db_path);
    let mut current = {
        let mem = state.users.read().await;
        merge_users(&disk_users, &mem)
    };

    if let Some(cloud_map) = pull_cloud_kv(&state.http_client, &channel).await {
        current = merge_users(&cloud_map, &current);
    }

    if let Some(mut single_user) = payload.user {
        if !single_user.identifier.is_empty() {
            if !client_ip.is_empty() {
                single_user.ip_address = client_ip;
            }
            single_user.updated_at_ms = now_ms();
            let mut single_map = UsersMap::new();
            single_map.insert(single_user.identifier.clone(), single_user);
            current = merge_users(&single_map, &current);
        }
    }

    if let Some(batch_users) = payload.users {
        current = merge_users(&batch_users, &current);
    }

    {
        let mut mem = state.users.write().await;
        *mem = current.clone();
    }
    write_disk_db(&current, &state.persistent_db_path, &state.local_db_path);
    push_cloud_kv(&state.http_client, &channel, &current).await;

    let total_users = current.len();
    let total_sign_ins: u64 = current.values().map(|u| u.sign_in_count.max(1)).sum();

    (
        StatusCode::OK,
        Json(UsersApiResponse {
            ok: true,
            server: "MakeYourOwnAD Rust Axum Live Server v41".to_string(),
            engine: "Rust (Axum + Tokio)".to_string(),
            total_users,
            total_sign_ins,
            users: current,
            timestamp: Utc::now().to_rfc3339(),
        }),
    )
}

#[tokio::main]
async fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let persistent_db_path = if Path::new("/data").exists() {
        PathBuf::from("/data/myoad_users_live_db.json")
    } else {
        PathBuf::from("/tmp/myoad_users_live_db.json")
    };
    let local_db_path = PathBuf::from("users-db.json");

    let initial_users = read_disk_db(&persistent_db_path, &local_db_path);
    write_disk_db(&initial_users, &persistent_db_path, &local_db_path);

    let state = AppState {
        users: Arc::new(RwLock::new(initial_users)),
        http_client: reqwest::Client::new(),
        persistent_db_path: persistent_db_path.clone(),
        local_db_path: local_db_path.clone(),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::OPTIONS])
        .allow_headers(Any);

    let serve_static = ServeDir::new(".")
        .not_found_service(ServeFile::new("index.html"));

    let app = Router::new()
        .route("/api/health", get(health_handler))
        .route(
            "/api/users",
            get(get_users_handler)
                .post(upsert_users_handler)
                .put(upsert_users_handler),
        )
        .route(
            "/api/users/",
            get(get_users_handler)
                .post(upsert_users_handler)
                .put(upsert_users_handler),
        )
        .fallback_service(serve_static)
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("====================================================");
    println!("🦀 Make Your Own AD — Rust (Axum + Tokio) Server v41");
    println!("🌐 Listening on:    http://0.0.0.0:{}", port);
    println!("🗄️  Live Users API:  http://0.0.0.0:{}/api/users", port);
    println!("❤️  Healthcheck:     http://0.0.0.0:{}/api/health", port);
    println!("💾 Persistent DB:   {}", persistent_db_path.display());
    println!("====================================================");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("Rust Axum server error");
}
