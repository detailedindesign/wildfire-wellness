# Read-Only Source Contract

Wildfire Wellness supports descriptive, user-authorized imports only. A source is external to the package and has no route to send a command, modify a setting, request an action, or receive a response that changes hardware behavior.

## Manifest

```json
{
  "source": "Example reader",
  "capabilities": ["read_observations"]
}
```

`POST /api/source-manifest` validates this declaration. Any capability other than `read_observations` is rejected.

## Reading payload

```json
{
  "source": "Example reader",
  "timestamp": "2026-08-03T12:00:00Z",
  "value": 7.5,
  "unit": "points",
  "user_label": "Daily value"
}
```

Send the payload to `POST /api/readings`. Successful imports are stored as descriptive records and returned by `GET /api/readings`. `GET /api/trends` groups raw values only by source, user label, and unit, exposing count, timestamps, minimum, maximum, and most recent values without interpretation.

## Adapter requirements

- Obtain user authorization before import.
- Send only data the user chose to import.
- Keep source names, units, and labels descriptive.
- Do not create claims, thresholds, interpretations, forecasts, alerts, recommendations, or actions.
- Do not add any command or configuration path to this package.
