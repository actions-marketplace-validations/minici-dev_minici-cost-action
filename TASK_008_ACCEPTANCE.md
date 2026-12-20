# TASK-008 acceptance (remove MINICI_INTERNAL_REASONER)
1. No repo or config sets the variable: checked ~/.zshrc, ~/.claude/settings.json, ~/minici-edge/.env, ~/tt/switch, and ~/personal. Only readers existed.
2. `grep -rn MINICI_INTERNAL_REASONER crates` is empty (jev.rs branch, main.rs help text, telemetry.rs comment removed).
3. The default endpoint is now only the explicit one (MINICI_JEV_URL, MINICI_SYSTEMONE_URL, JEV_SYSTEMONE_URL).
4. cargo test passes (74 unit, 20 integration).
