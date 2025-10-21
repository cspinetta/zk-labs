use lab01_merkle_commitments::{MerkleTree, verify};

#[test]
fn merkle_basic_inclusion() {
    let leaves: Vec<Vec<u8>> = vec![
        b"alpha".to_vec(),
        b"beta".to_vec(),
        b"gamma".to_vec(),
        b"delta".to_vec(),
        b"epsilon".to_vec(),
    ];

    let tree = MerkleTree::build_from_leaves_bytes(&leaves);
    let root = tree.root();

    // Prove membership for each leaf
    for (i, leaf) in leaves.iter().enumerate() {
        let proof = tree.prove(i);
        assert!(verify(&root, leaf, &proof));
    }

    // Negative test: wrong leaf
    let proof = tree.prove(0);
    assert!(!verify(&root, b"not-alpha", &proof));
}
