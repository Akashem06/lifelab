use serde::{Deserialize, Serialize};

use crate::ModelError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl NodeId {
    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub label: Option<String>,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    /// Length of the branch above this node, in substitutions per site.
    pub branch_length: f64,
}

/// Arena-allocated rooted tree. Children are always created before their parent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    pub fn add_leaf(&mut self, label: impl Into<String>) -> NodeId {
        self.push(Node {
            label: Some(label.into()),
            parent: None,
            children: Vec::new(),
            branch_length: 0.0,
        })
    }

    pub fn join(&mut self, children: &[(NodeId, f64)]) -> Result<NodeId, ModelError> {
        if let Some((id, _)) = children
            .iter()
            .find(|(c, _)| self.node(*c).parent.is_some())
        {
            return Err(ModelError::NodeAlreadyAttached(id.0));
        }
        let parent = self.push(Node {
            label: None,
            parent: None,
            children: children.iter().map(|(c, _)| *c).collect(),
            branch_length: 0.0,
        });
        for &(child, length) in children {
            let node = &mut self.nodes[child.index()];
            node.parent = Some(parent);
            node.branch_length = length;
        }
        Ok(parent)
    }

    pub fn from_newick(text: &str) -> Result<Self, ModelError> {
        crate::newick::parse(text)
    }

    pub fn set_label(&mut self, id: NodeId, label: Option<String>) {
        self.nodes[id.index()].label = label;
    }

    /// Renames every label `rename` maps; others stay as they are.
    pub fn relabel(&mut self, rename: impl Fn(&str) -> Option<String>) {
        for node in &mut self.nodes {
            if let Some(new) = node.label.as_deref().and_then(&rename) {
                node.label = Some(new);
            }
        }
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.index()]
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn root(&self) -> Result<NodeId, ModelError> {
        self.ids()
            .rev()
            .find(|&id| self.node(id).parent.is_none())
            .ok_or(ModelError::EmptyTree)
    }

    pub fn ids(&self) -> impl DoubleEndedIterator<Item = NodeId> {
        (0..self.nodes.len() as u32).map(NodeId)
    }

    /// Nodes in an order where every child precedes its parent.
    pub fn postorder(&self) -> impl Iterator<Item = NodeId> {
        self.ids()
    }

    pub fn leaves(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.ids().filter(|&id| self.node(id).children.is_empty())
    }

    pub fn to_newick(&self) -> Result<String, ModelError> {
        let mut out = String::new();
        self.write_newick(self.root()?, &mut out);
        out.push(';');
        Ok(out)
    }

    fn write_newick(&self, id: NodeId, out: &mut String) {
        let node = self.node(id);
        if !node.children.is_empty() {
            out.push('(');
            for (i, &child) in node.children.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                self.write_newick(child, out);
            }
            out.push(')');
        }
        if let Some(label) = &node.label {
            out.push_str(label);
        }
        if node.parent.is_some() {
            out.push_str(&format!(":{}", node.branch_length));
        }
    }

    fn push(&mut self, node: Node) -> NodeId {
        self.nodes.push(node);
        NodeId(self.nodes.len() as u32 - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three_taxa() -> Tree {
        let mut tree = Tree::default();
        let human = tree.add_leaf("human");
        let chimp = tree.add_leaf("chimp");
        let mouse = tree.add_leaf("mouse");
        let apes = tree.join(&[(human, 0.1), (chimp, 0.2)]).unwrap();
        tree.join(&[(apes, 0.3), (mouse, 0.5)]).unwrap();
        tree
    }

    #[test]
    fn writes_newick() {
        let newick = three_taxa().to_newick().unwrap();
        assert_eq!(newick, "((human:0.1,chimp:0.2):0.3,mouse:0.5);");
    }

    #[test]
    fn postorder_visits_children_first() {
        let tree = three_taxa();
        let order: Vec<_> = tree.postorder().collect();
        for id in tree.ids() {
            let pos = |n| order.iter().position(|&x| x == n).unwrap();
            for &child in &tree.node(id).children {
                assert!(pos(child) < pos(id));
            }
        }
    }

    #[test]
    fn refuses_to_reparent() {
        let mut tree = three_taxa();
        let err = tree.join(&[(NodeId(0), 1.0)]).unwrap_err();
        assert_eq!(err, ModelError::NodeAlreadyAttached(0));
    }
}
