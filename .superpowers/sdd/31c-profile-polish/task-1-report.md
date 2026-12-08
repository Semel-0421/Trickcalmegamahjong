# Profile polish — implementation and verification

- Scope: vertical tab keyboard navigation, loading feedback for opponent and game-length filters, and removal of the retired browser-only stats key at startup.
- Verified: TypeScript typecheck and 38 focused Vitest tests passed. The two new tests failed on the previous implementation before the fix.
- Playtest: One authenticated browser seat completed a hanchan against three bots with automated legal actions on an isolated server and database. The resulting profile showed one game, ten rounds, and first place. The account summary also showed one game; the human-only filter showed zero. Browser checks covered the old key removal, arrow navigation, and pending filter UI.
- Screenshots: 844×390 captures in D:/Trickcalmegamahjong/asset-work/profile-polish-20261209. The final standings capture timed out during the last hand presentation. Profile and account screenshots were captured by reconnecting to the same test database.
- Test listeners were stopped. The optional no-scroll script was stopped after it used its default live endpoint and opened a temporary guest room. Its partial output is excluded from verification.
- Review and merge are pending.
