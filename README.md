# Rango Template

- Rocket (Web FrameWork)
- Sqlite/Postgres/Mysql (Database)
- Rusql-Alchemy (ORM)

## Migrate the Model

```bash
cargo run --bin migrate
```

## Run the App

```bash
cargo run --bin app
```

## Errors

Every API failure is JSON with a stable shape:

```json
{
  "error": {
    "code": "not_found",
    "message": "User not found"
  }
}
```

- `400 bad_request` — the request could not be processed.
- `401 invalid_credentials` / `unauthorized` — authentication failed.
- `404 not_found` — the resource does not exist.
- `409 conflict` — the resource already exists.
- `422 unprocessable_entity` — the JSON body is invalid.
- `500 internal_error` — an unexpected failure. Details are logged, never
  returned to the client.
