# Public-test fix 3 — riichi auto-tsumogiri, ability prompt nag

- `client/src/ui/settings.ts` `autoActionFor`: after my riichi, the drawn tile is discarded automatically (same 350 ms delay as other auto actions), whatever the 쯔모기리 toggle says. It stops when tsumo is legal, when a closed/added kan or an ability use is legal, or when an ability prompt is open.
- `client/src/ui/abilityPrompt.ts`: the optional prompts' "그대로" button is now "이번 국은 그만"; it hides that prompt kind until the next hand (key: round, dealer, honba, kind). Mandatory choices (tile picks) have no such button and are unchanged.
- Tests: `settings.test.ts` riichi auto-tsumogiri (throws; stops for tsumo/kan/prompt); `abilityPrompt.test.ts` closed prompt stays hidden this hand, returns next hand.
- Note: when a prompt is muted, the plain ability button in the action bar is still shown, so the ability stays usable.
