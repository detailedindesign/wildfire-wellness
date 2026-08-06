# Wildfire Wellness - General Wellness Software Package

> Public release requires the release owner to complete its own name, repository, and distribution review.

Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.

This package is designed around general-wellness policy boundaries. It does not assert an FDA regulatory status, is not a device, and is not a dietary supplement.

## What it includes

- User-owned journal entries, voluntary check-ins, and routines or goals.
- Personal export and deletion.
- Descriptive data views.
- A read-only `WellnessReading` import contract for user-authorized third-party sources.

The package does not interpret source data, issue alerts, make recommendations, forecast outcomes, or send commands to hardware.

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
- [Legacy snapshot](docs/LEGACY_SNAPSHOT.md)
- [Security policy](SECURITY.md)
- [Contributing](CONTRIBUTING.md)

## License and downstream use

Apache-2.0 applies; see [LICENSE](LICENSE) and [NOTICE](NOTICE). Downstream users determine their own use, deployment, hardware compatibility, privacy, security, and applicable obligations. These notices do not claim to transfer, waive, or eliminate legal responsibility where law does not permit it.
