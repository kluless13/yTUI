use super::{AuthToken, RawResult};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::parse::ProcessedResult;
use crate::utils;
use crate::utils::constants::{USER_AGENT, YTM_URL};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt::Debug;
use std::path::Path;

/// Enhanced browser token with full YouTube Music authentication headers
/// including visitor ID, auth user, and all cookies from a real browser session
#[derive(Clone, Serialize, Deserialize)]
pub struct BrowserTokenEnhanced {
    sapisid: String,
    client_version: String,
    client_name: String,
    cookies: String,
    visitor_id: String,
    auth_user: String,
    user_agent: String,
}

impl AuthToken for BrowserTokenEnhanced {
    fn client_version(&self) -> Cow<'_, str> {
        (&self.client_version).into()
    }
    
    fn deserialize_response<Q>(
        raw: RawResult<Q, Self>,
    ) -> Result<crate::parse::ProcessedResult<Q>> {
        let processed = ProcessedResult::try_from(raw)?;
        // Guard against error codes in json response.
        if let Some(error) = processed.get_json().pointer("/error") {
            let Some(code) = error.pointer("/code").and_then(|v| v.as_u64()) else {
                return Err(Error::response("API reported an error but no code"));
            };
            let message = error
                .pointer("/message")
                .and_then(|s| s.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default();
            return Err(Error::other_code(code, message));
        }
        Ok(processed)
    }
    
    fn headers(&self) -> Result<impl IntoIterator<Item = (&str, Cow<'_, str>)>> {
        let hash = utils::hash_sapisid(&self.sapisid);
        Ok([
            ("User-Agent", self.user_agent.as_str().into()),
            ("Accept", "*/*".into()),
            ("Accept-Language", "en-GB,en;q=0.5".into()),
            ("Accept-Encoding", "gzip, deflate, br, zstd".into()),
            ("Content-Type", "application/json".into()),
            ("Referer", format!("{}/", YTM_URL).into()),
            ("X-Goog-Visitor-Id", self.visitor_id.as_str().into()),
            ("X-Youtube-Bootstrap-Logged-In", "true".into()),
            ("X-Youtube-Client-Name", self.client_name.as_str().into()),
            ("X-Youtube-Client-Version", self.client_version.as_str().into()),
            ("X-Goog-AuthUser", self.auth_user.as_str().into()),
            ("X-Origin", YTM_URL.into()),
            ("Origin", YTM_URL.into()),
            ("Sec-Fetch-Dest", "empty".into()),
            ("Sec-Fetch-Mode", "same-origin".into()),
            ("Sec-Fetch-Site", "same-origin".into()),
            ("Authorization", format!("SAPISIDHASH {hash}").into()),
            ("Cookie", self.cookies.as_str().into()),
        ])
    }
}

impl BrowserTokenEnhanced {
    /// Create a new enhanced browser token from raw header data
    pub fn from_headers(
        sapisid: String,
        cookies: String,
        visitor_id: String,
        client_version: String,
        client_name: String,
        auth_user: String,
        user_agent: String,
    ) -> Self {
        Self {
            sapisid,
            client_version,
            client_name,
            cookies,
            visitor_id,
            auth_user,
            user_agent,
        }
    }
    
    /// Parse from a cookie string and fetch additional data from YouTube Music
    pub async fn from_str(cookie_str: &str, client: &Client) -> Result<Self> {
        let cookies = cookie_str.trim().to_string();
        let user_agent = USER_AGENT;
        
        // Extract SAPISID from cookies
        let sapisid = cookies
            .split_once("SAPISID=")
            .ok_or(Error::header())?
            .1
            .split_once(';')
            .ok_or(Error::header())?
            .0
            .to_string();
        
        // Extract visitor ID from cookies if present (VISITOR_INFO1_LIVE)
        let visitor_id = cookies
            .split_once("VISITOR_INFO1_LIVE=")
            .and_then(|(_, rest)| rest.split_once(';').map(|(id, _)| id))
            .unwrap_or("")
            .to_string();
        
        // Make initial request to get client version and other data
        let initial_headers = [
            ("User-Agent", user_agent.into()),
            ("Cookie", cookies.as_str().into()),
        ];
        let response_text = client.get_query(YTM_URL, initial_headers, &()).await?.text;
        
        // Check for user agent issues
        if response_text.contains("Sorry, YouTube Music is not optimised for your browser. Check for updates or try Google Chrome.") {
            return Err(Error::invalid_user_agent(user_agent));
        };
        
        // Extract client version
        let client_version = response_text
            .split_once("INNERTUBE_CLIENT_VERSION\":\"")
            .ok_or(Error::header())?
            .1
            .split_once('\"')
            .ok_or(Error::header())?
            .0
            .to_string();
        
        // Extract client name (usually "67" for YouTube Music Web)
        let client_name = response_text
            .split_once("INNERTUBE_CLIENT_NAME\":")
            .and_then(|(_, rest)| rest.split_once(',').or_else(|| rest.split_once('}')))
            .map(|(name, _)| name.trim())
            .unwrap_or("67")
            .to_string();
        
        Ok(Self {
            sapisid,
            client_version,
            client_name,
            cookies,
            visitor_id,
            auth_user: "0".to_string(), // Default to 0
            user_agent: user_agent.to_string(),
        })
    }
    
    /// Load from a cookie file
    pub async fn from_cookie_file<P>(path: P, client: &Client) -> Result<Self>
    where
        P: AsRef<Path>,
    {
        let contents = tokio::fs::read_to_string(path).await?;
        BrowserTokenEnhanced::from_str(&contents, client).await
    }
}

// Don't use default Debug implementation for BrowserTokenEnhanced - contents are private
impl Debug for BrowserTokenEnhanced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Private BrowserTokenEnhanced")
    }
}
