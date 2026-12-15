# Plenty Notes: status

## Version

Released: **0.20.4 (beta)**, December 2026, Kotlin on plenty-apps 3c7eaa8 (VERSION_CODE 21). In the works: **0.21.0 (beta), rewritten in Rust** on Plenty Core (branch `rust`).

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Notes Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan's "keep flowing when the answers exist"), without waiting for a go.
- **Part 1 (15 Dec, in progress):** the engine (`crates/notes`), Plenty Core's pieces (branch `notes-core`), the app logic (`crates/logic`).
- **Next:** part 2 (the app crate, `android/`, workflows, GitHub's APK), part 3 (the Pixel 9a check), then 0.21.0 once Plenty Core is released with Notes' pieces.
- `docs/REWRITE.md` is the inventory (handover §9) with ticks.

## Decisions made for Declan

- 15 Dec: workspace as Warranty's (0.21.0, family answer 73; GPL-3.0-or-later; `crates/notes`; Plenty Core as a submodule at `notes-core`). The Kotlin app stays at the root until part 2, as Warranty's did.

## Held (waiting for Declan's go)

- None yet.

## Open questions

- None.

## For the Plenty Core chat

- Branch `notes-core` (from main 0.16.1, with 0.17.0 merged in): see Plenty Core's STATUS.

## For the Plenty Connect chat

- Handover §11 (Standard notes): Notes' backups follow answer 21 (no size limit where the server lists `backup-any-size`); "Move to a new phone" → "Transfer between devices" in the listing; Old versions screen and Find for `apps.py` when 0.21.0 is released.
