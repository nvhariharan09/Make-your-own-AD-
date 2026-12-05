#!/usr/bin/env bash
# One-Click InstaBox Rust Server Deployment Script for Make Your Own AD (Pro v41)
# Usage: bash deploy-instabox.sh [machine_name]
set -e

MACHINE_NAME="${1:-myoad}"
PORT=3000

echo "===================================================="
echo "🦀 Deploying Make Your Own AD (Rust Edition v41) to InstaBox..."
echo "🖥️  Machine Name: $MACHINE_NAME"
echo "===================================================="

# 1. Create or start the InstaBox machine
npx instabox@latest create --name "$MACHINE_NAME" --auto-suspend 0 || npx instabox@latest start "$MACHINE_NAME"

# 2. Push the Rust project & website files into /data/home/myoad (persistent /data disk)
npx instabox@latest exec "$MACHINE_NAME" -- mkdir -p /data/home/myoad
npx instabox@latest push "$MACHINE_NAME" . /data/home/myoad

# 3. Ensure Rust toolchain is installed & compile release binary, then run on port 3000
npx instabox@latest exec "$MACHINE_NAME" --cwd /data/home/myoad -- bash -c '
  if ! command -v cargo &> /dev/null; then
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
  fi
  cargo build --release
'
npx instabox@latest exec --background "$MACHINE_NAME" --cwd /data/home/myoad -- ./target/release/make-your-own-ad-server

# 4. Publish port 3000 as a public HTTPS URL
echo "🌐 Publishing Rust Server Port $PORT on InstaBox..."
npx instabox@latest port publish "$MACHINE_NAME" "$PORT" --name "MakeYourOwnAD-Rust-Live"

echo "===================================================="
echo "✅ Your Make Your Own AD Rust Server is LIVE!"
echo "👉 Copy the https://...instabox.sh URL printed above."
echo "===================================================="
