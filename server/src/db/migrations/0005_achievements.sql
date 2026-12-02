-- Trickcal meme achievements Q1..Q30 progress, claims, yaku tracking, and daily play streak.
CREATE TABLE achievement_progress (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    achievement_id TEXT NOT NULL,
    count INTEGER NOT NULL DEFAULT 0,
    claimed INTEGER NOT NULL DEFAULT 0,
    unlocked_at INTEGER,
    PRIMARY KEY (user_id, achievement_id)
);

CREATE TABLE achievement_yaku_seen (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    yaku_name TEXT NOT NULL,
    PRIMARY KEY (user_id, yaku_name)
);

CREATE TABLE achievement_play_streak (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    last_day_kst TEXT NOT NULL,
    streak INTEGER NOT NULL DEFAULT 0
);
