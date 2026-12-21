# Map-coloring lab in Python and Rust

## Three colors with local constraints

Assign a color to every region from its allowed domain. Regions joined by an edge must receive different colors. An empty domain is a real contradiction; an empty map has the valid empty assignment. The solver chooses the region with the fewest remaining legal colors, breaking ties by index, then tries colors in ascending order. Backtracking discards a tentative choice when it cannot be extended to a full coloring.

- [Python implementation](examples/csp.py)
- [Rust implementation](examples/csp.rs)

From the repository root:

```sh
python3 examples/csp.py
rustc --edition=2021 -D warnings -O examples/csp.rs -o /tmp/rich-csp
/tmp/rich-csp
```

## Check against enumeration

Each implementation checks all 64 graphs on four labeled regions against 625 domain configurations, using the same five test masks at each region. The oracle independently scans all 81 color vectors for each instance. It checks whether a solution exists, while the solver's returned colors are separately checked for valid domains and edges. Fixed cases cover a triangle with one assigned color, an infeasible two-color triangle, and the empty map.

Expected output in both languages:

```text
fixed triangle: 0 1 2; graph/domain cases: 40000; unsatisfiable: 30108
```

This is a bounded model of finite constraint search, not a claim about full constraint propagation or the speed of general-purpose solvers.
