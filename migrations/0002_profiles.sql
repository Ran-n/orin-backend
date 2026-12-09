-- A picture and a preferences document per account. BCNF: in each table the only determinant is
-- the key. `document` is one opaque value to the server (ADR-005).
--
-- Picture revisions come from a sequence, so an upload after a delete never reuses a number a
-- cached copy has. Deleted preferences keep their row with a NULL document and a higher revision,
-- for the same reason.

CREATE SEQUENCE picture_revisions AS bigint;

CREATE TABLE pictures (
    account_id bigint NOT NULL PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    png        bytea  NOT NULL,
    revision   bigint NOT NULL
);

CREATE TABLE preferences (
    account_id bigint NOT NULL PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    document   jsonb  NULL,
    revision   bigint NOT NULL
);
