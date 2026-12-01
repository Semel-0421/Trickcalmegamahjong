-- Placeholder columns; rank and currency rules are not decided yet.
CREATE TABLE progress (
    user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    rank_stage INTEGER NOT NULL DEFAULT 0,
    rank_points INTEGER NOT NULL DEFAULT 0,
    gold INTEGER NOT NULL DEFAULT 0,
    stickers INTEGER NOT NULL DEFAULT 0
);
