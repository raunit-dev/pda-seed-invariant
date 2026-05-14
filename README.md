# pda-seed-invariant

Minimal Anchor example of a PDA invariant strategy.

## Verified Findings
1. `admin_create_profile` still pays PDA derivation cost (`find_program_address`).
2. Doing the same check via declarative `seeds`/`bump` would be similar CU in that instruction.
3. The real optimization is on hot paths: `update_bio` skips seed re-derivation and only does:
   - account type/owner validation (`Account<UserProfile>`)
   - authority equality check (`profile.authority == signer`)

## Why This Is Safe
Creation paths enforce a global invariant: every `UserProfile` must be created at the canonical PDA for `["profile", user]`.

Given that invariant, re-deriving PDA in every update is redundant.

## Critical Rule
Any new init or migration path for `UserProfile` must enforce the same PDA derivation logic. One loose path reopens seed-divergence spoofing risk.
