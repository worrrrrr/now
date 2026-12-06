use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router as AxumRouter};
use now_agent::{Options, Router};
use now_context::{Context, Domain};
use now_db::{Profile, Store};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

struct ServerState {
    store: Mutex<Store>,
}

type Shared = Arc<ServerState>;

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

#[derive(Debug, Deserialize)]
struct AskRequest {
    input: String,
    #[serde(default)]
    session: Option<String>,
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
}

#[derive(Debug, Serialize)]
struct AskResponse {
    session: String,
    status: u8,
    route: Value,
    answer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    profile: Option<Profile>,
}

#[derive(Debug, Deserialize)]
struct PlaceRequest {
    session: String,
    query: String,
}

#[derive(Debug, Deserialize)]
struct SessionQuery {
    #[serde(default = "default_session")]
    session: String,
}

#[derive(Debug, Deserialize)]
struct TurnsQuery {
    #[serde(default = "default_limit")]
    limit: u32,
}

fn default_session() -> String {
    "default".to_string()
}

fn default_limit() -> u32 {
    100
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = std::env::var("NOW_DB").unwrap_or_else(|_| ".now/now.db".to_string());
    let store = Store::open(&db_path)?;
    let port: u16 = std::env::var("NOW_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8787);
    let static_dir = std::env::var("NOW_WEB_DIR").unwrap_or_else(|_| "apps/web/build".to_string());
    std::thread::spawn(now_geo::warm);
    let state = Arc::new(ServerState {
        store: Mutex::new(store),
    });

    let index = PathBuf::from(&static_dir).join("index.html");
    let static_files = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index));

    let app = AxumRouter::new()
        .route("/api/health", get(health))
        .route("/api/tools", get(tools))
        .route("/api/sessions", get(sessions).post(create_session))
        .route("/api/sessions/{session}/turns", get(turns))
        .route("/api/profile", get(profile))
        .route("/api/place", post(place))
        .route("/api/ask", post(ask))
        .fallback_service(static_files)
        .layer(CorsLayer::permissive())
        .with_state(state);

    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("now-server listening on http://{address}  db={db_path}  web={static_dir}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<Value> {
    Json(json!({ "ok": true, "engine": "now" }))
}

async fn tools() -> Json<Value> {
    let registry = now_command::Registry::builtin();
    let tools = registry
        .list()
        .into_iter()
        .map(|(name, summary)| {
            let domain = name.split('.').next().unwrap_or("tool");
            json!({ "name": name, "summary": summary, "domain": domain })
        })
        .collect::<Vec<_>>();
    Json(json!(tools))
}

async fn sessions(State(state): State<Shared>) -> Result<Json<Value>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;
    let sessions = store.sessions().map_err(ApiError::internal)?;
    Ok(Json(json!(sessions)))
}

async fn create_session(State(state): State<Shared>) -> Result<Json<Value>, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;
    let session = store.new_session().map_err(ApiError::internal)?;
    Ok(Json(json!({ "id": session })))
}

async fn turns(
    State(state): State<Shared>,
    Path(session): Path<String>,
    Query(query): Query<TurnsQuery>,
) -> Result<Json<Value>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;
    let turns = store
        .history(&session, query.limit.clamp(1, 500))
        .map_err(ApiError::internal)?;
    Ok(Json(json!({ "session": session, "turns": turns })))
}

async fn profile(
    State(state): State<Shared>,
    Query(query): Query<SessionQuery>,
) -> Result<Json<Value>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;
    let profile = store.profile(&query.session).map_err(ApiError::internal)?;
    Ok(Json(
        json!({ "session": query.session, "profile": profile }),
    ))
}

async fn place(
    State(state): State<Shared>,
    Json(request): Json<PlaceRequest>,
) -> Result<Json<Profile>, ApiError> {
    let resolved = now_geo::resolve(&request.query)
        .map_err(|error| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    let profile = Profile {
        place: resolved.label(),
        timezone: resolved.timezone,
        latitude: resolved.latitude,
        longitude: resolved.longitude,
    };
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;
    store
        .save_profile(&request.session, &profile)
        .map_err(ApiError::internal)?;
    Ok(Json(profile))
}

async fn ask(
    State(state): State<Shared>,
    Json(request): Json<AskRequest>,
) -> Result<Json<AskResponse>, ApiError> {
    let input = request.input.trim().to_string();
    if input.is_empty() {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "input is empty"));
    }
    let session = request.session.unwrap_or_else(default_session);
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::internal("database lock"))?;

    let mut profile = store.profile(&session).map_err(ApiError::internal)?;
    if let Some(query) = &request.place {
        let resolved = now_geo::resolve(query)
            .map_err(|error| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
        let saved = Profile {
            place: resolved.label(),
            timezone: resolved.timezone,
            latitude: resolved.latitude,
            longitude: resolved.longitude,
        };
        store
            .save_profile(&session, &saved)
            .map_err(ApiError::internal)?;
        profile = Some(saved);
    }

    let options = match &profile {
        Some(profile) => Options {
            timezone: request
                .timezone
                .clone()
                .or_else(|| Some(profile.timezone.clone())),
            latitude: request.latitude.or(Some(profile.latitude)),
            longitude: request.longitude.or(Some(profile.longitude)),
            place: Some(profile.place.clone()),
        },
        None => Options {
            timezone: request.timezone.clone(),
            latitude: request.latitude,
            longitude: request.longitude,
            place: request.place.clone(),
        },
    };
    let context = Context {
        last_domain: store
            .last_domain(&session)
            .map_err(ApiError::internal)?
            .and_then(|domain| Domain::parse(&domain)),
        session: Some(session.clone()),
    };

    let router = Router::new();
    let outcome = router.answer(&input, &context, &options);
    let route = outcome.route_json();
    let answer = outcome.answer();
    let status = outcome.status_code();
    store
        .record(&session, &input, &route.to_string(), &answer)
        .map_err(ApiError::internal)?;

    Ok(Json(AskResponse {
        session,
        status,
        route,
        answer,
        profile,
    }))
}
