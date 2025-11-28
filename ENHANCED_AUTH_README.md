# Enhanced YouTube Music Authentication

This fork adds `BrowserTokenEnhanced` to the `ytmapi-rs` library, which provides full support for all YouTube Music request headers captured from real browser sessions.

## What's New

The `BrowserTokenEnhanced` authentication type includes all the headers from a real YouTube Music session:

- `User-Agent` - Full browser user agent string
- `X-Goog-Visitor-Id` - Visitor tracking ID
- `X-Youtube-Client-Name` - Client identifier (67 for YouTube Music Web)
- `X-Youtube-Client-Version` - API version
- `X-Goog-AuthUser` - Authentication user (typically "0")
- `X-Youtube-Bootstrap-Logged-In` - Login status flag
- `Authorization` - SAPISIDHASH computed from cookies
- All standard headers (Accept, Accept-Language, Accept-Encoding, etc.)
- Security headers (Sec-Fetch-Dest, Sec-Fetch-Mode, Sec-Fetch-Site)

## Files Added/Modified

- `ytmapi-rs/src/auth/browser_enhanced.rs` - New enhanced authentication module
- `ytmapi-rs/src/auth.rs` - Updated to export `BrowserTokenEnhanced`
- `examples/enhanced_auth_example.rs` - Example usage

## Usage

### Option 1: From Cookie File

```rust
use ytmapi_rs::auth::BrowserTokenEnhanced;
use ytmapi_rs::client::Client;
use ytmapi_rs::YtMusic;

let client = Client::new()?;
let token = BrowserTokenEnhanced::from_cookie_file("cookies.txt", &client).await?;
let ytmusic = YtMusic::from_cookie(token, client);
```

### Option 2: From Specific Headers

```rust
let token = BrowserTokenEnhanced::from_headers(
    "your_sapisid".to_string(),
    "your_full_cookie_string".to_string(),
    "your_visitor_id".to_string(),
    "1.20251124.03.00".to_string(), // client_version
    "67".to_string(),                // client_name
    "0".to_string(),                 // auth_user
    "Mozilla/5.0 (...)".to_string(), // user_agent
);
```

## Extracting Cookies from Browser

### Firefox

1. Open Firefox and navigate to https://music.youtube.com
2. Open Developer Tools (F12)
3. Go to the **Network** tab
4. Play a song or browse playlists
5. Click on any request to `music.youtube.com`
6. Find the **Request Headers** section
7. Copy the entire `Cookie` header value
8. Save to a file (e.g., `cookies.txt`)

### Chrome

1. Open Chrome and navigate to https://music.youtube.com
2. Open DevTools (F12 or Cmd+Option+I on Mac)
3. Go to the **Network** tab
4. Play a song or browse playlists
5. Click on a request to `music.youtube.com`
6. Scroll down to **Request Headers**
7. Copy the `Cookie` header value
8. Save to a file (e.g., `cookies.txt`)

### Required Cookies

Your cookie string must include at least:
- `SAPISID` - Used for authorization hash
- `VISITOR_INFO1_LIVE` - Visitor ID (optional, will be extracted if present)
- `__Secure-1PSID`, `__Secure-3PSID` - Session IDs
- Other session cookies as captured from your browser

## Example Cookie String

```
__Secure-YNID=13.YT=jsPMd8g...; GPS=1; YSC=Y_x7Mcit4dw; VISITOR_INFO1_LIVE=ApjUpk5tZRc; SAPISID=XryXNqpdSzHqgU4n/...; __Secure-1PSID=g.a0004Agt...; __Secure-3PSID=g.a0004Agt...; LOGIN_INFO=AFmmF2swRQ...
```

## Comparison with Standard BrowserToken

| Feature | BrowserToken | BrowserTokenEnhanced |
|---------|--------------|----------------------|
| SAPISID Authorization | ✅ | ✅ |
| Cookie Support | ✅ | ✅ |
| Client Version | ✅ | ✅ |
| Visitor ID | ❌ | ✅ |
| Client Name | ❌ | ✅ |
| Auth User | ❌ | ✅ |
| Custom User Agent | ❌ | ✅ |
| Full Browser Headers | ❌ | ✅ |
| Security Headers | ❌ | ✅ |

## API Endpoints Supported

The enhanced token works with all YouTube Music API endpoints:

- `/youtubei/v1/browse` - Browse library, playlists, albums
- `/youtubei/v1/search` - Search for songs, artists, albums
- `/youtubei/v1/player` - Get playback info
- `/youtubei/v1/next` - Get next tracks/recommendations
- `/youtubei/v1/playlist` - Playlist operations
- All other authenticated endpoints

## Security Notes

⚠️ **Important Security Considerations:**

1. **Never commit cookies to version control** - Add `cookies.txt` to `.gitignore`
2. **Cookies contain session tokens** - Treat them like passwords
3. **Tokens can expire** - YouTube may invalidate cookies periodically
4. **Use environment variables** - Store sensitive data in env vars in production
5. **Rotate regularly** - Update cookies if you notice authentication failures

## Testing Your Connection

Run the example to test your authentication:

```bash
# Create a cookies.txt file with your browser cookies
echo "your_cookie_string" > cookies.txt

# Run the example
cargo run --example enhanced_auth_example
```

## Troubleshooting

### "Error: Invalid user agent"
- YouTube Music may reject outdated user agents
- Update the User-Agent string to match your current browser version

### "Error: No SAPISID found"
- Your cookie string must include the `SAPISID` cookie
- Make sure you're logged into YouTube Music in your browser
- Try refreshing the page and recapturing the cookies

### "Error: API reported error code 401"
- Your cookies may have expired
- Log out and back in to YouTube Music
- Recapture the cookies from a fresh session

### "Error: API reported error code 403"
- YouTube may have detected unusual activity
- Wait a few minutes and try again
- Ensure your cookies are from a real browser session

## Building

```bash
cd ytmapi-rs
cargo build --release
```

## Running Tests

```bash
cargo test --all-features
```

## License

Same as the original youtui project - MIT License
