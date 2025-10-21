use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

/// Domain separators (optional but good practice)
const LEAF_PREFIX: u8 = 0x00;
const NODE_PREFIX: u8 = 0x01;

/// Hash arbitrary bytes as a leaf: H(0x00 || data)
pub fn leaf_hash(data: &[u8]) -> Hash {
    let mut hasher = Sha256::new();
    hasher.update([LEAF_PREFIX]);
    hasher.update(data);
    hasher.finalize().into()
}

/// Hash two child nodes: H(0x01 || left || right)
fn node_hash(left: &Hash, right: &Hash) -> Hash {
    let mut hasher = Sha256::new();
    hasher.update([NODE_PREFIX]);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

#[derive(Debug, Clone)]
pub struct MerkleTree {
    /// layers[0] = leaves, layers.last() contains a single root
    layers: Vec<Vec<Hash>>,
}

impl MerkleTree {
    /// Build a Merkle tree from raw leaves (unhashed data).
    pub fn build_from_leaves_bytes(leaves: &[Vec<u8>]) -> Self {
        let mut current: Vec<Hash> = leaves.iter().map(|b| leaf_hash(b)).collect();
        if current.is_empty() {
            // Convention: empty tree root is hash of empty leaf
            current.push(leaf_hash(&[]));
        }
        let mut layers = vec![current.clone()];

        // Build up until we get a single root
        while current.len() > 1 {
            let mut next = Vec::with_capacity(current.len().div_ceil(2)); // Total nodes = leaves + 1 / 2 (binary tree formula)
            let mut i = 0;
            while i < current.len() {
                let left = &current[i];
                let right = if i + 1 < current.len() {
                    &current[i + 1]
                } else {
                    left
                }; // duplicate last if odd
                next.push(node_hash(left, right));
                i += 2;
            }
            layers.push(next.clone());
            current = next;
        }
        Self { layers }
    }

    pub fn leaf_count(&self) -> usize {
        self.layers.first().map(|v| v.len()).unwrap_or(0)
    }

    pub fn root(&self) -> Hash {
        self.layers.last().unwrap()[0]
    }

    /// Generate an inclusion proof for leaf index `idx` (0-based).
    pub fn prove(&self, mut idx: usize) -> Proof {
        let mut path: Vec<ProofNode> = Vec::new();
        for layer in &self.layers[..self.layers.len() - 1] {
            let is_right = idx % 2 == 1;
            let sibling_idx = if is_right { idx - 1 } else { idx + 1 };
            let sibling = if sibling_idx < layer.len() {
                layer[sibling_idx]
            } else {
                // If sibling is missing (odd count), sibling == self (duplicated)
                layer[idx]
            };
            // If current idx is right child, sibling is left; otherwise sibling is right.
            let sibling_is_left = is_right;
            path.push(ProofNode {
                sibling,
                sibling_is_left,
            });
            idx /= 2; // Move up one level.
        }
        Proof { path }
    }
}

#[derive(Debug, Clone)]
pub struct ProofNode {
    pub sibling: Hash,
    /// true if the sibling is on the left side at this level
    pub sibling_is_left: bool,
}

#[derive(Debug, Clone)]
pub struct Proof {
    pub path: Vec<ProofNode>,
}

/// Verify inclusion of a given leaf (raw bytes) under `root` using `proof`.
pub fn verify(root: &Hash, leaf_bytes: &[u8], proof: &Proof) -> bool {
    let mut acc = leaf_hash(leaf_bytes);
    for step in &proof.path {
        acc = if step.sibling_is_left {
            node_hash(&step.sibling, &acc)
        } else {
            node_hash(&acc, &step.sibling)
        };
    }
    &acc == root
}
