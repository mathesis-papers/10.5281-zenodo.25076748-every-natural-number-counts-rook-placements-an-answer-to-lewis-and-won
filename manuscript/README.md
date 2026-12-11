# Complete rook-placement counts

This package gives a square crossword grid with exactly r complete non-attacking rook placements for every nonnegative integer r. It answers the existence part of Lewis and Won's Question 4.2 in *Non-attacking rook placements on crossword grids*, arXiv:2609.03081v1, Section 4.2, p. 22. Singleton words are allowed.

Authors, in order: Haobo Ma (ChronoAI Pte Ltd, Singapore); Wenlin Zhang (National University of Singapore; ChronoAI Pte Ltd, Singapore).

Files: `note.tex`, `note.pdf`, `metadata.json`, `verify.rs`, `verification.txt`, and this README. License: CC BY 4.0.

Build the manuscript using Tectonic 0.17.0:

```sh
tectonic --untrusted note.tex
```

Alternatively, use a TeX Live installation with the packages named in the preamble:

```sh
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error note.tex
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error note.tex
```

Run the exact finite checks using stable Rust 1.82 or later, with no external crates:

```sh
rustc --edition=2021 -O verify.rs -o verify
./verify > verification-new.txt
diff -u verification.txt verification-new.txt
```

The checker extracts maximal contiguous white runs directly from the cell coordinates, enumerates perfect matchings with forced-edge propagation, and compares the complete enumerated placement set with the explicit candidates for every `1 <= r <= 120`. It also checks the zero-count witness and three small controls. For `1 <= r <= 120` it checks edge connectedness, the `6r-5` white-cell count, across lengths at most three, and the rectangular bounds. An independent residual-word-sum enumerator checks all nonnegative integer fillings for `1 <= r <= 8` and `0 <= m <= 5` against the complete set of sums of indexed placements; the 3,002 fillings agree with the binomial coefficient and prefix-sum formulas. Its integer arithmetic is exact. The finite range does not supply the universal proof, which is given in the manuscript.

The formal declarations and definitions corresponding to the construction are available at this fixed revision:

- [CrosswordRookCounts.lean](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCounts.lean)
- [CrosswordRookCountsDefs.lean](https://github.com/the-omega-institute/trureturing/blob/c1d3880e32babbe5a94fb7b3da8a028e540d1b53/D5/S3/Combinatorics/CrosswordRookCountsDefs.lean)

The declaration `D5.S3.Combinatorics.CrosswordRookCounts.result` gives universal existence. `candidate_is_placement`, `placement_eq_candidate`, and `candidate_injective` supply the positive-count bijection; `zero_rook_count` supplies the zero example. The positive branch of `result` uses the side length `gridSize r = max 5 (2*r - 1)`. Corollary 2 proves the connected rectangular realization and white-cell count. Corollary 3 identifies the fractional placement polytope with the standard simplex. Corollary 4 proves the exact integer-filling count and unique decomposition into complete placements. These three corollaries have written proofs; the linked Lean declarations cover the ordinary square-grid theorem and explicit bijection. The characterization of all grids with a prescribed count, and restrictions to permutation grids, are separate questions.
