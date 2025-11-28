git # Search Structure Overview

## Current State

### ✅ Song Search (Already Implemented)
- **Component**: `SongSearchBrowser` (`youtui/src/app/ui/browser/songsearch.rs`)
- **API Function**: `search_songs()` in `youtui/src/app/server/api.rs`
- **Library Method**: `ytmapi_rs::YtMusic::search_songs()`
- **Result Type**: `SearchResultSong`
- **Features**:
  - Search for songs
  - Display results in a table (Song, Artist, Album, Duration, Plays)
  - Play individual songs
  - Play all songs from current position
  - Add songs to playlist
  - Filter and sort results

### 🔄 Artist Search (Already Implemented)
- **Component**: `ArtistSearchBrowser` (`youtui/src/app/ui/browser/artistsearch.rs`)
- **API Function**: `search_artists()` in `youtui/src/app/server/api.rs`
- **Library Method**: `ytmapi_rs::YtMusic::search_artists()`
- **Result Type**: `SearchResultArtist`
- **Features**:
  - Search for artists
  - Browse artist albums/songs
  - Play songs from artist's albums

### ❌ Playlist Search (Not Implemented)
- **Library Method Available**: `ytmapi_rs::YtMusic::search_playlists()`
- **Result Type**: `SearchResultPlaylist` (enum: Featured, Community, Podcast)
- **Needs**:
  - New browser component similar to `SongSearchBrowser`
  - API function in `api.rs`
  - Message type in `messages.rs`
  - UI integration in `browser.rs`

### ❌ Album Search (Not Implemented)
- **Library Method Available**: `ytmapi_rs::YtMusic::search_albums()`
- **Result Type**: `SearchResultAlbum`
- **Needs**:
  - New browser component similar to `SongSearchBrowser`
  - API function in `api.rs`
  - Message type in `messages.rs`
  - UI integration in `browser.rs`

## Architecture

### Browser Structure
```
Browser (youtui/src/app/ui/browser.rs)
├── BrowserVariant enum
│   ├── ArtistSearch
│   ├── SongSearch
│   └── (PlaylistSearch - to be added)
│   └── (AlbumSearch - to be added)
├── artist_search_browser: ArtistSearchBrowser
├── song_search_browser: SongSearchBrowser
└── (playlist_search_browser: PlaylistSearchBrowser - to be added)
└── (album_search_browser: AlbumSearchBrowser - to be added)
```

### Component Pattern
Each search browser follows this pattern:

1. **Browser Component** (`*search.rs`)
   - Manages search UI state
   - Handles user input
   - Displays search results
   - Provides actions (play, add to playlist, etc.)

2. **API Function** (`api.rs`)
   - Wraps ytmapi-rs library calls
   - Handles retries and errors
   - Returns typed results

3. **Message Type** (`messages.rs`)
   - Defines async task message
   - Used for communication between UI and server

4. **Integration** (`browser.rs`)
   - Routes actions to correct browser variant
   - Manages switching between search types

## How Song Search Works

### 1. User Input
- User types in search box
- Presses Enter to submit
- `SongSearchBrowser::search()` is called

### 2. API Call
```rust
// In songsearch.rs
AsyncTask::new_future_chained(
    SearchSongs(search_query),
    handler,
    Some(Constraint::new_kill_same_type()),
)
```

### 3. Server Processing
```rust
// In api.rs
async fn search_songs(api: ConcurrentApi, text: String) -> Result<Vec<SearchResultSong>> {
    let query = ytmapi_rs::query::SearchQuery::new(text)
        .with_filter(ytmapi_rs::query::search::SongsFilter)
        .with_spelling_mode(ytmapi_rs::query::search::SpellingMode::ExactMatch);
    query_api_with_retry(&api, query).await
}
```

### 4. Result Handling
- Results are converted to `ListSong` format
- Displayed in table view
- User can play songs, add to playlist, etc.

## Implementation Plan for Playlist/Album Search

### Step 1: Add API Functions
Add to `youtui/src/app/server/api.rs`:
```rust
pub async fn search_playlists(api: ConcurrentApi, text: String) -> Result<Vec<SearchResultPlaylist>>
pub async fn search_albums(api: ConcurrentApi, text: String) -> Result<Vec<SearchResultAlbum>>
```

### Step 2: Add Message Types
Add to `youtui/src/app/server/messages.rs`:
```rust
#[derive(Debug)]
pub struct SearchPlaylists(pub String);
#[derive(Debug)]
pub struct SearchAlbums(pub String);
```

### Step 3: Create Browser Components
Create:
- `youtui/src/app/ui/browser/playlistsearch.rs` (similar to `songsearch.rs`)
- `youtui/src/app/ui/browser/albumsearch.rs` (similar to `songsearch.rs`)

### Step 4: Integrate into Browser
Update `youtui/src/app/ui/browser.rs`:
- Add variants to `BrowserVariant` enum
- Add browser instances
- Route actions appropriately

### Step 5: Add Keybinds
Update `youtui/src/config/keymap.rs` to add keybinds for new search types

## Key Files to Modify

1. **youtui/src/app/server/api.rs** - Add search functions
2. **youtui/src/app/server/messages.rs** - Add message types
3. **youtui/src/app/ui/browser.rs** - Integrate new browsers
4. **youtui/src/app/ui/browser/playlistsearch.rs** - New file
5. **youtui/src/app/ui/browser/albumsearch.rs** - New file
6. **youtui/src/config/keymap.rs** - Add keybinds

## Example: How to Play a Song from Search

Current flow for songs:
1. User searches → `SongSearchBrowser::search()`
2. Results displayed → `replace_song_list()`
3. User selects song → `play_song()`
4. Returns `AppCallback::AddSongsToPlaylistAndPlay`
5. App adds to playlist and plays

For playlists/albums, you'd need:
- Select playlist → Load playlist songs → Play
- Select album → Load album songs → Play

