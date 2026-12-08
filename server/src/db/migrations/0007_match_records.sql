CREATE TABLE IF NOT EXISTS match_records (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    ended_at INTEGER NOT NULL,
    hanchan INTEGER NOT NULL,
    human_only INTEGER NOT NULL,
    apostle TEXT,
    place INTEGER NOT NULL,
    final_score INTEGER NOT NULL,
    left_early INTEGER NOT NULL,
    counters_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS match_records_user_time ON match_records(user_id, ended_at);

CREATE TABLE IF NOT EXISTS high_han_wins (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    won_at INTEGER NOT NULL,
    apostle TEXT,
    han INTEGER NOT NULL,
    fu INTEGER NOT NULL,
    points INTEGER NOT NULL,
    detail_json TEXT NOT NULL
);
