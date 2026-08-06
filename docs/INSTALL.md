# Installation and Operations

## Local evaluation

Install a current stable Rust toolchain with Cargo, clone the repository, then run:

```powershell
cargo run -p wildfire-wellness-admin -- check
cargo run -p wildfire-wellness-admin -- seed-demo
cargo run -p wildfire-wellness-server -- --seed-demo
```

The server binds to `127.0.0.1:3000` by default and creates `wildfire-wellness.db` in the current directory. No container, cache service, or external service is required.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `WILDFIRE_WELLNESS_DATABASE_URL` | `sqlite://wildfire-wellness.db?mode=rwc` | Local SQLite connection URL. |
| `WILDFIRE_WELLNESS_BIND` | `127.0.0.1:3000` | Loopback listener address; non-loopback values are rejected. |
| `RUST_LOG` | `wildfire_wellness_server=info,tower_http=info` | Local log filter. |

This release is local-first and accepts loopback listener addresses only. It does not provide remote hosting, multi-user access control, or shared deployment support.

## Data export and deletion

`GET /api/export` returns the default local profile's JSON export. `DELETE /api/data` removes its local records. The browser interface exposes both actions for local evaluation.

## Native packages

Tag-triggered release automation builds Windows, Linux, and macOS archives, emits SHA-256 checksums and an SPDX SBOM, and creates signed GitHub artifact-provenance attestations for each archive. No platform-specific executable code-signing identity is bundled with this repository; a release owner must supply and verify any such signing required for its own distribution.
