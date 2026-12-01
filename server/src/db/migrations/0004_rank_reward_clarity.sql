-- Rank & reward clarity: daily 1st-place sticker claim and last match reward summary.
CREATE TABLE daily_first_win_claims (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    day_kst TEXT NOT NULL,
    PRIMARY KEY (user_id, day_kst)
);

ALTER TABLE progress ADD COLUMN last_match_json TEXT;
