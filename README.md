# Wildfire Wellness - General Wellness Software Package

Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.

This package is designed around general-wellness policy boundaries. It does not assert an FDA regulatory status, is not a device, and is not a dietary supplement.

Wildfire Wellness is a local-first Rust application for user-controlled journaling, voluntary check-ins, routines/goals, personal data management, and descriptive views of imported values. It is deliberately narrow: the server binds to a loopback address only and uses a local SQLite database by default.

## System schematic

```mermaid
flowchart LR
    U[Local user in a browser] --> UI[Leptos local interface]
    UI --> API[Axum loopback server\n127.0.0.1 / ::1 only]
    API --> CORE[Wellness boundary rules\nand data contracts]
    CORE --> DB[(SQLite local database)]
    EXT[User-authorized external source] -->|one-way WellnessReading import| API
    DB --> EX[Personal export]
    DB --> DEL[Personal deletion]
    API --> VIEW[Raw values and\ndescriptive trends]

    CMD[Disallowed command, control,\nor automated-decision capability] -. rejected .-> API
    NET[Remote/shared deployment\nor external-system control] -. out of scope .-> API
```

See the full component and request-flow explanation in [Architecture](docs/ARCHITECTURE.md).

## What it includes

- User-owned journal entries, voluntary check-ins, and routines or goals.
- Personal export and deletion.
- Descriptive data views.
- A read-only `WellnessReading` import contract for user-authorized third-party sources.

The package does not interpret source data, issue alerts, make recommendations, forecast outcomes, or send commands to hardware.

## How the pieces fit together

| Component | Responsibility | Boundary |
| --- | --- | --- |
| `wellness-web` | Renders the local interface. | Does not make claims or interpret values. |
| `wellness-server` | Serves the UI and local API through Axum/Tokio. | Rejects non-loopback addresses and unsupported deployment modes. |
| `wellness-core` | Defines records, validation, and fail-closed policy rules. | Rejects prohibited source capabilities and request types. |
| `wellness-storage` | Stores user-controlled records through SQLx. | SQLite local storage is the supported profile. |
| `wellness-admin` | Performs local checks and creates synthetic demo material. | Does not connect to external clinical or shared systems. |

## Run locally without Docker

Prerequisites: stable Rust with Cargo. SQLite is included through the native driver.

```powershell
cargo run -p wildfire-wellness-admin -- check
cargo run -p wildfire-wellness-admin -- seed-demo
cargo run -p wildfire-wellness-server -- --seed-demo
```

Open `http://127.0.0.1:3000` in a browser. The default database is the local `wildfire-wellness.db` file. This release accepts loopback bind addresses only and intentionally exposes one local default profile; it does not provide remote hosting, multi-user access control, or shared deployment support.

## Read-only source import

`POST /api/readings` accepts JSON in this shape:

```json
{
  "source": "Example reader",
  "timestamp": "2026-08-03T12:00:00Z",
  "value": 7.5,
  "unit": "points",
  "user_label": "Daily value"
}
```

Only `read_observations` is accepted in a source manifest. `GET /api/readings` returns raw imported records, and `GET /api/trends` returns only descriptive timestamp and numeric-range summaries. No write, command, configuration, or control capability exists in this package.

## Documentation

- [Product boundary](docs/PRODUCT_BOUNDARY.md)
- [Installation and operations](docs/INSTALL.md)
- [Public release policy](docs/RELEASE.md)
- [Read-only source contract](docs/HARDWARE_IMPORT.md)
- [Architecture and data-flow schematic](docs/ARCHITECTURE.md)
- [Legacy snapshot](docs/LEGACY_SNAPSHOT.md)
- [Security policy](SECURITY.md)
- [Contributing](CONTRIBUTING.md)

## License and downstream use

Apache-2.0 applies; see [LICENSE](LICENSE) and [NOTICE](NOTICE). Downstream users determine their own use, deployment, hardware compatibility, privacy, security, and applicable obligations. These notices do not claim to transfer, waive, or eliminate legal responsibility where law does not permit it.

