# Profile System PDA Pattern (Anchor)

This repo is a minimal example of reducing compute by moving PDA seed verification to account creation time.

## 1) Move The Check To Runtime (Creation Path)
In `admin_create_profile`, the `profile` account is created with `init` (no `seeds` constraint), then verified manually:
- derive expected PDA with `Pubkey::find_program_address([b"profile", user_key])`
- enforce `require_keys_eq!(profile.key(), expected_pda, ...)`

This still pays hashing cost in the creation instruction, but establishes a **global invariant**:
- a `UserProfile` can only be initialized at its canonical PDA address.

## 2) Close Seed Divergence Attack Surface
Because every creation path is locked to the same seed formula, `update_bio` can skip re-deriving seeds and rely on:
- Discriminator/owner check (`Account<UserProfile>`)
- Authority check (`profile.authority == signer`)

That replaces a repeated cryptographic check with a cheaper data check on execution paths.

## Important Rule
If you add any new instruction that initializes or migrates `UserProfile`, it must enforce the same PDA derivation logic. One loose init path reopens spoofing risk.
