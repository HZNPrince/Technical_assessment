# API Contract

| Method | Path | Auth | Purpose |
| --- | --- | --- | --- |
| GET | `/health` | No | Health check |
| POST | `/seed/users` | No | Create Admin and James Bond |
| POST | `/auth/login` | No | Validate email/password and create 2FA challenge |
| GET | `/dev/email-logs/latest` | No | Read latest dev-only email verification code |
| POST | `/auth/verify-2fa` | No | Verify 2FA code and issue JWT |
| POST | `/tasks` | Admin JWT | Create task |
| POST | `/tasks/assign` | Admin JWT | Assign tasks to user and invalidate cache |
| GET | `/tasks/view-my-tasks` | JWT | Return logged-in user's assigned tasks with cache metadata |

## Environment

The application reads bind address, Postgres connection, JWT secret, 2FA TTL, and seeded user details from `.env`.

Redis is used for `GET /tasks/view-my-tasks` with per-user keys in the form `view-my-tasks:{user_id}`.
