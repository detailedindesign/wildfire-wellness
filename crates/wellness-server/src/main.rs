//! Native Axum server for the Wildfire Wellness package.

use std::{env, net::SocketAddr};

use anyhow::{Context, ensure};
use axum::{
    Form, Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{delete, get, post},
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::info;
use wildfire_wellness_core::{
    CheckInInput, GoalInput, JournalEntryInput, PRODUCT_LABEL, PRODUCT_NAME, SourceManifest,
    WellnessReadingInput, validate_source_manifest,
};
use wildfire_wellness_storage::{DEMO_PROFILE, WellnessStore};

/// Launches the local wellness server.
#[derive(Debug, Parser)]
#[command(
    name = "wildfire-wellness-server",
    version,
    about = "Run the Wildfire Wellness package."
)]
struct Args {
    /// Database URL. The default is a local SQLite file.
    #[arg(
        long,
        env = "WILDFIRE_WELLNESS_DATABASE_URL",
        default_value = "sqlite://wildfire-wellness.db?mode=rwc"
    )]
    database_url: String,
    /// Local bind address. Only loopback addresses are accepted.
    #[arg(long, env = "WILDFIRE_WELLNESS_BIND", default_value = "127.0.0.1:3000")]
    bind: SocketAddr,
    /// Seed a small synthetic local data set at startup.
    #[arg(long)]
    seed_demo: bool,
}

/// Shared application state.
#[derive(Clone, Debug)]
struct AppState {
    store: WellnessStore,
}

/// A compact public health response.
#[derive(Serialize)]
struct HealthResponse {
    product: &'static str,
    label: &'static str,
    status: &'static str,
}

/// URL-form input for a journal entry.
#[derive(Deserialize)]
struct JournalForm {
    entry: String,
}

/// URL-form input for a voluntary check-in.
#[derive(Deserialize)]
struct CheckInForm {
    label: String,
    #[serde(default)]
    note: String,
}

/// URL-form input for a routine or goal.
#[derive(Deserialize)]
struct GoalForm {
    title: String,
}

/// Application errors safe to display to a local user.
#[derive(Debug)]
struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn bad_request(error: impl std::fmt::Display) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: error.to_string(),
        }
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        tracing::error!(error = %error, "request failed");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "Unable to complete the local request.".to_owned(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            env::var("RUST_LOG")
                .unwrap_or_else(|_| "wildfire_wellness_server=info,tower_http=info".to_owned()),
        )
        .init();

    let args = Args::parse();
    require_loopback_bind(args.bind)?;
    require_local_sqlite(&args.database_url)?;
    let store = WellnessStore::connect(&args.database_url)
        .await
        .with_context(|| "unable to open the configured local data store")?;
    if args.seed_demo {
        store
            .seed_demo()
            .await
            .context("unable to seed synthetic demo data")?;
    }
    let state = AppState { store };

    let app = build_app(state);

    let listener = tokio::net::TcpListener::bind(args.bind).await?;
    info!(address = %args.bind, product = PRODUCT_NAME, label = PRODUCT_LABEL, "server started");
    axum::serve(listener, app).await?;
    Ok(())
}

fn require_loopback_bind(bind: SocketAddr) -> anyhow::Result<()> {
    ensure!(
        bind.ip().is_loopback(),
        "Wildfire Wellness only supports loopback bind addresses."
    );
    Ok(())
}

fn require_local_sqlite(database_url: &str) -> anyhow::Result<()> {
    ensure!(
        database_url.starts_with("sqlite:"),
        "Wildfire Wellness only supports local SQLite database URLs."
    );
    Ok(())
}

fn build_app(state: AppState) -> Router {
    let api = Router::new()
        .route("/journal", post(add_journal))
        .route("/check-ins", post(add_check_in))
        .route("/goals", post(add_goal))
        .route("/readings", get(list_readings).post(import_reading))
        .route("/trends", get(list_descriptive_trends))
        .route("/source-manifest", post(validate_manifest))
        .route("/export", get(export_profile))
        .route(
            "/data",
            delete(delete_profile_data).post(delete_profile_data_from_form),
        )
        .fallback(api_not_found);

    Router::new()
        .route("/health", get(health))
        .nest("/api", api)
        .nest_service("/assets", ServeDir::new("public/assets"))
        .fallback(leptos_axum::render_app_to_stream(
            wildfire_wellness_web::App,
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        product: PRODUCT_NAME,
        label: PRODUCT_LABEL,
        status: "ok",
    })
}

async fn add_journal(
    State(state): State<AppState>,
    Form(form): Form<JournalForm>,
) -> Result<Redirect, AppError> {
    state
        .store
        .add_journal(DEMO_PROFILE, JournalEntryInput { entry: form.entry })
        .await
        .map_err(AppError::bad_request)?;
    Ok(Redirect::to("/?saved=journal"))
}

async fn add_check_in(
    State(state): State<AppState>,
    Form(form): Form<CheckInForm>,
) -> Result<Redirect, AppError> {
    state
        .store
        .add_check_in(
            DEMO_PROFILE,
            CheckInInput {
                label: form.label,
                note: form.note,
            },
        )
        .await
        .map_err(AppError::bad_request)?;
    Ok(Redirect::to("/?saved=check-in"))
}

async fn add_goal(
    State(state): State<AppState>,
    Form(form): Form<GoalForm>,
) -> Result<Redirect, AppError> {
    state
        .store
        .add_goal(DEMO_PROFILE, GoalInput { title: form.title })
        .await
        .map_err(AppError::bad_request)?;
    Ok(Redirect::to("/?saved=goal"))
}

async fn list_readings(
    State(state): State<AppState>,
) -> Result<Json<Vec<wildfire_wellness_core::WellnessReading>>, AppError> {
    state
        .store
        .readings(DEMO_PROFILE)
        .await
        .map(Json)
        .map_err(AppError::internal)
}

async fn import_reading(
    State(state): State<AppState>,
    Json(input): Json<WellnessReadingInput>,
) -> Result<(StatusCode, Json<wildfire_wellness_core::WellnessReading>), AppError> {
    let reading = state
        .store
        .import_reading(DEMO_PROFILE, input)
        .await
        .map_err(AppError::bad_request)?;
    Ok((StatusCode::CREATED, Json(reading)))
}

async fn list_descriptive_trends(
    State(state): State<AppState>,
) -> Result<Json<Vec<wildfire_wellness_storage::DescriptiveTrend>>, AppError> {
    state
        .store
        .descriptive_trends(DEMO_PROFILE)
        .await
        .map(Json)
        .map_err(AppError::internal)
}

async fn validate_manifest(Json(manifest): Json<SourceManifest>) -> Result<StatusCode, AppError> {
    validate_source_manifest(&manifest).map_err(AppError::bad_request)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "error": "The requested package API is not available." })),
    )
}

async fn export_profile(
    State(state): State<AppState>,
) -> Result<Json<wildfire_wellness_storage::ProfileExport>, AppError> {
    state
        .store
        .export_profile(DEMO_PROFILE)
        .await
        .map(Json)
        .map_err(AppError::internal)
}

async fn delete_profile_data(State(state): State<AppState>) -> Result<StatusCode, AppError> {
    state
        .store
        .delete_profile_data(DEMO_PROFILE)
        .await
        .map_err(AppError::internal)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_profile_data_from_form(
    State(state): State<AppState>,
) -> Result<Redirect, AppError> {
    state
        .store
        .delete_profile_data(DEMO_PROFILE)
        .await
        .map_err(AppError::internal)?;
    Ok(Redirect::to("/?removed=1"))
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn prohibited_api_paths_fail_closed() {
        let store = WellnessStore::connect("sqlite::memory:")
            .await
            .expect("store");
        let app = build_app(AppState { store });

        for uri in [
            "/api/hardware/control",
            "/api/condition-management",
            "/api/alerts",
            "/api/predictions",
            "/api/actions",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
        }
    }

    #[tokio::test]
    async fn non_read_source_capability_is_rejected() {
        let store = WellnessStore::connect("sqlite::memory:")
            .await
            .expect("store");
        let app = build_app(AppState { store });
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/source-manifest")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"source":"Example reader","capabilities":["read_observations","write_settings"]}"#))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn non_loopback_bind_addresses_are_rejected() {
        for bind in ["0.0.0.0:3000", "192.0.2.10:3000", "[2001:db8::10]:3000"] {
            assert!(require_loopback_bind(bind.parse().expect("socket address")).is_err());
        }

        assert!(require_loopback_bind("127.0.0.1:3000".parse().expect("socket address")).is_ok());
        assert!(require_loopback_bind("[::1]:3000".parse().expect("socket address")).is_ok());
    }

    #[test]
    fn non_sqlite_database_urls_are_rejected() {
        assert!(require_local_sqlite("postgres://localhost/wellness").is_err());
        assert!(require_local_sqlite("sqlite://wildfire-wellness.db?mode=rwc").is_ok());
    }
}
