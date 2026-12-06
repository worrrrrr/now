//! Desktop application state, independent of egui so it can be tested headlessly.

use std::path::PathBuf;

use now_agent::{Options, Router};
use now_context::{Context, Domain};
use now_db::{Profile, Store, Turn};

#[derive(Debug, Clone)]
pub struct TurnView {
    pub seq: i64,
    pub input: String,
    pub answer: String,
    pub route: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct SessionView {
    pub id: String,
    pub turns: i64,
}

pub struct AppState {
    pub router: Router,
    store: Option<Store>,
    pub session: String,
    pub sessions: Vec<SessionView>,
    pub turns: Vec<TurnView>,
    pub input: String,
    pub place: Option<Profile>,
    pub place_input: String,
    pub last_route: Option<serde_json::Value>,
    pub last_line: String,
    pub last_status: u8,
    pub notice: Option<String>,
    next_seq: i64,
}

impl AppState {
    pub fn new() -> Self {
        let path = PathBuf::from(".now/desktop.db");
        match Store::open(&path) {
            Ok(store) => Self::with_store(store),
            Err(error) => {
                let mut state = Self::empty();
                state.notice = Some(format!("database unavailable: {error}"));
                state
            }
        }
    }

    pub fn with_store(store: Store) -> Self {
        let mut state = Self::empty();
        state.store = Some(store);
        state.reload();
        state
    }

    fn empty() -> Self {
        Self {
            router: Router::new(),
            store: None,
            session: "desktop".to_string(),
            sessions: Vec::new(),
            turns: Vec::new(),
            input: String::new(),
            place: None,
            place_input: String::new(),
            last_route: None,
            last_line: "ready".to_string(),
            last_status: 0,
            notice: None,
            next_seq: 1,
        }
    }

    pub fn reload(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        self.sessions = store
            .sessions()
            .map(|sessions| {
                sessions
                    .into_iter()
                    .map(|session| SessionView {
                        id: session.id,
                        turns: session.turns,
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.place = store.profile(&self.session).ok().flatten();
        self.place_input = self
            .place
            .as_ref()
            .map(|profile| profile.place.clone())
            .unwrap_or_default();
        self.turns = store
            .history(&self.session, 100)
            .map(|turns| turns.into_iter().map(turn_view).collect())
            .unwrap_or_default();
        self.next_seq = self.turns.last().map(|turn| turn.seq + 1).unwrap_or(1);
        match self.turns.last() {
            Some(last) => {
                let tool = last
                    .route
                    .pointer("/tool")
                    .and_then(|value| value.as_str())
                    .unwrap_or("—");
                let confidence = last
                    .route
                    .pointer("/confidence")
                    .and_then(|value| value.as_u64())
                    .unwrap_or(0);
                self.last_line = format!("{tool} · confidence {confidence}");
                self.last_status = u8::from(last.route.get("decision").is_some()) * 2;
                self.last_route = Some(last.route.clone());
            }
            None => {
                self.last_line = "ready".to_string();
                self.last_status = 0;
                self.last_route = None;
            }
        }
    }

    pub fn switch_session(&mut self, session: impl Into<String>) {
        self.session = session.into();
        self.reload();
    }

    pub fn new_session(&mut self) {
        let mut index = self.sessions.len() + 1;
        loop {
            let candidate = format!("session-{index}");
            if !self.sessions.iter().any(|session| session.id == candidate) {
                self.switch_session(candidate);
                return;
            }
            index += 1;
        }
    }

    pub fn set_place(&mut self, query: &str) -> bool {
        match now_geo::resolve(query) {
            Ok(place) => {
                let profile = Profile {
                    place: place.label(),
                    timezone: place.timezone,
                    latitude: place.latitude,
                    longitude: place.longitude,
                };
                self.place = Some(profile.clone());
                self.place_input = profile.place.clone();
                self.notice = None;
                if let Some(store) = &mut self.store
                    && let Err(error) = store.save_profile(&self.session, &profile)
                {
                    self.notice = Some(format!("could not save place: {error}"));
                }
                true
            }
            Err(error) => {
                self.notice = Some(error.to_string());
                false
            }
        }
    }

    pub fn submit(&mut self) {
        let input = self.input.trim().to_string();
        if input.is_empty() {
            return;
        }
        let options = self.options();
        let context = Context {
            last_domain: self
                .store
                .as_ref()
                .and_then(|store| store.last_domain(&self.session).ok().flatten())
                .and_then(|domain| Domain::parse(&domain)),
            session: Some(self.session.clone()),
        };
        let outcome = self.router.answer(&input, &context, &options);
        let answer = outcome.answer();
        let route = outcome.route_json();
        let line = outcome.route_line();
        let status = outcome.status_code();

        let mut seq = self.next_seq;
        if let Some(store) = &mut self.store {
            match store.record(&self.session, &input, &route.to_string(), &answer) {
                Ok(turn) => seq = turn.seq,
                Err(error) => self.notice = Some(format!("could not save turn: {error}")),
            }
        }
        self.next_seq = seq + 1;
        self.turns.push(TurnView {
            seq,
            input: input.clone(),
            answer,
            route: route.clone(),
            created_at: String::new(),
        });
        self.last_route = Some(route);
        self.last_line = line;
        self.last_status = status;
        self.input.clear();
        if let Some(store) = &self.store {
            self.sessions = store
                .sessions()
                .map(|sessions| {
                    sessions
                        .into_iter()
                        .map(|session| SessionView {
                            id: session.id,
                            turns: session.turns,
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
    }

    pub fn options(&self) -> Options {
        match &self.place {
            Some(profile) => Options {
                timezone: Some(profile.timezone.clone()),
                latitude: Some(profile.latitude),
                longitude: Some(profile.longitude),
                place: Some(profile.place.clone()),
            },
            None => Options::default(),
        }
    }

    pub fn place_summary(&self) -> String {
        match &self.place {
            Some(profile) => format!(
                "{}\n{:.4}, {:.4}\n{}",
                profile.place, profile.latitude, profile.longitude, profile.timezone
            ),
            None => "No birthplace saved".to_string(),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

fn turn_view(turn: Turn) -> TurnView {
    TurnView {
        seq: turn.seq,
        input: turn.input,
        answer: turn.output,
        route: serde_json::from_str(&turn.route).unwrap_or(serde_json::Value::Null),
        created_at: turn.created_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        AppState::with_store(Store::memory().expect("memory store"))
    }

    #[test]
    fn submits_calc_without_a_model() {
        let mut state = state();
        state.input = "แก้สมการ x^2 - 5*x + 6 = 0".to_string();
        state.submit();
        assert_eq!(state.turns.len(), 1);
        assert_eq!(state.turns[0].answer, "2, 3");
        assert_eq!(state.last_status, 0);
        assert!(state.last_line.contains("calc.solve"));
    }

    #[test]
    fn place_resolution_feeds_astro() {
        let mut state = state();
        assert!(state.set_place("Bangkok"));
        assert!(state.place.is_some());
        state.input = "ดูดวง 1992-08-08 16:49".to_string();
        state.submit();
        assert!(state.turns[0].answer.contains("\"sign\": \"Leo\""));
        assert_eq!(state.last_status, 0);
    }

    #[test]
    fn turns_reload_from_the_store() {
        let mut state = state();
        state.input = "2 + 2".to_string();
        state.submit();
        state.reload();
        assert_eq!(state.turns.len(), 1);
        assert_eq!(state.turns[0].answer, "4");
    }

    #[test]
    fn reload_restores_the_last_route() {
        let mut state = state();
        state.input = "2 + 2".to_string();
        state.submit();
        state.reload();
        assert!(state.last_route.is_some());
        assert!(state.last_line.contains("calc.simplify"));
    }

    #[test]
    fn unknown_place_sets_a_notice() {
        let mut state = state();
        assert!(!state.set_place("Nowhereville"));
        assert!(state.notice.unwrap().contains("unknown place"));
    }
}
