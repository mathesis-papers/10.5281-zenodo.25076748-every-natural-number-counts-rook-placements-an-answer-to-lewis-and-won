# Every natural number counts rook placements: an answer to Lewis and Won

**Authors:** Haobo Ma, Wenlin Zhang

The existence part of Lewis and Won's Question 4.2 in Non-attacking rook placements on crossword grids (arXiv:2609.03081v1, Section 4.2, p. 22) has an affirmative answer: every positive integer r is the number of complete non-attacking rook placements of a square crossword grid. A connected five-column construction with 6r-5 white cells fits in a square of side max(5,2r-1); choosing one central rook enumerates all placements. A separate example realizes zero. For r>=1, the fractional placement polytope is an (r-1)-simplex. For each integer m>=0, nonnegative integer fillings with word sum m have unique decompositions into multisets of m complete placements and number binom(m+r-1,r-1).

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25076749](https://doi.org/10.5281/zenodo.25076749)
- Concept DOI: [https://doi.org/10.5281/zenodo.25076748](https://doi.org/10.5281/zenodo.25076748)
- License: CC-BY-4.0
- Version: 3
- Mathesis record: [lewis-won-crossword-rook-counts](https://mathesis-omega-research.apps.chrono-ai.fun/papers/lewis-won-crossword-rook-counts?version=3)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Every natural number counts rook placements: an answer to Lewis and Won. Mathesis, version 3. https://doi.org/10.5281/zenodo.25076749

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCounts.lean) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCounts.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCounts.lean) | No public receipt |
| Corollary (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCounts.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
