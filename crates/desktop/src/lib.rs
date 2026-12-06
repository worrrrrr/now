//! Desktop application state, independent of egui so it can be tested headlessly.

pub mod app;

use now_agent::{Options, Router};
use now_context::{Context, Domain};
use now_db::{AgentInfo, Profile, ProjectInfo, Store, Turn};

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
    pub project_id: String,
    pub agent_id: String,
    pub title: String,
    pub turns: i64,
}

pub struct AppState {
    pub router: Router,
    store: Option<Store>,
    pub projects: Vec<ProjectInfo>,
    pub agents: Vec<AgentInfo>,
    pub project_id: String,
    pub agent_id: String,
    pub project_name: String,
    pub project_instructions: String,
    pub agent_name: String,
    pub agent_model: String,
    pub agent_instructions: String,
    pub agent_tools: Vec<String>,
    pub chat_title_input: String,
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
        match Store::open_default() {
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
            projects: Vec::new(),
            agents: Vec::new(),
            project_id: String::new(),
            agent_id: String::new(),
            project_name: String::new(),
            project_instructions: String::new(),
            agent_name: String::new(),
            agent_model: String::new(),
            agent_instructions: String::new(),
            agent_tools: Vec::new(),
            chat_title_input: String::new(),
            session: String::new(),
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

        self.projects = store.projects().unwrap_or_default();
        if self.projects.is_empty() {
            self.project_id.clear();
        } else if !self
            .projects
            .iter()
            .any(|project| project.id == self.project_id)
        {
            self.project_id = self.projects[0].id.clone();
        }

        self.agents = if self.project_id.is_empty() {
            Vec::new()
        } else {
            store.agents(&self.project_id).unwrap_or_default()
        };

        self.sessions = store
            .sessions()
            .map(|sessions| {
                sessions
                    .into_iter()
                    .map(|session| SessionView {
                        id: session.id,
                        project_id: session.project_id,
                        agent_id: session.agent_id,
                        title: session.title,
                        turns: session.turns,
                    })
                    .collect()
            })
            .unwrap_or_default();

        if let Some(chat) = self
            .sessions
            .iter()
            .find(|session| session.id == self.session)
        {
            self.project_id = chat.project_id.clone();
            self.agent_id = chat.agent_id.clone();
        } else {
            self.session = self
                .sessions
                .iter()
                .rfind(|session| session.project_id == self.project_id)
                .map(|session| session.id.clone())
                .unwrap_or_default();
            if let Some(chat) = self
                .sessions
                .iter()
                .find(|session| session.id == self.session)
            {
                self.agent_id = chat.agent_id.clone();
            }
        }

        if self.agents.is_empty() {
            self.agent_id.clear();
        } else if !self.agents.iter().any(|agent| agent.id == self.agent_id) {
            self.agent_id = self.agents[0].id.clone();
        }
        let current = self
            .agents
            .iter()
            .find(|agent| agent.id == self.agent_id)
            .cloned();
        self.project_name = self
            .current_project()
            .map(|project| project.name.clone())
            .unwrap_or_default();
        self.project_instructions = self
            .current_project()
            .map(|project| project.instructions.clone())
            .unwrap_or_default();
        self.agent_name = current
            .as_ref()
            .map(|agent| agent.name.clone())
            .unwrap_or_default();
        self.agent_model = current
            .as_ref()
            .map(|agent| agent.model.clone())
            .unwrap_or_default();
        self.agent_instructions = current
            .as_ref()
            .map(|agent| agent.instructions.clone())
            .unwrap_or_default();
        self.agent_tools = current.map(|agent| agent.tools).unwrap_or_default();
        self.chat_title_input = self.chat_title();

        self.place = if self.session.is_empty() {
            None
        } else {
            store.profile(&self.session).ok().flatten()
        };
        self.place_input = self
            .place
            .as_ref()
            .map(|profile| profile.place.clone())
            .unwrap_or_default();

        self.turns = if self.session.is_empty() {
            Vec::new()
        } else {
            store
                .history(&self.session, 100)
                .map(|turns| turns.into_iter().map(turn_view).collect())
                .unwrap_or_default()
        };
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
                let direct = last
                    .route
                    .pointer("/execution")
                    .and_then(|value| value.as_str());
                self.last_line = match direct {
                    Some("direct") => format!("{tool} · direct · {confidence}"),
                    _ => format!("{tool} · confidence {confidence}"),
                };
                self.last_status = if last.route.get("decision").is_some() {
                    2
                } else if last.answer.trim_start().starts_with("error:") {
                    1
                } else {
                    0
                };
                self.last_route = Some(last.route.clone());
            }
            None => {
                self.last_line = "ready".to_string();
                self.last_status = 0;
                self.last_route = None;
            }
        }
    }

    pub fn current_agent(&self) -> Option<&AgentInfo> {
        self.agents.iter().find(|agent| agent.id == self.agent_id)
    }

    pub fn chat_title(&self) -> String {
        self.sessions
            .iter()
            .find(|session| session.id == self.session)
            .map(|session| session.title.clone())
            .filter(|title| !title.is_empty() && title != "Chat")
            .unwrap_or_else(|| {
                if self.session.is_empty() {
                    "New chat".to_string()
                } else {
                    self.session.clone()
                }
            })
    }

    pub fn current_project(&self) -> Option<&ProjectInfo> {
        self.projects
            .iter()
            .find(|project| project.id == self.project_id)
    }

    pub fn sessions_for_project(&self) -> Vec<&SessionView> {
        self.sessions
            .iter()
            .filter(|session| session.project_id == self.project_id)
            .collect()
    }

    pub fn switch_session(&mut self, session: impl Into<String>) {
        self.session = session.into();
        self.reload();
    }

    pub fn switch_project(&mut self, project: impl Into<String>) {
        self.project_id = project.into();
        self.session.clear();
        self.agent_id.clear();
        self.reload();
    }

    pub fn switch_agent(&mut self, agent: impl Into<String>) {
        let agent = agent.into();
        self.agent_id = agent.clone();
        if let (Some(store), false) = (&mut self.store, self.session.is_empty())
            && let Err(error) = store.set_chat_agent(&self.session, &agent)
        {
            self.notice = Some(format!("could not bind agent: {error}"));
        }
        self.reload();
    }

    pub fn create_project(&mut self) {
        let Some(store) = &mut self.store else {
            return;
        };
        let name = format!("Project {}", self.projects.len() + 1);
        match store.create_project(&name, "") {
            Ok(project) => {
                self.project_id = project.id;
                self.session.clear();
                self.agent_id.clear();
                self.reload();
                self.create_agent();
            }
            Err(error) => self.notice = Some(format!("could not create project: {error}")),
        }
    }

    pub fn create_agent(&mut self) {
        let Some(store) = &mut self.store else {
            return;
        };
        let name = format!("Agent {}", self.agents.len() + 1);
        match store.create_agent(&self.project_id, &name, "lfm3:1.7b", &["*".to_string()]) {
            Ok(agent) => {
                self.agent_id = agent.id.clone();
                if !self.session.is_empty()
                    && let Err(error) = store.set_chat_agent(&self.session, &agent.id)
                {
                    self.notice = Some(format!("could not bind agent: {error}"));
                }
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not create agent: {error}")),
        }
    }

    pub fn save_project(&mut self) {
        if self.project_name.trim().is_empty() {
            self.notice = Some("Project name cannot be empty.".to_string());
            return;
        }
        let Some(store) = &mut self.store else {
            return;
        };
        match store.update_project(
            &self.project_id,
            self.project_name.trim(),
            &self.project_instructions,
        ) {
            Ok(()) => {
                self.notice = Some("Project saved".to_string());
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not save project: {error}")),
        }
    }

    pub fn delete_project(&mut self) {
        let Some(store) = &mut self.store else {
            return;
        };
        match store.delete_project(&self.project_id) {
            Ok(true) => {
                self.session.clear();
                self.project_id.clear();
                self.notice = Some("Project deleted".to_string());
                self.reload();
            }
            Ok(false) => self.notice = Some("Keep at least one project.".to_string()),
            Err(error) => self.notice = Some(format!("could not delete project: {error}")),
        }
    }

    pub fn save_agent(&mut self) {
        if self.agent_name.trim().is_empty() {
            self.notice = Some("Agent name cannot be empty.".to_string());
            return;
        }
        let Some(agent) = self.current_agent().cloned() else {
            return;
        };
        let Some(store) = &mut self.store else {
            return;
        };
        match store.update_agent_full(
            &agent.id,
            self.agent_name.trim(),
            self.agent_model.trim(),
            &self.agent_instructions,
            &self.agent_tools,
        ) {
            Ok(()) => {
                self.notice = Some("Agent saved".to_string());
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not save agent: {error}")),
        }
    }

    pub fn delete_agent(&mut self) {
        let Some(store) = &mut self.store else {
            return;
        };
        match store.delete_agent(&self.agent_id) {
            Ok(true) => {
                self.notice = Some("Agent deleted".to_string());
                self.agent_id.clear();
                self.reload();
            }
            Ok(false) => self.notice = Some("Keep at least one agent per project.".to_string()),
            Err(error) => self.notice = Some(format!("could not delete agent: {error}")),
        }
    }

    pub fn save_chat_title(&mut self) {
        if self.session.is_empty() {
            return;
        }
        let Some(store) = &mut self.store else {
            return;
        };
        let title = self.chat_title_input.trim();
        if title.is_empty() {
            self.notice = Some("Chat title cannot be empty.".to_string());
            return;
        }
        match store.rename_chat(&self.session, title) {
            Ok(()) => {
                self.notice = Some("Chat saved".to_string());
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not save chat: {error}")),
        }
    }

    pub fn delete_chat(&mut self) {
        if self.session.is_empty() {
            return;
        }
        let Some(store) = &mut self.store else {
            return;
        };
        match store.delete_chat(&self.session) {
            Ok(()) => {
                self.notice = Some("Chat deleted".to_string());
                self.session.clear();
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not delete chat: {error}")),
        }
    }

    pub fn new_session(&mut self) {
        let Some(store) = &mut self.store else {
            return;
        };
        if self.project_id.is_empty() || self.agent_id.is_empty() {
            self.notice = Some("Select a project and agent first.".to_string());
            return;
        }
        match store.create_chat(&self.project_id, &self.agent_id, "New chat") {
            Ok(id) => {
                self.session = id;
                self.input.clear();
                self.reload();
            }
            Err(error) => self.notice = Some(format!("could not create chat: {error}")),
        }
    }

    fn ensure_chat(&mut self) -> bool {
        if !self.session.is_empty()
            && self
                .sessions
                .iter()
                .any(|session| session.id == self.session)
        {
            return true;
        }
        if self.project_id.is_empty() || self.agent_id.is_empty() {
            self.notice = Some("Select a project and agent first.".to_string());
            return false;
        }
        self.new_session();
        !self.session.is_empty()
    }

    pub fn set_place(&mut self, query: &str) -> bool {
        match now_geo::resolve(query) {
            Ok(place) => {
                if !self.ensure_chat() {
                    return false;
                }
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
        if input.is_empty() || !self.ensure_chat() {
            return;
        }
        let tools = self.current_agent().map(|agent| agent.tools.clone());
        let options = self.options();
        let context = Context {
            last_domain: self
                .store
                .as_ref()
                .and_then(|store| store.last_domain(&self.session).ok().flatten())
                .and_then(|domain| Domain::parse(&domain)),
            session: Some(self.session.clone()),
        };
        let outcome = self
            .router
            .answer_with_tools(&input, &context, &options, tools.as_deref());
        let answer = outcome.answer();
        let route = outcome.route_json();
        let seq = if let Some(store) = &mut self.store {
            match store.record(&self.session, &input, &route.to_string(), &answer) {
                Ok(turn) => {
                    if turn.seq == 1 {
                        let title = short_title(&input);
                        if let Err(error) = store.set_chat_title(&self.session, &title) {
                            self.notice = Some(format!("could not title chat: {error}"));
                        }
                    }
                    turn.seq
                }
                Err(error) => {
                    self.notice = Some(format!("could not save turn: {error}"));
                    self.next_seq
                }
            }
        } else {
            self.next_seq
        };
        self.next_seq = seq + 1;
        self.input.clear();
        self.reload();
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
                "{}
{:.4}, {:.4}
{}",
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

fn short_title(input: &str) -> String {
    let mut title: String = input.chars().take(48).collect();
    if input.chars().count() > 48 {
        title.push('…');
    }
    title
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
        assert_eq!(state.project_id, "now");
        assert_eq!(state.agent_id, "direct");
        state.input = "แก้สมการ x^2 - 5*x + 6 = 0".to_string();
        state.submit();
        assert_eq!(state.turns.len(), 1);
        assert_eq!(state.turns[0].answer, "2, 3");
        assert_eq!(state.last_status, 0);
        assert!(state.last_line.contains("calc.solve"));
        assert_eq!(state.sessions.len(), 1);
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
    fn project_and_agent_scope_a_chat() {
        let mut state = state();
        state.create_project();
        assert_eq!(state.projects.len(), 2);
        let project = state.project_id.clone();
        assert_eq!(state.agents.len(), 1);
        assert_eq!(state.session, "");
        state.input = "2 + 2".to_string();
        state.submit();
        assert!(!state.session.is_empty());
        let chat = state.sessions.first().unwrap();
        assert_eq!(chat.project_id, project);
        assert_eq!(chat.agent_id, state.agent_id);
        assert_eq!(chat.title, "2 + 2");
        assert_eq!(chat.turns, 1);
    }

    #[test]
    fn agent_tool_allowlist_is_enforced() {
        let mut state = state();
        let agent = state.current_agent().cloned().unwrap();
        state
            .store
            .as_mut()
            .unwrap()
            .update_agent(&agent.id, "", &["astro.*".to_string()])
            .unwrap();
        state.reload();
        state.input = "2 + 2".to_string();
        state.submit();
        assert_eq!(state.last_status, 1);
        assert!(state.turns[0].answer.contains("not enabled"));
    }

    #[test]
    fn project_agent_and_chat_crud_round_trip() {
        let mut state = state();
        state.create_project();
        assert_eq!(state.projects.len(), 2);
        assert_eq!(state.agents.len(), 1);

        state.project_name = "Work".to_string();
        state.project_instructions = "Work context".to_string();
        state.save_project();
        assert_eq!(state.current_project().unwrap().name, "Work");

        state.agent_name = "Analyst".to_string();
        state.agent_model = "model-x".to_string();
        state.agent_instructions = "Be exact.".to_string();
        state.save_agent();
        assert_eq!(state.current_agent().unwrap().name, "Analyst");

        state.input = "draft".to_string();
        state.new_session();
        assert!(
            state.input.is_empty(),
            "a new chat starts with an empty draft"
        );
        let chat = state.session.clone();
        assert!(!chat.is_empty());
        state.input = "2 + 2".to_string();
        state.submit();
        state.chat_title_input = "Renamed".to_string();
        state.save_chat_title();
        assert_eq!(state.chat_title(), "Renamed");

        state.delete_chat();
        assert!(state.sessions.iter().all(|session| session.id != chat));
        state.delete_project();
        assert_eq!(state.projects.len(), 1);
        state.delete_project();
        assert!(
            state
                .notice
                .as_ref()
                .unwrap()
                .contains("at least one project")
        );
        state.delete_agent();
        assert!(
            state
                .notice
                .as_ref()
                .unwrap()
                .contains("at least one agent")
        );
    }

    #[test]
    fn agent_instructions_and_tools_persist() {
        let mut state = state();
        state.agent_instructions = "Prefer exact results.".to_string();
        state.agent_tools = vec!["calc.*".to_string()];
        state.save_agent();
        state.reload();
        let agent = state.current_agent().unwrap();
        assert_eq!(agent.instructions, "Prefer exact results.");
        assert_eq!(agent.tools, vec!["calc.*".to_string()]);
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
