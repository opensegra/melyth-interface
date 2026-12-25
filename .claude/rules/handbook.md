---
paths:
  - "handbook/**"
---
# Handbook

- A decision entry is `## D-n · <sentence>`, then `**Where:** <paths>` (every path exists), then the why and the rule.
- Add its row to `handbook/decisions/README.md` in ID order.
- Claim IDs from a block in `../melyth-engine/handbook/decisions/id-blocks.toml`, with the branch listed in the block's `branches`.
- When a decision replaces another, edit the old entry's rule or say "superseded by D-n" in it; never leave two live rules.
- When the handbook disagrees with the code, the code is right: fix the handbook in the same PR.
- `handbook/generated/*` is written by generators only.
- The other repositories keep their own `handbook/decisions/`. IDs are unique across all three, and an entry elsewhere
  is named by its ID alone. A decision that changes the contract has an entry in each repository, each naming the other.
- The `handbook` gate reads all three handbooks. It checks only the pages the branch changed, plus ID uniqueness and index agreement.
