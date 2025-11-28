#!/bin/bash
# Quick test script for enhanced YouTube Music authentication

set -e

echo "🎵 Testing Enhanced YouTube Music Authentication"
echo "================================================"
echo ""

# Check if cookies.txt exists
if [ ! -f "cookies.txt" ]; then
    echo "⚠️  Warning: cookies.txt not found"
    echo ""
    echo "To test authentication, create a cookies.txt file with your browser cookies:"
    echo "1. Open Firefox/Chrome and go to https://music.youtube.com"
    echo "2. Open DevTools (F12) -> Network tab"
    echo "3. Play a song or browse playlists"
    echo "4. Click on a request to music.youtube.com"
    echo "5. Copy the Cookie header value"
    echo "6. Save it to cookies.txt in this directory"
    echo ""
    echo "Example:"
    echo "  echo 'SAPISID=abc123; VISITOR_INFO1_LIVE=xyz456; ...' > cookies.txt"
    echo ""
fi

# Build the project
echo "📦 Building ytmapi-rs with enhanced authentication..."
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$SCRIPT_DIR/ytmapi-rs"
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
else
    echo "❌ Build failed"
    exit 1
fi

echo ""
echo "🔍 Checking for enhanced authentication module..."
if [ -f "src/auth/browser_enhanced.rs" ]; then
    echo "✅ browser_enhanced.rs found"
else
    echo "❌ browser_enhanced.rs not found"
    exit 1
fi

echo ""
echo "📝 Files added/modified:"
echo "  - ytmapi-rs/src/auth/browser_enhanced.rs (new)"
echo "  - ytmapi-rs/src/auth.rs (modified)"
echo "  - examples/enhanced_auth_example.rs (new)"
echo ""

echo "✅ All checks passed!"
echo ""
echo "📖 Next steps:"
echo "  1. Create cookies.txt with your YouTube Music cookies"
echo "  2. Run: cargo run --example enhanced_auth_example"
echo "  3. Check ENHANCED_AUTH_README.md for detailed instructions"
echo ""
