use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const GLOBAL_KV_APP_CODE: &str = "48d72652";
pub const DEFAULT_CHANNEL: &str = "myoad_live_hariharan09";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRecord {
    pub identifier: String,
    #[serde(default = "default_user_name")]
    pub name: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_device")]
    pub device: String,
    #[serde(default = "default_signin_count")]
    pub sign_in_count: u64,
    #[serde(default)]
    pub last_sign_in: String,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at_ms: u64,
    #[serde(default)]
    pub ip_address: String,
}

fn default_user_name() -> String { "User".to_string() }
fn default_device() -> String { "📱 Mobile / Web".to_string() }
fn default_signin_count() -> u64 { 1 }

pub type UsersMap = HashMap<String, UserRecord>;

#[derive(Debug, Deserialize, Default)]
pub struct ChannelQuery {
    pub channel: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpsertUsersPayload {
    pub user: Option<UserRecord>,
    pub users: Option<UsersMap>,
    pub timestamp: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsersApiResponse {
    pub ok: bool,
    pub server: String,
    pub engine: String,
    pub total_users: usize,
    pub total_sign_ins: u64,
    pub users: UsersMap,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub ok: bool,
    pub service: String,
    pub language: String,
    pub runtime: String,
    pub persistent_disk: String,
    pub timestamp: String,
}

pub fn default_admin_users() -> UsersMap {
    let mut map = HashMap::new();
    map.insert(
        "nvhariharan09@gmail.com".to_string(),
        UserRecord {
            identifier: "nvhariharan09@gmail.com".to_string(),
            name: "Admin (Hariharan)".to_string(),
            password: "hariharan09".to_string(),
            device: "📱 Admin Master Device".to_string(),
            sign_in_count: 1,
            last_sign_in: "Active Admin".to_string(),
            is_admin: true,
            created_at: "2026-11-30T00:00:00.000Z".to_string(),
            updated_at_ms: 1764460800000,
            ip_address: String::new(),
        },
    );
    map.insert(
        "rudekevin19a@gmail.com".to_string(),
        UserRecord {
            identifier: "rudekevin19a@gmail.com".to_string(),
            name: "Admin (Kevin)".to_string(),
            password: "rudekevin19a".to_string(),
            device: "📱 Admin Device".to_string(),
            sign_in_count: 1,
            last_sign_in: "Active Admin".to_string(),
            is_admin: true,
            created_at: "2026-11-30T00:00:00.000Z".to_string(),
            updated_at_ms: 1764460800000,
            ip_address: String::new(),
        },
    );
    map
}

pub fn merge_users(remote_map: &UsersMap, local_map: &UsersMap) -> UsersMap {
    let mut merged = local_map.clone();
    for (id, ru) in remote_map {
        if id.is_empty() {
            continue;
        }
        match merged.get(id) {
            None => {
                merged.insert(id.clone(), ru.clone());
            }
            Some(lu) => {
                let r_time = ru.updated_at_ms;
                let l_time = lu.updated_at_ms;
                let prefer_remote = r_time >= l_time;

                let password = if prefer_remote && !ru.password.is_empty() {
                    ru.password.clone()
                } else if !lu.password.is_empty() {
                    lu.password.clone()
                } else {
                    ru.password.clone()
                };

                let last_sign_in = if prefer_remote && !ru.last_sign_in.is_empty() {
                    ru.last_sign_in.clone()
                } else if !lu.last_sign_in.is_empty() {
                    lu.last_sign_in.clone()
                } else {
                    ru.last_sign_in.clone()
                };

                let device = if prefer_remote && !ru.device.is_empty() {
                    ru.device.clone()
                } else if !lu.device.is_empty() {
                    lu.device.clone()
                } else {
                    "📱 Mobile / Web".to_string()
                };

                let ip_address = if prefer_remote && !ru.ip_address.is_empty() {
                    ru.ip_address.clone()
                } else {
                    lu.ip_address.clone()
                };

                merged.insert(
                    id.clone(),
                    UserRecord {
                        identifier: id.clone(),
                        name: if !ru.name.is_empty() { ru.name.clone() } else { lu.name.clone() },
                        password,
                        device,
                        sign_in_count: ru.sign_in_count.max(lu.sign_in_count),
                        last_sign_in,
                        is_admin: ru.is_admin || lu.is_admin,
                        created_at: if !lu.created_at.is_empty() { lu.created_at.clone() } else { ru.created_at.clone() },
                        updated_at_ms: r_time.max(l_time),
                        ip_address,
                    },
                );
            }
        }
    }
    merged
}
