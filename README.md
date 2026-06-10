# Task System

Rust backend coding assignment: task management API with email/password login, 2FA, JWT auth, role-based access, task assignment, and per-user Redis caching.

## Stack

- Rust 2024 edition
- Axum
- Tokio
- SQLx
- PostgreSQL
- Redis
- Argon2 password hashing
- JWT access tokens
- Per-user Redis cache for `GET /tasks/view-my-tasks`

## Environment

Copy `.env.example` to `.env` and update values:

```bash
cp .env.example .env
```

Required variables:

```env
APP_HOST=127.0.0.1
APP_PORT=3000
DATABASE_URL=postgres://postgres:postgres@localhost:5432/task_system
REDIS_URL=redis://127.0.0.1:6379
JWT_SECRET=replace-with-a-long-random-development-secret
JWT_EXPIRES_SECONDS=3600
TWO_FA_CODE_TTL_SECONDS=300
SEED_ADMIN_EMAIL=admin@example.com
SEED_ADMIN_PASSWORD=password123
SEED_ADMIN_FULL_NAME=Admin
SEED_STAFF_EMAIL=jamesbond@example.com
SEED_STAFF_PASSWORD=password123
SEED_STAFF_FULL_NAME=James Bond
RUST_LOG=task_system=debug,tower_http=info
```

`DATABASE_URL` is the Postgres connection string used by the app and migrations.
`REDIS_URL` is the Redis connection string used by the per-user task cache.

## Run

Create the database:

```bash
createdb task_system
```

Or start the included Postgres and Redis containers:

```bash
docker compose up -d
```

Start the server:

```bash
cargo run
```

The app runs migrations on startup.

## API Details

### POST /seed/users

Creates the Admin and James Bond users from env values. This endpoint is idempotent.

Response:

```json
{
  "users": [
    {"email": "admin@example.com", "role": "admin"},
    {"email": "jamesbond@example.com", "role": "staff"}
  ]
}
```

### POST /auth/login

Starts email/password login and creates a 2FA challenge. This endpoint must not return a JWT.

Request:

```json
{
  "email": "admin@example.com",
  "password": "password123"
}
```

Response:

```json
{
  "login_challenge_id": "uuid",
  "message": "2FA code sent"
}
```

### GET /dev/email-logs/latest

Development-only endpoint for reading the latest local 2FA code.

Response:

```json
{
  "id": "uuid",
  "to_email": "admin@example.com",
  "subject": "Your task_system verification code",
  "body": "Your verification code is 123456. It expires in 5 minutes.",
  "code": "123456",
  "challenge_id": "uuid",
  "created_at": "2026-06-10T..."
}
```

### POST /auth/verify-2fa

Verifies the 2FA code and returns a JWT.

Request:

```json
{
  "login_challenge_id": "uuid",
  "code": "123456"
}
```

Response:

```json
{
  "access_token": "jwt",
  "token_type": "Bearer",
  "expires_in": 3600
}
```

### POST /tasks

Admin-only task creation.

Request:

```json
{
  "title": "Review supplier invoice",
  "description": "Check received quantity against invoice",
  "status": "todo",
  "priority": "high"
}
```

Response:

```json
{
  "id": "uuid",
  "title": "Review supplier invoice",
  "status": "todo",
  "priority": "high",
  "assigned_to": null
}
```

James Bond receives `403 Forbidden` from this endpoint.

### POST /tasks/assign

Admin-only task assignment.

Request:

```json
{
  "task_ids": ["uuid-1", "uuid-2", "uuid-3"],
  "assignee_email": "jamesbond@example.com"
}
```

Response:

```json
{
  "assigned_to": "jamesbond@example.com",
  "assigned_count": 3
}
```

This invalidates the assignee's `view-my-tasks` cache.

### GET /tasks/view-my-tasks

Authenticated endpoint. Returns tasks assigned to the logged-in user.

First call returns from DB:

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "...",
      "title": "...",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": false
  }
}
```

Second identical call returns from Redis cache with the same shape and `"hit": true`.

## Validation Flow

```bash
curl -sS -X POST http://127.0.0.1:3000/seed/users
```

Admin login:

```bash
curl -sS -X POST http://127.0.0.1:3000/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"admin@example.com","password":"password123"}'
```

Fetch latest 2FA code:

```bash
curl -sS http://127.0.0.1:3000/dev/email-logs/latest
```

Verify Admin 2FA:

```bash
curl -sS -X POST http://127.0.0.1:3000/auth/verify-2fa \
  -H 'Content-Type: application/json' \
  -d '{"login_challenge_id":"PASTE_CHALLENGE_ID","code":"PASTE_CODE"}'
```

Create exactly 5 tasks as Admin:

```bash
curl -sS -X POST http://127.0.0.1:3000/tasks \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Task 1","description":"Validation task 1","status":"todo","priority":"high"}'
```

Assign exactly 3 tasks to James Bond:

```bash
curl -sS -X POST http://127.0.0.1:3000/tasks/assign \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"task_ids":["TASK_1","TASK_2","TASK_3"],"assignee_email":"jamesbond@example.com"}'
```

Repeat login and 2FA verification for James Bond:

```bash
curl -sS -X POST http://127.0.0.1:3000/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"jamesbond@example.com","password":"password123"}'
```

James Bond cannot create a task:

```bash
curl -i -X POST http://127.0.0.1:3000/tasks \
  -H "Authorization: Bearer $JAMES_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Blocked","description":"Should fail","status":"todo","priority":"low"}'
```

View James Bond tasks twice:

```bash
curl -sS http://127.0.0.1:3000/tasks/view-my-tasks \
  -H "Authorization: Bearer $JAMES_TOKEN"

curl -sS http://127.0.0.1:3000/tasks/view-my-tasks \
  -H "Authorization: Bearer $JAMES_TOKEN"
```

The first response should show `cache.hit = false`; the second should show `cache.hit = true`.

## Cache Design

The service uses Redis for the required per-user task cache:

```text
key: view-my-tasks:{user_id}
value: assigned task payload without cache metadata
```

The cached value intentionally excludes `cache.hit`; the handler adds `cache.hit = false` on database reads and `cache.hit = true` on Redis hits. Task assignment invalidates the assignee's Redis key.
