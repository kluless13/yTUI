use super::get_sort_keybinds;
use super::shared_components::{
    BrowserSearchAction, FilterAction, FilterManager, SearchBlock, SortAction, SortManager,
};
use crate::app::component::actionhandler::{
    Action, ActionHandler, ComponentEffect, KeyRouter, Scrollable, Suggestable, TextHandler,
    YoutuiEffect,
};
use crate::app::server::{HandleApiError, SearchPlaylists};
use crate::app::ui::action::{AppAction, TextEntryAction};
use crate::app::view::{BasicConstraint, Loadable, TableView};
use crate::app::structures::Percentage;
use crate::app::{AppCallback, PlaylistQueueAction};
use crate::config::keymap::Keymap;
use crate::config::Config;
use async_callback_manager::{AsyncTask, Constraint};
use itertools::Either;
use ratatui::widgets::TableState;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use tracing::warn;
use ytmapi_rs::common::{PlaylistID, SearchSuggestion};
use ytmapi_rs::parse::SearchResultPlaylist;

pub struct PlaylistSearchBrowser {
    pub input_routing: InputRouting,
    playlist_list: Vec<PlaylistListItem>,
    cur_selected: usize,
    pub search_popped: bool,
    pub search: SearchBlock,
    pub widget_state: TableState,
    pub sort: SortManager,
    pub filter: FilterManager,
}
impl_youtui_component!(PlaylistSearchBrowser);

#[derive(Clone, Debug)]
pub struct PlaylistListItem {
    pub title: String,
    pub author: String,
    pub playlist_id: PlaylistID<'static>,
    pub info: String, // songs count or views
    pub is_featured: bool,
}

#[derive(PartialEq, Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowserPlaylistsAction {
    PlayPlaylist,
    LoadPlaylist,
}

impl Action for BrowserPlaylistsAction {
    fn context(&self) -> std::borrow::Cow<'_, str> {
        "Playlist Search Browser".into()
    }
    fn describe(&self) -> std::borrow::Cow<'_, str> {
        match self {
            BrowserPlaylistsAction::PlayPlaylist => "Play playlist",
            BrowserPlaylistsAction::LoadPlaylist => "Load playlist",
        }
        .into()
    }
}

#[derive(Default)]
pub enum InputRouting {
    List,
    #[default]
    Search,
    Filter,
    Sort,
}

impl Suggestable for PlaylistSearchBrowser {
    fn get_search_suggestions(&self) -> &[SearchSuggestion] {
        self.search.get_search_suggestions()
    }
    fn has_search_suggestions(&self) -> bool {
        self.search.has_search_suggestions()
    }
}

impl Scrollable for PlaylistSearchBrowser {
    fn increment_list(&mut self, amount: isize) {
        match self.input_routing {
            InputRouting::List => {
                self.cur_selected = self
                    .cur_selected
                    .saturating_add_signed(amount)
                    .min(self.playlist_list.len().saturating_sub(1))
            }
            InputRouting::Sort => {
                self.sort.cur = self
                    .sort
                    .cur
                    .saturating_add_signed(amount)
                    .min(self.get_sortable_columns().len().saturating_sub(1));
            }
            InputRouting::Search => warn!("Tried to increment list when in search box"),
            InputRouting::Filter => warn!("Tried to increment list when filter popup shown"),
        }
    }
    fn is_scrollable(&self) -> bool {
        matches!(self.input_routing, InputRouting::Sort | InputRouting::List)
    }
}

impl TextHandler for PlaylistSearchBrowser {
    fn is_text_handling(&self) -> bool {
        matches!(
            self.input_routing,
            InputRouting::Filter | InputRouting::Search
        )
    }
    fn get_text(&self) -> &str {
        match self.input_routing {
            InputRouting::Filter => self.filter.get_text(),
            InputRouting::Search => self.search.get_text(),
            InputRouting::List => "",
            InputRouting::Sort => "",
        }
    }
    fn replace_text(&mut self, text: impl Into<String>) {
        match self.input_routing {
            InputRouting::Search => self.search.replace_text(text),
            InputRouting::Filter => self.filter.replace_text(text),
            InputRouting::List => (),
            InputRouting::Sort => (),
        }
    }
    fn clear_text(&mut self) -> bool {
        match self.input_routing {
            InputRouting::Search => self.search.clear_text(),
            InputRouting::Filter => self.filter.clear_text(),
            InputRouting::List => false,
            InputRouting::Sort => false,
        }
    }
    fn handle_text_event_impl(
        &mut self,
        event: &crossterm::event::Event,
    ) -> Option<ComponentEffect<Self>> {
        match self.input_routing {
            InputRouting::Search => self
                .search
                .handle_text_event_impl(event)
                .map(|effect| effect.map(|this: &mut Self| &mut this.search)),
            InputRouting::Filter => self
                .filter
                .handle_text_event_impl(event)
                .map(|effect| effect.map(|this: &mut Self| &mut this.filter)),
            InputRouting::List => None,
            InputRouting::Sort => None,
        }
    }
}

impl ActionHandler<FilterAction> for PlaylistSearchBrowser {
    fn apply_action(&mut self, action: FilterAction) -> impl Into<YoutuiEffect<Self>> {
        match action {
            FilterAction::Close => self.toggle_filter(),
            FilterAction::Apply => self.apply_filter(),
            FilterAction::ClearFilter => self.clear_filter(),
        };
        AsyncTask::new_no_op()
    }
}

impl ActionHandler<SortAction> for PlaylistSearchBrowser {
    fn apply_action(&mut self, action: SortAction) -> impl Into<YoutuiEffect<Self>> {
        match action {
            SortAction::SortSelectedAsc => self.handle_sort_cur_asc(),
            SortAction::SortSelectedDesc => self.handle_sort_cur_desc(),
            SortAction::Close => self.close_sort(),
            SortAction::ClearSort => self.handle_clear_sort(),
        }
        AsyncTask::new_no_op()
    }
}

impl ActionHandler<BrowserSearchAction> for PlaylistSearchBrowser {
    fn apply_action(&mut self, action: BrowserSearchAction) -> impl Into<YoutuiEffect<Self>> {
        match action {
            BrowserSearchAction::PrevSearchSuggestion => self.search.increment_list(-1),
            BrowserSearchAction::NextSearchSuggestion => self.search.increment_list(1),
        }
        AsyncTask::new_no_op()
    }
}

impl ActionHandler<BrowserPlaylistsAction> for PlaylistSearchBrowser {
    fn apply_action(&mut self, action: BrowserPlaylistsAction) -> impl Into<YoutuiEffect<Self>> {
        match action {
            BrowserPlaylistsAction::PlayPlaylist => self.play_playlist().into(),
            BrowserPlaylistsAction::LoadPlaylist => self.load_playlist().into(),
        }
    }
}

impl KeyRouter<AppAction> for PlaylistSearchBrowser {
    fn get_all_keybinds<'a>(
        &self,
        config: &'a Config,
    ) -> impl Iterator<Item = &'a Keymap<AppAction>> + 'a {
        [
            &config.keybinds.browser_playlists,
            &config.keybinds.browser_search,
        ]
        .into_iter()
    }
    fn get_active_keybinds<'a>(
        &self,
        config: &'a Config,
    ) -> impl Iterator<Item = &'a Keymap<AppAction>> + 'a {
        match self.input_routing {
            InputRouting::List => Either::Left(std::iter::once(&config.keybinds.browser_playlists)),
            InputRouting::Search => Either::Left(std::iter::once(&config.keybinds.browser_search)),
            InputRouting::Filter => Either::Left(std::iter::once(&config.keybinds.filter)),
            InputRouting::Sort => Either::Right(get_sort_keybinds(config)),
        }
    }
}

impl Loadable for PlaylistSearchBrowser {
    fn is_loading(&self) -> bool {
        false
    }
}

impl TableView for PlaylistSearchBrowser {
    fn get_selected_item(&self) -> usize {
        self.cur_selected
    }
    fn get_state(&self) -> TableState {
        self.widget_state.clone()
    }
    fn get_title(&self) -> std::borrow::Cow<'_, str> {
        format!("Playlists - {} results", self.playlist_list.len()).into()
    }
    fn get_layout(&self) -> &[BasicConstraint] {
        &[
            BasicConstraint::Percentage(Percentage(50)),
            BasicConstraint::Percentage(Percentage(30)),
            BasicConstraint::Percentage(Percentage(20)),
        ]
    }
    fn get_highlighted_row(&self) -> Option<usize> {
        None
    }
    fn get_items(
        &self,
    ) -> Box<dyn ExactSizeIterator<Item = impl Iterator<Item = Cow<'_, str>> + '_> + '_> {
        let b = self.playlist_list.iter().map(|playlist| {
            [
                playlist.title.clone(),
                playlist.author.clone(),
                playlist.info.clone(),
            ]
            .into_iter()
            .map(Cow::Owned)
        });
        Box::new(b)
    }
    fn get_headings(&self) -> Box<dyn Iterator<Item = &'static str>> {
        Box::new(["Playlist", "Author", "Info"].into_iter())
    }
}

impl PlaylistSearchBrowser {
    pub fn new() -> Self {
        Self {
            input_routing: Default::default(),
            playlist_list: Vec::new(),
            cur_selected: 0,
            search_popped: true,
            search: Default::default(),
            widget_state: Default::default(),
            sort: Default::default(),
            filter: Default::default(),
        }
    }

    pub fn handle_text_entry_action(&mut self, action: TextEntryAction) -> ComponentEffect<Self> {
        if self.is_text_handling()
            && self.search_popped
            && matches!(self.input_routing, InputRouting::Search)
        {
            match action {
                TextEntryAction::Submit => {
                    return self.search();
                }
                TextEntryAction::Left => (),
                TextEntryAction::Right => (),
                TextEntryAction::Backspace => (),
            }
        }
        AsyncTask::new_no_op()
    }

    pub fn handle_toggle_search(&mut self) {
        if self.search_popped {
            self.search_popped = false;
            self.input_routing = InputRouting::List;
        } else {
            self.search_popped = true;
            self.input_routing = InputRouting::Search;
        }
    }

    pub fn search(&mut self) -> ComponentEffect<Self> {
        self.search_popped = false;
        self.input_routing = InputRouting::List;
        let search_query = self.search.get_text().to_string();
        self.search.clear_text();

        let handler = |this: &mut Self, results| match results {
            Ok(playlists) => {
                this.replace_playlist_list(playlists);
                AsyncTask::new_no_op()
            }
            Err(error) => AsyncTask::new_future(
                HandleApiError {
                    error,
                    message: "Error received searching playlists".to_string(),
                },
                |_, _| {},
                None,
            ),
        };
        AsyncTask::new_future_chained(
            SearchPlaylists(search_query),
            handler,
            Some(Constraint::new_kill_same_type()),
        )
    }

    pub fn replace_playlist_list(&mut self, playlists: Vec<SearchResultPlaylist>) {
        self.playlist_list = playlists
            .into_iter()
            .filter_map(|p| match p {
                SearchResultPlaylist::Featured(f) => Some(PlaylistListItem {
                    title: f.title,
                    author: f.author,
                    playlist_id: f.playlist_id,
                    info: f.songs,
                    is_featured: true,
                }),
                SearchResultPlaylist::Community(c) => Some(PlaylistListItem {
                    title: c.title,
                    author: c.author,
                    playlist_id: c.playlist_id,
                    info: c.views,
                    is_featured: false,
                }),
                SearchResultPlaylist::Podcast(_) => None, // Skip podcasts for now
                _ => None,
            })
            .collect();
        self.cur_selected = 0;
    }

    pub fn load_playlist(&mut self) -> impl Into<YoutuiEffect<Self>> {
        let Some(playlist) = self.playlist_list.get(self.cur_selected) else {
            return (AsyncTask::new_no_op(), None);
        };
        (
            AsyncTask::new_no_op(),
            Some(AppCallback::QueuePlaylist {
                playlist_id: playlist.playlist_id.clone(),
                action: PlaylistQueueAction::AddToPlaylist,
            }),
        )
    }

    pub fn play_playlist(&mut self) -> impl Into<YoutuiEffect<Self>> {
        let Some(playlist) = self.playlist_list.get(self.cur_selected) else {
            return (AsyncTask::new_no_op(), None);
        };
        (
            AsyncTask::new_no_op(),
            Some(AppCallback::QueuePlaylist {
                playlist_id: playlist.playlist_id.clone(),
                action: PlaylistQueueAction::Play,
            }),
        )
    }

    pub fn toggle_filter(&mut self) {
        let shown = self.filter.shown;
        if !shown {
            self.filter.filter_text.clear();
            self.input_routing = InputRouting::Filter;
        } else {
            self.input_routing = InputRouting::List;
        }
        self.filter.shown = !shown;
    }

    pub fn apply_filter(&mut self) {
        // TODO: Implement filtering
        self.filter.shown = false;
        self.input_routing = InputRouting::List;
    }

    pub fn clear_filter(&mut self) {
        self.filter.shown = false;
        self.input_routing = InputRouting::List;
    }

    pub fn close_sort(&mut self) {
        self.sort.shown = false;
        self.input_routing = InputRouting::List;
    }

    pub fn handle_sort_cur_asc(&mut self) {
        // TODO: Implement sorting
        self.close_sort();
    }

    pub fn handle_sort_cur_desc(&mut self) {
        // TODO: Implement sorting
        self.close_sort();
    }

    pub fn handle_clear_sort(&mut self) {
        self.close_sort();
    }

    fn get_sortable_columns(&self) -> &[usize] {
        &[0, 1]
    }
}

