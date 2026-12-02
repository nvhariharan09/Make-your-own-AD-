#!/usr/bin/env bash
# One-Click InstaBox Server Deployment Script for Make Your Own AD (v39)
# Usage: bash deploy-instabox.sh [machine_name]
set -e

MACHINE_NAME="${1:-myoad}"
PORT=3000

echo "===================================================="
echo "📦 Deploying Make Your Own AD to InstaBox Server..."
echo "🖥️  Machine Name: $MACHINE_NAME"
echo "===================================================="

# 1. Create the InstaBox machine (or start it if it already exists)
npx instabox@latest create --name "$MACHINE_NAME" --auto-suspend 0 || npx instabox@latest start "$MACHINE_NAME"

# 2. Push the website and Live Server files into /data/home/myoad (persistent /data disk)
npx instabox@latest exec "$MACHINE_NAME" -- mkdir -p /data/home/myoad
npx instabox@latest push "$MACHINE_NAME" . /data/home/myoad

# 3. Start the Node.js Live Server in the background on port 3000
npx instabox@latest exec --background "$MACHINE_NAME" --cwd /data/home/myoad -- node server.js

# 4. Publish port 3000 as a public HTTPS URL
echo "🌐 Publishing Port $PORT on InstaBox..."
npx instabox@latest port publish "$MACHINE_NAME" "$PORT" --name "MakeYourOwnAD-Live"

echo "===================================================="
echo "✅ Your Make Your Own AD InstaBox Server is LIVE!"
echo "👉 Copy the https://...instabox.sh URL printed above."
echo "👉 Open it directly, or paste it into Admin Panel -> InstaBox Published Server URL."
echo "===================================================="
