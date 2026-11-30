CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    provider TEXT NOT NULL,
    account_key TEXT NOT NULL UNIQUE,
    nickname TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE stats (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    games INTEGER NOT NULL DEFAULT 0,
    firsts INTEGER NOT NULL DEFAULT 0,
    rank_sum INTEGER NOT NULL DEFAULT 0,
    last_played_at INTEGER
);

CREATE TABLE sessions (
    token_hash BLOB PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);
