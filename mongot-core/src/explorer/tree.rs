//! 数据库树遍历

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 树节点 ID
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeNodeId(pub String);

impl TreeNodeId {
    pub fn server(name: &str) -> Self {
        Self(format!("server:{}", name))
    }

    pub fn database(name: &str) -> Self {
        Self(format!("database:{}", name))
    }

    pub fn collection(db: &str, name: &str) -> Self {
        Self(format!("collection:{}:{}", db, name))
    }
}

/// 节点类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeNodeType {
    Server,
    Database,
    Collection,
    Index,
}

/// 数据库树节点
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub id: TreeNodeId,
    pub node_type: TreeNodeType,
    pub name: String,
    pub parent_id: Option<TreeNodeId>,
    pub children: Vec<TreeNodeId>,
    pub expanded: bool,
    pub loaded: bool,
}

/// 数据库树
#[derive(Debug, Clone, Default)]
pub struct DbTree {
    nodes: HashMap<TreeNodeId, TreeNode>,
    root: Vec<TreeNodeId>,
}

impl DbTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: TreeNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn remove_node(&mut self, id: &TreeNodeId) {
        self.nodes.remove(id);
    }

    pub fn get_node(&self, id: &TreeNodeId) -> Option<&TreeNode> {
        self.nodes.get(id)
    }

    pub fn get_node_mut(&mut self, id: &TreeNodeId) -> Option<&mut TreeNode> {
        self.nodes.get_mut(id)
    }

    pub fn get_children(&self, id: &TreeNodeId) -> Vec<&TreeNode> {
        self.nodes
            .get(id)
            .map(|n| n.children.iter().filter_map(|c| self.nodes.get(c)).collect())
            .unwrap_or_default()
    }

    pub fn toggle_expand(&mut self, id: &TreeNodeId) {
        if let Some(node) = self.nodes.get_mut(id) {
            node.expanded = !node.expanded;
        }
    }

    pub fn roots(&self) -> &[TreeNodeId] {
        &self.root
    }

    pub fn add_root(&mut self, id: TreeNodeId) {
        self.root.push(id);
    }
}