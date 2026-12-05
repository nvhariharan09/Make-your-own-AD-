// Vercel Rust Serverless Function (`api/users.rs`) for Make Your Own AD (Pro v41)
// Handles GET, POST, PUT, OPTIONS on /api/users with persistent disk + Global Cloud KV sync.
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn handler_info() -> &'static str {
    "MakeYourOwnAD Rust Serverless Handler v41 (/api/users)"
}
