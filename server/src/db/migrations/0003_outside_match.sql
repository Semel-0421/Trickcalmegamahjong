-- Outside-match progression: daily missions, bot reward cap, apostle quests/unlocks, shop inventory & equipped cosmetics.
CREATE TABLE daily_missions (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    day_kst TEXT NOT NULL,
    mission_id TEXT NOT NULL,
    count INTEGER NOT NULL DEFAULT 0,
    claimed INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, day_kst, mission_id)
);

CREATE TABLE daily_bonus_claims (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    day_kst TEXT NOT NULL,
    PRIMARY KEY (user_id, day_kst)
);

CREATE TABLE bot_gold_daily (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    day_kst TEXT NOT NULL,
    games_rewarded INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, day_kst)
);

CREATE TABLE apostle_quest_progress (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    apostle_id TEXT NOT NULL,
    count INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, apostle_id)
);

CREATE TABLE unlocked_apostles (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    apostle_id TEXT NOT NULL,
    source TEXT NOT NULL,
    unlocked_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, apostle_id)
);

CREATE TABLE inventory (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    item_id TEXT NOT NULL,
    acquired_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, item_id)
);

CREATE TABLE equipped (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    tile_back TEXT,
    table_mat TEXT,
    title TEXT
);
