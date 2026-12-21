"""Color a small undirected map with three colors and per-region domains."""
from itertools import product

COLORS = range(3)


def solve(domains, edges):
    """Return one deterministic coloring or None."""
    assigned = {}
    neighbors = [set() for _ in domains]
    for a, b in edges:
        neighbors[a].add(b)
        neighbors[b].add(a)

    def search():
        if len(assigned) == len(domains):
            return tuple(assigned[i] for i in range(len(domains)))

        def remaining(i):
            forbidden = {assigned[j] for j in neighbors[i] if j in assigned}
            return [c for c in COLORS if domains[i] & (1 << c) and c not in forbidden]

        pairs = [(i, remaining(i)) for i in range(len(domains)) if i not in assigned]
        i, options = min(pairs, key=lambda pair: (len(pair[1]), pair[0]))
        for color in options:
            assigned[i] = color
            answer = search()
            if answer is not None:
                return answer
            del assigned[i]
        return None

    return search()


def valid(colors, domains, edges):
    return all(mask & (1 << c) for mask, c in zip(domains, colors)) and all(
        colors[a] != colors[b] for a, b in edges
    )


def main():
    triangle = [(0, 1), (0, 2), (1, 2)]
    assert solve((7, 7, 4), triangle) == (0, 1, 2)
    assert solve((3, 3, 3), triangle) is None
    assert solve((), []) == ()
    edges4 = [(a, b) for a in range(4) for b in range(a + 1, 4)]
    tuples4 = list(product(COLORS, repeat=4))
    count = unsat = 0
    for graph in range(64):
        edges = [edge for i, edge in enumerate(edges4) if graph & (1 << i)]
        for domains in product((0, 1, 2, 3, 7), repeat=4):
            witness = solve(domains, edges)
            oracle = any(valid(c, domains, edges) for c in tuples4)
            assert (witness is not None) == oracle
            assert witness is None or valid(witness, domains, edges)
            count += 1
            unsat += witness is None
    print(f"fixed triangle: 0 1 2; graph/domain cases: {count}; unsatisfiable: {unsat}")


if __name__ == "__main__":
    main()
