//! SQLx-backed storage for the general-wellness package.
//!
//! The schema intentionally models only user-owned wellness records and
//! read-only source imports. It has no clinical-resource or command tables.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{
    AnyPool, Row,
    any::{AnyPoolOptions, install_default_drivers},
};
use thiserror::Error;
use uuid::Uuid;
use wildfire_wellness_core::{
    CheckInInput, GoalInput, JournalEntryInput, ProfileId, WellnessReading, WellnessReadingInput,
    validate_reading, validate_text,
};

/// The local synthetic profile created by the demo command.
pub const DEMO_PROFILE: ProfileId = ProfileId(Uuid::nil());

/// Storage failures returned by the package.
#[derive(Debug, Error)]
pub enum StoreError {
    /// Database-level failures.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// Domain-boundary failures.
    #[error(transparent)]
    Boundary(#[from] wildfire_wellness_core::BoundaryError),
    /// Stored timestamp data was malformed.
    #[error(transparent)]
    Timestamp(#[from] chrono::ParseError),
}

/// Database dialect used to select portable SQL placeholder syntax.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Dialect {
    /// SQLite deployment or demo mode.
    Sqlite,
    /// PostgreSQL shared deployment.
    Postgres,
}

/// A portable SQLx store supporting SQLite and PostgreSQL URLs.
#[derive(Clone, Debug)]
pub struct WellnessStore {
    pool: AnyPool,
    dialect: Dialect,
}

/// A complete export of one user-owned profile.
#[derive(Clone, Debug, Serialize)]
pub struct ProfileExport {
    /// Export format version.
    pub format: &'static str,
    /// Profile identifier.
    pub profile_id: String,
    /// Journal records.
    pub journal_entries: Vec<TextRecord>,
    /// Voluntary check-ins.
    pub check_ins: Vec<CheckInRecord>,
    /// Routines or goals.
    pub goals: Vec<TextRecord>,
    /// Read-only source readings.
    pub readings: Vec<WellnessReading>,
}

/// A simple user-owned text record.
#[derive(Clone, Debug, Serialize)]
pub struct TextRecord {
    /// Record identifier.
    pub id: String,
    /// User-owned content.
    pub text: String,
    /// Creation time.
    pub created_at: String,
}

/// A voluntary check-in record.
#[derive(Clone, Debug, Serialize)]
pub struct CheckInRecord {
    /// Record identifier.
    pub id: String,
    /// User-selected label.
    pub label: String,
    /// Optional user-owned note.
    pub note: String,
    /// Creation time.
    pub created_at: String,
}

/// A non-interpretive summary of imported values sharing a source, unit, and label.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DescriptiveTrend {
    /// Source supplied by the importing adapter.
    pub source: String,
    /// User-controlled label shared by the grouped values.
    pub user_label: String,
    /// Unit supplied by the importing adapter.
    pub unit: String,
    /// Number of raw readings in this summary.
    pub sample_count: usize,
    /// Earliest raw reading timestamp.
    pub earliest_timestamp: DateTime<Utc>,
    /// Most recent raw reading timestamp.
    pub latest_timestamp: DateTime<Utc>,
    /// Smallest raw numeric value.
    pub minimum_value: f64,
    /// Largest raw numeric value.
    pub maximum_value: f64,
    /// Raw numeric value from the most recent reading.
    pub latest_value: f64,
}

impl WellnessStore {
    /// Opens a database and applies the portable wellness-only schema.
    pub async fn connect(database_url: &str) -> Result<Self, StoreError> {
        install_default_drivers();
        let dialect = if database_url.starts_with("postgres") {
            Dialect::Postgres
        } else {
            Dialect::Sqlite
        };
        // A SQLite in-memory database exists per connection, so keeping its
        // pool to one connection preserves a coherent local data store.
        let max_connections = match dialect {
            Dialect::Sqlite => 1,
            Dialect::Postgres => 5,
        };
        let pool = AnyPoolOptions::new()
            .max_connections(max_connections)
            .connect(database_url)
            .await?;
        let store = Self { pool, dialect };
        store.migrate().await?;
        Ok(store)
    }

    /// Returns the raw pool for integration tests and administrative diagnostics.
    pub fn pool(&self) -> &AnyPool {
        &self.pool
    }

    /// Creates the small, versioned package schema.
    pub async fn migrate(&self) -> Result<(), StoreError> {
        for statement in schema_statements() {
            sqlx::query(statement).execute(&self.pool).await?;
        }
        Ok(())
    }

    /// Adds a voluntary journal record.
    pub async fn add_journal(
        &self,
        profile_id: ProfileId,
        input: JournalEntryInput,
    ) -> Result<String, StoreError> {
        validate_text(&input.entry, 8_000)?;
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        let query = self.sql(
            "INSERT INTO journal_entries (id, profile_id, entry, created_at) VALUES (?, ?, ?, ?)",
            "INSERT INTO journal_entries (id, profile_id, entry, created_at) VALUES ($1, $2, $3, $4)",
        );
        sqlx::query(query)
            .bind(&id)
            .bind(profile_id.0.to_string())
            .bind(input.entry)
            .bind(&created_at)
            .execute(&self.pool)
            .await?;
        self.audit(profile_id, "journal_added").await?;
        Ok(id)
    }

    /// Adds a voluntary check-in.
    pub async fn add_check_in(
        &self,
        profile_id: ProfileId,
        input: CheckInInput,
    ) -> Result<String, StoreError> {
        validate_text(&input.label, 120)?;
        if !input.note.is_empty() {
            validate_text(&input.note, 2_000)?;
        }
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        let query = self.sql(
            "INSERT INTO check_ins (id, profile_id, label, note, created_at) VALUES (?, ?, ?, ?, ?)",
            "INSERT INTO check_ins (id, profile_id, label, note, created_at) VALUES ($1, $2, $3, $4, $5)",
        );
        sqlx::query(query)
            .bind(&id)
            .bind(profile_id.0.to_string())
            .bind(input.label)
            .bind(input.note)
            .bind(&created_at)
            .execute(&self.pool)
            .await?;
        self.audit(profile_id, "check_in_added").await?;
        Ok(id)
    }

    /// Adds a user-selected routine or goal.
    pub async fn add_goal(
        &self,
        profile_id: ProfileId,
        input: GoalInput,
    ) -> Result<String, StoreError> {
        validate_text(&input.title, 240)?;
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        let query = self.sql(
            "INSERT INTO goals (id, profile_id, title, created_at) VALUES (?, ?, ?, ?)",
            "INSERT INTO goals (id, profile_id, title, created_at) VALUES ($1, $2, $3, $4)",
        );
        sqlx::query(query)
            .bind(&id)
            .bind(profile_id.0.to_string())
            .bind(input.title)
            .bind(&created_at)
            .execute(&self.pool)
            .await?;
        self.audit(profile_id, "goal_added").await?;
        Ok(id)
    }

    /// Stores a one-way source reading after boundary validation.
    pub async fn import_reading(
        &self,
        profile_id: ProfileId,
        input: WellnessReadingInput,
    ) -> Result<WellnessReading, StoreError> {
        validate_reading(&input)?;
        let reading = WellnessReading {
            id: Uuid::new_v4(),
            profile_id,
            source: input.source,
            timestamp: input.timestamp,
            value: input.value,
            unit: input.unit,
            user_label: input.user_label,
            imported_at: Utc::now(),
        };
        let query = self.sql(
            "INSERT INTO wellness_readings (id, profile_id, source, observed_at, value, unit, label, imported_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            "INSERT INTO wellness_readings (id, profile_id, source, observed_at, value, unit, label, imported_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        );
        sqlx::query(query)
            .bind(reading.id.to_string())
            .bind(profile_id.0.to_string())
            .bind(&reading.source)
            .bind(reading.timestamp.to_rfc3339())
            .bind(reading.value)
            .bind(&reading.unit)
            .bind(&reading.user_label)
            .bind(reading.imported_at.to_rfc3339())
            .execute(&self.pool)
            .await?;
        self.audit(profile_id, "reading_imported").await?;
        Ok(reading)
    }

    /// Lists read-only source data, newest first.
    pub async fn readings(
        &self,
        profile_id: ProfileId,
    ) -> Result<Vec<WellnessReading>, StoreError> {
        let query = self.sql(
            "SELECT id, source, observed_at, value, unit, label, imported_at FROM wellness_readings WHERE profile_id = ? ORDER BY observed_at DESC LIMIT 100",
            "SELECT id, source, observed_at, value, unit, label, imported_at FROM wellness_readings WHERE profile_id = $1 ORDER BY observed_at DESC LIMIT 100",
        );
        let rows = sqlx::query(query)
            .bind(profile_id.0.to_string())
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| self.reading_from_row(profile_id, row))
            .collect()
    }

    /// Returns raw numeric ranges grouped solely by source, unit, and user label.
    pub async fn descriptive_trends(
        &self,
        profile_id: ProfileId,
    ) -> Result<Vec<DescriptiveTrend>, StoreError> {
        let mut grouped = BTreeMap::<(String, String, String), Vec<WellnessReading>>::new();
        for reading in self.readings(profile_id).await? {
            grouped
                .entry((
                    reading.source.clone(),
                    reading.user_label.clone(),
                    reading.unit.clone(),
                ))
                .or_default()
                .push(reading);
        }

        Ok(grouped
            .into_values()
            .filter_map(|readings| {
                let first = readings.first()?;
                let earliest_timestamp = readings
                    .iter()
                    .map(|reading| &reading.timestamp)
                    .min()?
                    .to_owned();
                let latest = readings.iter().max_by_key(|reading| &reading.timestamp)?;

                Some(DescriptiveTrend {
                    source: first.source.clone(),
                    user_label: first.user_label.clone(),
                    unit: first.unit.clone(),
                    sample_count: readings.len(),
                    earliest_timestamp,
                    latest_timestamp: latest.timestamp.to_owned(),
                    minimum_value: readings
                        .iter()
                        .map(|reading| reading.value)
                        .fold(f64::INFINITY, f64::min),
                    maximum_value: readings
                        .iter()
                        .map(|reading| reading.value)
                        .fold(f64::NEG_INFINITY, f64::max),
                    latest_value: latest.value,
                })
            })
            .collect())
    }

    /// Exports all user-owned records for a profile.
    pub async fn export_profile(&self, profile_id: ProfileId) -> Result<ProfileExport, StoreError> {
        let journal_entries = self
            .text_records("journal_entries", "entry", profile_id)
            .await?;
        let goals = self.text_records("goals", "title", profile_id).await?;
        let query = self.sql(
            "SELECT id, label, note, created_at FROM check_ins WHERE profile_id = ? ORDER BY created_at ASC",
            "SELECT id, label, note, created_at FROM check_ins WHERE profile_id = $1 ORDER BY created_at ASC",
        );
        let check_ins = sqlx::query(query)
            .bind(profile_id.0.to_string())
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .map(|row| CheckInRecord {
                id: row.get("id"),
                label: row.get("label"),
                note: row.get("note"),
                created_at: row.get("created_at"),
            })
            .collect();

        Ok(ProfileExport {
            format: "wildfire-wellness-export/v1",
            profile_id: profile_id.0.to_string(),
            journal_entries,
            check_ins,
            goals,
            readings: self.readings(profile_id).await?,
        })
    }

    /// Removes every user-owned record for a profile.
    pub async fn delete_profile_data(&self, profile_id: ProfileId) -> Result<(), StoreError> {
        for table in [
            "journal_entries",
            "check_ins",
            "goals",
            "wellness_readings",
            "audit_events",
        ] {
            let sqlite = format!("DELETE FROM {table} WHERE profile_id = ?");
            let postgres = format!("DELETE FROM {table} WHERE profile_id = $1");
            let query = self.sql(&sqlite, &postgres);
            sqlx::query(query)
                .bind(profile_id.0.to_string())
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    /// Creates a minimal synthetic local data set.
    pub async fn seed_demo(&self) -> Result<(), StoreError> {
        let profile_id = DEMO_PROFILE;
        self.add_goal(
            profile_id,
            GoalInput {
                title: "Choose a daily routine".to_owned(),
            },
        )
        .await?;
        self.add_check_in(
            profile_id,
            CheckInInput {
                label: "Morning reflection".to_owned(),
                note: "Synthetic demo record".to_owned(),
            },
        )
        .await?;
        Ok(())
    }

    fn sql<'a>(&self, sqlite: &'a str, postgres: &'a str) -> &'a str {
        match self.dialect {
            Dialect::Sqlite => sqlite,
            Dialect::Postgres => postgres,
        }
    }

    async fn text_records(
        &self,
        table: &str,
        column: &str,
        profile_id: ProfileId,
    ) -> Result<Vec<TextRecord>, StoreError> {
        let sqlite = format!(
            "SELECT id, {column}, created_at FROM {table} WHERE profile_id = ? ORDER BY created_at ASC"
        );
        let postgres = format!(
            "SELECT id, {column}, created_at FROM {table} WHERE profile_id = $1 ORDER BY created_at ASC"
        );
        Ok(sqlx::query(self.sql(&sqlite, &postgres))
            .bind(profile_id.0.to_string())
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .map(|row| TextRecord {
                id: row.get("id"),
                text: row.get(column),
                created_at: row.get("created_at"),
            })
            .collect())
    }

    fn reading_from_row(
        &self,
        profile_id: ProfileId,
        row: sqlx::any::AnyRow,
    ) -> Result<WellnessReading, StoreError> {
        Ok(WellnessReading {
            id: Uuid::parse_str(&row.get::<String, _>("id")).unwrap_or_else(|_| Uuid::nil()),
            profile_id,
            source: row.get("source"),
            timestamp: DateTime::parse_from_rfc3339(&row.get::<String, _>("observed_at"))?
                .with_timezone(&Utc),
            value: row.get("value"),
            unit: row.get("unit"),
            user_label: row.get("label"),
            imported_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("imported_at"))?
                .with_timezone(&Utc),
        })
    }

    async fn audit(&self, profile_id: ProfileId, action: &str) -> Result<(), StoreError> {
        let query = self.sql(
            "INSERT INTO audit_events (id, profile_id, action, created_at) VALUES (?, ?, ?, ?)",
            "INSERT INTO audit_events (id, profile_id, action, created_at) VALUES ($1, $2, $3, $4)",
        );
        sqlx::query(query)
            .bind(Uuid::new_v4().to_string())
            .bind(profile_id.0.to_string())
            .bind(action)
            .bind(Utc::now().to_rfc3339())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

fn schema_statements() -> [&'static str; 6] {
    [
        "CREATE TABLE IF NOT EXISTS schema_metadata (version TEXT PRIMARY KEY, applied_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS journal_entries (id TEXT PRIMARY KEY, profile_id TEXT NOT NULL, entry TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS check_ins (id TEXT PRIMARY KEY, profile_id TEXT NOT NULL, label TEXT NOT NULL, note TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS goals (id TEXT PRIMARY KEY, profile_id TEXT NOT NULL, title TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS wellness_readings (id TEXT PRIMARY KEY, profile_id TEXT NOT NULL, source TEXT NOT NULL, observed_at TEXT NOT NULL, value DOUBLE PRECISION NOT NULL, unit TEXT NOT NULL, label TEXT NOT NULL, imported_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS audit_events (id TEXT PRIMARY KEY, profile_id TEXT NOT NULL, action TEXT NOT NULL, created_at TEXT NOT NULL)",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[tokio::test]
    async fn sqlite_export_and_deletion_work() {
        let store = WellnessStore::connect("sqlite::memory:")
            .await
            .expect("store");
        store
            .add_journal(
                DEMO_PROFILE,
                JournalEntryInput {
                    entry: "A local note".to_owned(),
                },
            )
            .await
            .expect("journal");
        store
            .import_reading(
                DEMO_PROFILE,
                WellnessReadingInput {
                    source: "Example reader".to_owned(),
                    timestamp: Utc::now(),
                    value: 3.0,
                    unit: "points".to_owned(),
                    user_label: "Example value".to_owned(),
                },
            )
            .await
            .expect("reading");

        let export = store.export_profile(DEMO_PROFILE).await.expect("export");
        assert_eq!(export.journal_entries.len(), 1);
        assert_eq!(export.readings.len(), 1);

        let trends = store
            .descriptive_trends(DEMO_PROFILE)
            .await
            .expect("descriptive trends");
        assert_eq!(trends.len(), 1);
        assert_eq!(trends[0].sample_count, 1);
        assert_eq!(trends[0].user_label, "Example value");
        assert_eq!(trends[0].minimum_value, 3.0);
        assert_eq!(trends[0].maximum_value, 3.0);

        store
            .delete_profile_data(DEMO_PROFILE)
            .await
            .expect("deletion");
        let export = store
            .export_profile(DEMO_PROFILE)
            .await
            .expect("empty export");
        assert!(export.journal_entries.is_empty());
        assert!(export.readings.is_empty());
    }
}
