-- Accounts and their sessions (PostgreSQL 17). BCNF: every determinant is a key. A session has no
-- `expires_at`: it would depend on `last_used_at`, which is not a key, so it is computed.

CREATE TABLE accounts (
    id            bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      text        NOT NULL UNIQUE,
    display_name  text        NULL,
    password_hash text        NOT NULL,
    recovery_hash bytea       NOT NULL,
    created_at    timestamptz NOT NULL
);

CREATE TABLE sessions (
    id           bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account_id   bigint      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    token_hash   bytea       NOT NULL UNIQUE,
    device_name  text        NOT NULL,
    created_at   timestamptz NOT NULL,
    last_used_at timestamptz NOT NULL
);

CREATE INDEX sessions_by_account ON sessions (account_id);
CREATE INDEX sessions_by_last_use ON sessions (last_used_at);
