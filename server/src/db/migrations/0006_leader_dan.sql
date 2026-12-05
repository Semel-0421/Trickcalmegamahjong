-- Each promotion above the existing leader starting balance costs 250 points.
-- Keep the remainder, including all surplus once the player reaches ninth dan.
UPDATE progress
SET rank_stage = 5 + MIN(9, (rank_points - 250) / 250),
    rank_points = rank_points - 250 * MIN(9, (rank_points - 250) / 250)
WHERE rank_stage = 5 AND rank_points >= 500;
