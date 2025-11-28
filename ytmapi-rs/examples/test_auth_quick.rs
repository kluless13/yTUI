/// Quick test to verify YouTube Music authentication works
/// Run with: cargo run --manifest-path ytmapi-rs/Cargo.toml --example test_auth_quick

use ytmapi_rs::auth::{AuthToken, BrowserTokenEnhanced};
use ytmapi_rs::client::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎵 Testing YouTube Music Enhanced Authentication\n");
    
    // Create HTTP client
    println!("📡 Creating HTTP client...");
    let client = Client::new()?;
    println!("✅ Client created\n");
    
    // Load cookies from file
    println!("🍪 Loading cookies from cookies.txt...");
    let token = BrowserTokenEnhanced::from_cookie_file("cookies.txt", &client).await?;
    println!("✅ Cookies loaded successfully\n");
    
    println!("📋 Authentication Details:");
    println!("   Client Version: {}", token.client_version());
    println!("   Status: Authenticated ✅\n");
    
    println!("🎉 Authentication test successful!");
    println!("\nYou can now use this token to make API requests to YouTube Music.");
    println!("See examples/enhanced_auth_example.rs for usage examples.");
    
    Ok(())
}
