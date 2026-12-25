//! Static dependency graphs for catalogs of powerups.
//!
//! A graph is built from flow steps that reference another powerup. It is a
//! read-only view: edges are resolved next to the parent flow first, then by
//! catalog name. Missing children and cycles are reported instead of being
//! hidden, which makes the graph useful in CI (`powerup graph --check`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::catalog::Catalog;
use crate::error::Result;
use crate::validate::LoadedPowerup;

/// One node in a catalog graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub name: String,
    pub version: String,
    pub kind: &'static str,
    pub category: String,
    pub path: String,
}

/// One flow edge. `to` is absent when the target cannot be resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub from: String,
    pub step: String,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    pub resolved: bool,
}

/// A child powerup reference that does not point at a catalog node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphMissing {
    pub from: String,
    pub step: String,
    pub target: String,
}

/// A catalog entry that could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphProblem {
    pub path: String,
    pub message: String,
}

/// The complete dependency graph for one catalog root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerupGraph {
    pub root: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub cycles: Vec<Vec<String>>,
    pub missing: Vec<GraphMissing>,
    pub problems: Vec<GraphProblem>,
}

impl PowerupGraph {
    /// True when the graph has a cycle, a missing child or an invalid entry.
    pub fn has_errors(&self) -> bool {
        !self.cycles.is_empty() || !self.missing.is_empty() || !self.problems.is_empty()
    }

    /// Graphviz DOT output, including unresolved edges as dashed red lines.
    pub fn to_dot(&self) -> String {
        let mut output = String::from("digraph powerups {\n  rankdir=LR;\n");
        output.push_str("  node [shape=box, style=\"rounded\", fontname=\"Helvetica\"];\n");
        for node in &self.nodes {
            output.push_str(&format!(
                "  \"{}\" [label=\"{}\\n{}\"];\n",
                dot_escape(&node.name),
                dot_escape(&node.name),
                dot_escape(node.kind)
            ));
        }
        for edge in &self.edges {
            let target = edge.to.as_deref().unwrap_or(&edge.target);
            if edge.resolved {
                output.push_str(&format!(
                    "  \"{}\" -> \"{}\" [label=\"{}\"];\n",
                    dot_escape(&edge.from),
                    dot_escape(target),
                    dot_escape(&edge.step)
                ));
            } else {
                output.push_str(&format!(
                    "  \"{}\" -> \"{}\" [label=\"{} (missing)\", style=dashed, color=\"#d9534f\"];\n",
                    dot_escape(&edge.from),
                    dot_escape(target),
                    dot_escape(&edge.step)
                ));
            }
        }
        output.push_str("}\n");
        output
    }
}

/// Scans `root` and resolves every flow child reference.
///
/// Relative child directories are loaded even when they are nested inside a
/// powerup and therefore not part of the catalog's own entries. This keeps
/// examples such as `greeting-flow/hello` visible in the graph.
pub fn build_graph(root: &Path) -> Result<PowerupGraph> {
    let catalog = Catalog::scan(root)?;
    let mut builder = GraphBuilder::default();
    for entry in &catalog.entries {
        builder.insert(entry.powerup.clone());
    }

    let mut problems: Vec<GraphProblem> = catalog
        .problems
        .iter()
        .map(|problem| GraphProblem {
            path: problem.path.display().to_string(),
            message: problem.error.to_string(),
        })
        .collect();

    let mut edges = Vec::new();
    let mut pending: Vec<String> = builder.by_name.keys().cloned().collect();
    let mut processed = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if !processed.insert(name.clone()) {
            continue;
        }
        let Some(parent_root) = builder
            .by_name
            .get(&name)
            .map(|powerup| powerup.root().to_path_buf())
        else {
            continue;
        };
        let steps = builder
            .by_name
            .get(&name)
            .and_then(|powerup| powerup.manifest().flow.as_ref())
            .map(|flow| flow.steps.clone())
            .unwrap_or_default();

        for step in steps {
            let Some(target) = step.powerup else {
                continue;
            };
            let resolved = builder.resolve(&parent_root, &target);
            if let Some(to) = &resolved {
                pending.push(to.clone());
            }
            edges.push(GraphEdge {
                from: name.clone(),
                step: step.id,
                target,
                to: resolved,
                resolved: false,
            });
        }
    }

    for edge in &mut edges {
        edge.resolved = edge.to.is_some();
    }
    edges.sort_by(|left, right| {
        left.from
            .cmp(&right.from)
            .then_with(|| left.step.cmp(&right.step))
            .then_with(|| left.target.cmp(&right.target))
    });

    let missing = edges
        .iter()
        .filter(|edge| !edge.resolved)
        .map(|edge| GraphMissing {
            from: edge.from.clone(),
            step: edge.step.clone(),
            target: edge.target.clone(),
        })
        .collect();

    let mut adjacency: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for edge in &edges {
        if let Some(target) = &edge.to {
            adjacency
                .entry(edge.from.clone())
                .or_default()
                .push(target.clone());
        }
    }
    for targets in adjacency.values_mut() {
        targets.sort();
        targets.dedup();
    }
    let cycles = find_cycles(&adjacency);

    let mut nodes: Vec<GraphNode> = builder.nodes.into_values().collect();
    nodes.sort_by(|left, right| left.name.cmp(&right.name));
    problems.extend(builder.problems);
    problems.sort_by(|left, right| left.path.cmp(&right.path));

    Ok(PowerupGraph {
        root: root.display().to_string(),
        nodes,
        edges,
        cycles,
        missing,
        problems,
    })
}

#[derive(Default)]
struct GraphBuilder {
    by_name: BTreeMap<String, LoadedPowerup>,
    roots: BTreeMap<PathBuf, String>,
    nodes: BTreeMap<String, GraphNode>,
    problems: Vec<GraphProblem>,
}

impl GraphBuilder {
    fn insert(&mut self, powerup: LoadedPowerup) -> bool {
        let root = powerup
            .root()
            .canonicalize()
            .unwrap_or_else(|_| powerup.root().to_path_buf());
        if self.roots.contains_key(&root) {
            return false;
        }
        let name = powerup.name().to_owned();
        if let Some(existing) = self.by_name.get(&name) {
            if existing.root() != powerup.root() {
                self.problems.push(GraphProblem {
                    path: powerup.root().display().to_string(),
                    message: format!(
                        "duplicate powerup name `{name}`; already loaded from `{}`",
                        existing.root().display()
                    ),
                });
            }
            return false;
        }
        self.roots.insert(root, name.clone());
        self.nodes.insert(
            name.clone(),
            GraphNode {
                name: name.clone(),
                version: powerup.version().to_owned(),
                kind: powerup.manifest().kind.as_str(),
                category: powerup.category().to_owned(),
                path: powerup.root().display().to_string(),
            },
        );
        self.by_name.insert(name, powerup);
        true
    }

    fn resolve(&mut self, parent: &Path, target: &str) -> Option<String> {
        let candidate = parent.join(target);
        if let Ok(canonical) = candidate.canonicalize() {
            if let Some(name) = self.roots.get(&canonical) {
                return Some(name.clone());
            }
            return match LoadedPowerup::load(&canonical) {
                Ok(child) => {
                    let name = child.name().to_owned();
                    self.insert(child);
                    Some(name)
                }
                Err(error) => {
                    self.problems.push(GraphProblem {
                        path: canonical.display().to_string(),
                        message: error.to_string(),
                    });
                    None
                }
            };
        }
        self.by_name.contains_key(target).then(|| target.to_owned())
    }
}

fn find_cycles(adjacency: &BTreeMap<String, Vec<String>>) -> Vec<Vec<String>> {
    let mut cycles = Vec::new();
    let mut visited = BTreeSet::new();
    let mut stack = Vec::new();
    let mut in_stack = BTreeSet::new();

    for node in adjacency.keys() {
        visit(
            node,
            adjacency,
            &mut visited,
            &mut stack,
            &mut in_stack,
            &mut cycles,
        );
    }

    cycles.sort();
    cycles
}

fn visit(
    node: &str,
    adjacency: &BTreeMap<String, Vec<String>>,
    visited: &mut BTreeSet<String>,
    stack: &mut Vec<String>,
    in_stack: &mut BTreeSet<String>,
    cycles: &mut Vec<Vec<String>>,
) {
    if !visited.insert(node.to_owned()) {
        return;
    }
    in_stack.insert(node.to_owned());
    stack.push(node.to_owned());

    if let Some(targets) = adjacency.get(node) {
        for target in targets {
            if in_stack.contains(target) {
                let start = stack.iter().position(|name| name == target).unwrap_or(0);
                let mut cycle = stack[start..].to_vec();
                normalize_cycle(&mut cycle);
                if !cycles.contains(&cycle) {
                    cycles.push(cycle);
                }
            } else if !visited.contains(target) {
                visit(target, adjacency, visited, stack, in_stack, cycles);
            }
        }
    }

    stack.pop();
    in_stack.remove(node);
}

fn normalize_cycle(cycle: &mut [String]) {
    let Some(index) = cycle
        .iter()
        .enumerate()
        .min_by(|(_, left), (_, right)| left.cmp(right))
        .map(|(index, _)| index)
    else {
        return;
    };
    cycle.rotate_left(index);
}

fn dot_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_a_cycle_to_its_smallest_name() {
        let mut cycle = vec!["c".to_owned(), "a".to_owned(), "b".to_owned()];
        normalize_cycle(&mut cycle);
        assert_eq!(cycle, ["a", "b", "c"]);
    }

    #[test]
    fn escapes_dot_labels() {
        assert_eq!(dot_escape("a\"b\\c"), "a\\\"b\\\\c");
    }
}
