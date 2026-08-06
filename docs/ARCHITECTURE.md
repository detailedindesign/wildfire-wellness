# Wildfire Wellness Architecture

## Purpose and deployment boundary

Wildfire Wellness is a local-first general-wellness software package. A single local user runs the native server and opens its local interface from the same machine. The supported release profile is SQLite plus a loopback-only server; shared hosting, remote access, multi-user isolation, and external clinical-system connectivity are intentionally out of scope.

```mermaid
flowchart TB
    B[Local browser] <-->|HTTP on loopback only| S[wellness-server\nAxum + Tokio]
    S --> W[wellness-web\nLeptos SSR interface]
    S --> C[wellness-core\ncontracts + boundary validation]
    S --> ST[wellness-storage\nSQLx persistence]
    ST --> SQ[(SQLite database\nlocal file)]
    A[wellness-admin] -->|local checks or synthetic demo seed| ST
    X[External data source] -->|user-authorized one-way import| S
    S -->|raw records or descriptive summaries| B
```

## Components

### `wellness-web`

The web crate provides the server-rendered local interface. Its responsibilities are presentation, accessible interaction, and displaying user-controlled information. It does not assign meaning to imported values, make recommendations, or operate external hardware.

### `wellness-server`

The server crate is the local entry point. It starts the Axum/Tokio application, serves the interface and API routes, and enforces the deployment boundary before listening:

- loopback bind addresses are accepted;
- non-loopback addresses are rejected;
- the supported database profile is local SQLite;
- unsupported remote, shared, or clinical-system modes fail closed.

### `wellness-core`

The core crate owns the public data contracts and boundary validation. It defines `WellnessReading` as a one-way imported record containing only:

- `source`
- `timestamp`
- `value`
- `unit`
- `user_label`

It also validates source manifests and rejects capabilities outside read-only observation import.

### `wellness-storage`

The storage crate persists journals, voluntary check-ins, routines/goals, imported readings, and the corresponding user export/deletion operations. The supported local profile uses SQLite through SQLx. PostgreSQL-related dependencies may exist for downstream development, but this release does not support shared or remote deployment.

### `wellness-admin`

The administrative command-line crate provides local checks and synthetic demo seeding. It does not migrate production data or connect to external clinical, billing, or shared-hosting systems.

## Request and data flow

```mermaid
sequenceDiagram
    participant User as Local user
    participant UI as Local interface
    participant Server as Loopback server
    participant Core as Boundary validator
    participant Store as SQLite storage
    participant Source as External source

    User->>UI: Enter journal, check-in, routine, or goal
    UI->>Server: Local request
    Server->>Core: Validate allowed record/request
    Core->>Store: Store permitted user-controlled data
    Store-->>UI: Return stored data

    User->>Source: Authorize a one-way reading import
    Source->>Server: WellnessReading only
    Server->>Core: Validate source manifest and reading shape
    Core->>Store: Persist raw imported reading
    Store-->>UI: Return raw data or descriptive trend

    User->>UI: Request export or deletion
    UI->>Server: Local export/deletion request
    Server->>Store: Produce export or remove user-controlled data
```

## Fail-closed rules

The application rejects rather than adapts requests that cross its public boundary. Examples include:

| Rejected category | Reason |
| --- | --- |
| Non-loopback binding | The release is local-only. |
| Remote/shared hosting mode | Multi-user and remote deployment are out of scope. |
| Source commands, configuration, or device control | Imports are one-way and read-only. |
| Alerts, recommendations, flags, predictions, or interpretation | The package presents raw values and descriptive summaries only. |
| Clinical-system or shared-deployment workflows | Those capabilities are outside this package's boundary. |

## API surface

The local API contains the minimum necessary routes for the supported workflow:

- `GET /health` â€” local service availability.
- `POST /api/readings` â€” accepts a valid `WellnessReading` import.
- `GET /api/readings` â€” returns raw imported records.
- `GET /api/trends` â€” returns descriptive timestamp and numeric-range summaries only.
- Local journal, voluntary check-in, routine/goal, export, and deletion routes â€” user-controlled local data functions.

Refer to [the product boundary](PRODUCT_BOUNDARY.md) and [the read-only source contract](HARDWARE_IMPORT.md) for the governing public constraints.

## Security and release controls

The repository includes boundary checks, dependency/license/secret scanning, SBOM generation, checksums, and GitHub provenance attestation workflow definitions. Public-release workflow execution is manual and requires the repository approval variable described in [Release staging policy](RELEASE.md). Those controls help downstream maintainers review the package; they do not make a regulatory, security, or outcome claim.

