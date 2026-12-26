#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cycle(u32);

#[derive(Debug)]
struct Visit {
    node: usize,
    next: usize,
}

#[derive(Debug)]
struct Search<'a> {
    edges: &'a [Vec<usize>],
    order: Vec<Option<u32>>,
    lowest: Vec<u32>,
    found: Vec<Option<Cycle>>,
    sizes: Vec<u32>,
    open: Vec<usize>,
    visited: u32,
}

pub(crate) fn find(edges: &[Vec<usize>]) -> Vec<Option<Cycle>> {
    let count = edges.len();
    let mut search = Search {
        edges,
        order: vec![None; count],
        lowest: vec![0; count],
        found: vec![None; count],
        sizes: Vec::new(),
        open: Vec::new(),
        visited: 0,
    };
    for root in 0..count {
        search.from(root);
    }
    let Search { found, sizes, .. } = search;
    let repeats = |(node, cycle): (usize, Option<Cycle>)| {
        let Cycle(id) = cycle?;
        let several = sizes.get(id as usize).is_some_and(|&size| size > 1);
        let itself = edges.get(node).is_some_and(|called| called.contains(&node));
        (several || itself).then_some(Cycle(id))
    };
    found.into_iter().enumerate().map(repeats).collect()
}

impl Search<'_> {
    fn from(&mut self, root: usize) {
        let mut path = Vec::new();
        self.enter(root, &mut path);
        while let Some(Visit { node, next }) = path.last_mut() {
            let node = *node;
            let called = self.edges.get(node).and_then(|called| called.get(*next)).copied();
            *next += 1;
            if let Some(called) = called {
                match self.order.get(called).copied().flatten() {
                    None => self.enter(called, &mut path),
                    Some(order) if self.found.get(called) == Some(&None) => self.lower(node, order),
                    Some(_) => {}
                }
                continue;
            }
            path.pop();
            let lowest = self.lowest.get(node).copied().unwrap_or(0);
            if let Some(caller) = path.last() {
                self.lower(caller.node, lowest);
            }
            if self.order.get(node) == Some(&Some(lowest)) {
                self.close(node);
            }
        }
    }

    fn enter(&mut self, node: usize, path: &mut Vec<Visit>) {
        let (Some(order @ None), Some(lowest)) = (self.order.get_mut(node), self.lowest.get_mut(node)) else { return };
        *order = Some(self.visited);
        *lowest = self.visited;
        self.visited += 1;
        self.open.push(node);
        path.push(Visit { node, next: 0 });
    }

    fn lower(&mut self, node: usize, to: u32) {
        if let Some(lowest) = self.lowest.get_mut(node) {
            *lowest = to.min(*lowest);
        }
    }

    fn close(&mut self, first: usize) {
        let id = u32::try_from(self.sizes.len()).unwrap_or(u32::MAX);
        let mut size = 0;
        while let Some(node) = self.open.pop() {
            size += 1;
            if let Some(cycle) = self.found.get_mut(node) {
                *cycle = Some(Cycle(id));
            }
            if node == first {
                break;
            }
        }
        self.sizes.push(size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn reachable(edges: &[Vec<usize>], from: usize) -> Vec<bool> {
        let mut seen = vec![false; edges.len()];
        let mut left = edges[from].clone();
        while let Some(node) = left.pop() {
            if !std::mem::replace(&mut seen[node], true) {
                left.extend(&edges[node]);
            }
        }
        seen
    }

    #[test]
    fn a_long_chain_needs_no_stack_of_its_own() {
        let count = 300_000;
        let mut edges: Vec<_> = (1..count).map(|next| vec![next]).collect();
        edges.push(vec![0]);
        let cycles = find(&edges);
        assert!(cycles.iter().all(|cycle| cycle.is_some() && *cycle == cycles[0]));
    }

    proptest! {
        #[test]
        fn two_functions_share_a_cycle_exactly_when_each_can_reach_the_other(
            edges in (1..9_usize).prop_flat_map(|count| prop::collection::vec(prop::collection::vec(0..count, 0..4), count))
        ) {
            let cycles = find(&edges);
            let reach: Vec<_> = (0..edges.len()).map(|node| reachable(&edges, node)).collect();
            for a in 0..edges.len() {
                prop_assert_eq!(cycles[a].is_some(), reach[a][a]);
                for b in 0..edges.len() {
                    if a != b {
                        prop_assert_eq!(cycles[a].is_some() && cycles[a] == cycles[b], reach[a][b] && reach[b][a]);
                    }
                }
            }
        }
    }
}
