# Notes for Claude on the fork

Rules of the upstream project are in `AGENTS.md`. Below: what already went wrong here.

## Lessons

- **A failed account lookup in hybrid mode must refuse the login (2026-12-29).** `is_premium_username` answered `false` on any HTTP error, so during an outage or a
  rate limit of the account service anybody could join offline under a premium name. A security check that cannot run answers "unknown", never "no".
- **Hybrid mode is not offline mode for names (2026-12-29).** `/ban`, `/op`, `/whitelist` and plugin profile lookups gave the offline UUID to a premium name the
  server had not seen, so the ban did nothing. Code that turns a name into a UUID checks `Roster::hybrid_auth` next to `online_mode`.
- **A cache keyed by client input needs a hard size limit**: dropping only expired entries does not bound it.
- **A crash loop must not take the whole Java layer out (2026-12-29).** The crash review skipped any native plugin after two crashes in a row. For `openbukkit` that
  is every Java plugin, the login plugin included, so the next start was open to anybody.
- **A player read must try the lent data first (2026-12-29).** While a player's own packet is handled (`PlayerInteractEvent`), its data is out of the level:
  `entities.player(id)` is `None`, so `Player.getCooldown` threw "not loaded or not found" into the plugin's handler. Read `lent_attributes` first, as `player_get` does.
- **Merging an upstream release (2026-12-31, beta.43).** Fork patches live in `bridge/profiles.rs` (hybrid-auth name rule), `world/chunks/access.rs` (wait for an
  accessible 3×3) and `net/conn/hybrid.rs`. A resolved hunk left a doubled `continue;`, and `hybrid.rs` broke without any conflict when `End::Timeout` gained a
  reason. Re-read every resolved hunk and build before committing.
