# AI Usage

AI assistance was used to:

- Read and summarize the provided Rust backend assignment.
- Draft the API and data model design from the assignment requirements.
- Generate an initial Rust implementation for the required workflow.
- Generate local validation instructions and architecture diagrams.

Manual review and implementation decisions:

- PostgreSQL is used as the database because the assignment prefers it.
- Redis is used for the per-user `GET /tasks/view-my-tasks` cache because the assignment says Redis is preferred.
- The first `view-my-tasks` request loads from Postgres and writes Redis; the second identical request reads Redis and returns `cache.hit = true`.
- 2FA codes are stored hashed in `login_challenges`; plaintext codes are exposed only through the development-only `email_logs` flow for local validation.
