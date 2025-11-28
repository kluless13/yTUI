/// Example showing how to use BrowserTokenEnhanced with real YouTube Music headers
/// 
/// This example demonstrates how to connect to YouTube Music using the enhanced
/// browser authentication that includes all the headers from a real browser session.
use ytmapi_rs::auth::BrowserTokenEnhanced;
use ytmapi_rs::client::Client;
use ytmapi_rs::query::{GetLibraryPlaylistsQuery, SearchQuery};
use ytmapi_rs::YtMusic;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create HTTP client
    let client = Client::new()?;
    
    // Option 1: Load from cookie file
    // The cookie file should contain all cookies from your browser session
    let token = BrowserTokenEnhanced::from_cookie_file("cookies.txt", &client).await?;
    
    // Option 2: Create from specific header values (from your captured request)
    // Extract these from your browser's network inspector
    let token = BrowserTokenEnhanced::from_headers(
        "XryXNqpdSzHqgU4n".to_string(), // SAPISID from cookies
        "your_full_cookie_string".to_string(), // All cookies from Cookie header
        "ApjUpk5tZRc".to_string(), // From X-Goog-Visitor-Id or VISITOR_INFO1_LIVE cookie
        "1.20251124.03.00".to_string(), // From X-Youtube-Client-Version
        "67".to_string(), // From X-Youtube-Client-Name (67 = YouTube Music Web)
        "0".to_string(), // From X-Goog-AuthUser
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:145.0) Gecko/20100101 Firefox/145.0".to_string(),
    );
    
    // Create YtMusic API client
    let ytmusic = YtMusic::from_cookie(token, client);
    
    // Now you can make authenticated requests
    
    // Example 1: Get your playlists
    let playlists_query = GetLibraryPlaylistsQuery::new();
    let playlists = ytmusic.json_query(playlists_query).await?;
    println!("Your playlists: {:#?}", playlists);
    
    // Example 2: Search for songs
    let search_query = SearchQuery::new("never gonna give you up");
    let search_results = ytmusic.json_query(search_query).await?;
    println!("Search results: {:#?}", search_results);
    
    // Example 3: Browse endpoint (from your HTTP request)
    // You can use the raw query method for custom endpoints
    // The enhanced token will automatically include all the correct headers
    
    Ok(())
}

// Helper function to extract cookies from browser
// On macOS, you can export cookies from Firefox/Chrome using browser extensions
// or by manually copying from the Network Inspector
fn get_cookies_from_browser() -> String {
    // This is an example of what the cookie string should look like
    // Extract this from your browser's Network Inspector -> Headers -> Cookie
    r#"__Secure-YNID=13.YT=...; GPS=1; YSC=...; VISITOR_INFO1_LIVE=ApjUpk5tZRc; SAPISID=XryXNqpdSzHqgU4n/...; __Secure-1PSID=...; __Secure-3PSID=..."#.to_string()
}

// To get cookies from Firefox:
// 1. Open Firefox and go to https://music.youtube.com
// 2. Open Developer Tools (F12)
// 3. Go to Network tab
// 4. Refresh the page or play a song
// 5. Click on any request to music.youtube.com
// 6. Look at the Request Headers section
// 7. Copy the entire Cookie header value
// 8. Save it to a file called cookies.txt
