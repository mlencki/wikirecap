use std::{collections::BTreeMap, ops::RangeInclusive};

use anyhow::{Context, Result, anyhow};
use network_partitions::{
    clustering::Clustering, leiden::leiden, network::LabeledNetworkBuilder, quality::quality,
};
use rand::{SeedableRng, rngs::SmallRng};

/// A connection between two nodes, in no particular direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub weight: f64,
}

/// Higher values give more and smaller groups.
const RESOLUTION: f64 = 2.0;

/// The result depends a little on chance, so several seeds are tried and the best result is kept.
const SEEDS: RangeInclusive<u64> = 1..=20;
const ITERATIONS: usize = 10;

/// Divides nodes into groups with strong connections inside, using the Leiden algorithm.
/// Nodes without any connection are left out. The same edges always give the same groups,
/// as long as the versions of the library and of `rand` stay the same.
///
/// This is the only place that knows the library, so that it can be replaced.
pub fn find(edges: &[Edge]) -> Result<Vec<Vec<usize>>> {
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let labeled_edges = edges.iter().map(|edge| (edge.a, edge.b, edge.weight));
    let network = LabeledNetworkBuilder::new().build(labeled_edges, true);

    let mut best: Option<(f64, Clustering)> = None;
    for seed in SEEDS {
        let mut rng = SmallRng::seed_from_u64(seed);
        let (_, clustering) =
            leiden(network.compact(), None, Some(ITERATIONS), Some(RESOLUTION), None, &mut rng, true, None)
                .map_err(|error| anyhow!("Leiden failed: {error:?}"))?;
        let quality = quality(network.compact(), &clustering, Some(RESOLUTION), true)
            .map_err(|error| anyhow!("cannot rate the groups: {error:?}"))?;
        if best.as_ref().is_none_or(|(best_quality, _)| quality > *best_quality) {
            best = Some((quality, clustering));
        }
    }

    let (_, best) = best.context("no seed was tried")?;
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for item in &best {
        groups.entry(item.cluster).or_default().push(*network.label_for(item.node_id));
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    for group in &mut groups {
        group.sort_unstable();
    }
    groups.sort_unstable();
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Triangles of neighbouring numbers: 0-1-2, 3-4-5 and so on.
    fn triangles(count: usize) -> Vec<Edge> {
        let corners = (0..count).map(|index| index * 3);
        corners.flat_map(|a| [(a, a + 1), (a, a + 2), (a + 1, a + 2)]).map(|(a, b)| edge(a, b, 1.0)).collect()
    }

    fn edge(a: usize, b: usize, weight: f64) -> Edge {
        Edge { a, b, weight }
    }

    #[test]
    fn separates_groups_joined_by_a_weak_edge() {
        let mut edges = triangles(2);
        edges.push(edge(2, 3, 0.1));
        assert_eq!(find(&edges).unwrap(), [[0, 1, 2], [3, 4, 5]]);
    }

    #[test]
    fn weights_decide_where_a_node_belongs() {
        // At this resolution, a group never takes up a large part of a small network.
        let mut edges = triangles(10);
        edges.extend([edge(99, 0, 0.1), edge(99, 1, 0.1), edge(99, 4, 1.0), edge(99, 5, 1.0)]);
        assert_eq!(find(&edges).unwrap()[..2], [vec![0, 1, 2], vec![3, 4, 5, 99]]);
    }

    #[test]
    fn gives_the_same_result_every_time() {
        // A ring of triangles has many almost equally good answers.
        let mut edges = triangles(40);
        edges.extend((0..40).map(|index| edge(index * 3, (index * 3 + 4) % 120, 0.9)));
        let first = find(&edges).unwrap();
        for _ in 0..5 {
            assert_eq!(find(&edges).unwrap(), first);
        }
    }

    #[test]
    fn finds_nothing_without_edges() {
        assert_eq!(find(&[]).unwrap(), Vec::<Vec<usize>>::new());
    }
}
