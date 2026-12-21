// Color a small undirected map with three colors and per-region domains.
type Edge = (usize, usize);

fn solve(domains: &[u8], edges: &[Edge]) -> Option<Vec<u8>> {
    let mut neighbors = vec![vec![]; domains.len()];
    for &(a, b) in edges {
        neighbors[a].push(b);
        neighbors[b].push(a);
    }
    fn search(domains: &[u8], neighbors: &[Vec<usize>], a: &mut [Option<u8>]) -> bool {
        let choice = (0..a.len()).filter(|&i| a[i].is_none()).map(|i| {
            let allowed = neighbors[i].iter().filter_map(|&j| a[j])
                .fold(domains[i], |mask, c| mask & !(1 << c));
            (i, allowed)
        }).min_by_key(|&(i, allowed)| (allowed.count_ones(), i));
        let Some((i, allowed)) = choice else { return true };
        for c in 0..3 {
            if allowed & (1 << c) != 0 {
                a[i] = Some(c);
                if search(domains, neighbors, a) { return true; }
                a[i] = None;
            }
        }
        false
    }
    let mut a = vec![None; domains.len()];
    search(domains, &neighbors, &mut a).then(|| a.into_iter().map(Option::unwrap).collect())
}

fn valid(colors: &[u8], domains: &[u8], edges: &[Edge]) -> bool {
    domains.iter().zip(colors).all(|(&d, &c)| d & (1 << c) != 0)
        && edges.iter().all(|&(a, b)| colors[a] != colors[b])
}

fn digits4(mut k: usize, base: usize) -> [usize; 4] {
    std::array::from_fn(|_| { let digit = k % base; k /= base; digit })
}

fn main() {
    let triangle = [(0, 1), (0, 2), (1, 2)];
    assert_eq!(solve(&[7, 7, 4], &triangle), Some(vec![0, 1, 2]));
    assert_eq!(solve(&[3, 3, 3], &triangle), None);
    assert_eq!(solve(&[], &[]), Some(vec![]));
    let edges4: Vec<_> = (0..4).flat_map(|a| ((a + 1)..4).map(move |b| (a, b))).collect();
    let options = [0, 1, 2, 3, 7];
    let (mut count, mut unsat) = (0, 0);
    for graph in 0..64 {
        let edges: Vec<_> = edges4.iter().copied().enumerate()
            .filter_map(|(i, e)| (graph & (1 << i) != 0).then_some(e)).collect();
        for k in 0..625 {
            let domains = digits4(k, 5).map(|i| options[i]);
            let witness = solve(&domains, &edges);
            let oracle = (0..81).any(|n| valid(&digits4(n, 3).map(|x| x as u8), &domains, &edges));
            assert_eq!(witness.is_some(), oracle);
            if let Some(c) = witness { assert!(valid(&c, &domains, &edges)); }
            else { unsat += 1; }
            count += 1;
        }
    }
    println!("fixed triangle: 0 1 2; graph/domain cases: {count}; unsatisfiable: {unsat}");
}
