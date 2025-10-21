use lab01_merkle_commitments::{MerkleTree, verify};
use proptest::prelude::*;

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

#[test]
fn merkle_negative_tests() {
    let leaves: Vec<Vec<u8>> = vec![
        b"alpha".to_vec(),
        b"beta".to_vec(),
        b"gamma".to_vec(),
        b"delta".to_vec(),
    ];

    let tree = MerkleTree::build_from_leaves_bytes(&leaves);
    let root = tree.root();

    // Test 1: Wrong leaf content
    let proof = tree.prove(0);
    assert!(!verify(&root, b"wrong-content", &proof));

    // Test 2: Wrong sibling order (swap left/right once)
    let mut wrong_proof = tree.prove(0);
    if !wrong_proof.path.is_empty() {
        // Swap the sibling order for the first proof node
        wrong_proof.path[0].sibling_is_left = !wrong_proof.path[0].sibling_is_left;
        assert!(!verify(&root, &leaves[0], &wrong_proof));
    }

    // Test 3: Wrong index but same leaf content
    let proof_for_0 = tree.prove(0);
    let proof_for_1 = tree.prove(1);
    // Using proof for index 1 but claiming it's for index 0's content
    assert!(!verify(&root, &leaves[0], &proof_for_1));
    // Using proof for index 0 but claiming it's for index 1's content
    assert!(!verify(&root, &leaves[1], &proof_for_0));
}

#[test]
fn merkle_corrupted_sibling_fails() {
    let leaves = vec![b"alpha".to_vec(), b"beta".to_vec(), b"gamma".to_vec()];
    let tree = MerkleTree::build_from_leaves_bytes(&leaves);
    let root = tree.root();

    let mut proof = tree.prove(1);
    if let Some(first) = proof.path.first_mut() {
        first.sibling[0] ^= 0x01; // flip one bit
    }
    assert!(!verify(&root, &leaves[1], &proof));
}

#[test]
fn merkle_wrong_root_fails() {
    let a = vec![b"alpha".to_vec(), b"beta".to_vec()];
    let b = vec![b"alpha".to_vec(), b"betaX".to_vec()];

    let ta = MerkleTree::build_from_leaves_bytes(&a);
    let tb = MerkleTree::build_from_leaves_bytes(&b);

    let proof_a0 = ta.prove(0);
    assert!(!verify(&tb.root(), &a[0], &proof_a0));
}

#[test]
fn merkle_empty_tree() {
    let tree = MerkleTree::build_from_leaves_bytes(&[]);
    let root = tree.root();

    // Empty tree should have a single root (hash of empty leaf)
    let proof = tree.prove(0);
    assert!(verify(&root, b"", &proof));
}

#[test]
fn merkle_single_leaf() {
    let leaves = vec![b"single".to_vec()];
    let tree = MerkleTree::build_from_leaves_bytes(&leaves);
    let root = tree.root();

    let proof = tree.prove(0);
    assert!(verify(&root, &leaves[0], &proof));
}

#[test]
fn merkle_odd_leaf_count_behaves() {
    let leaves: Vec<Vec<u8>> = vec![
        b"a".to_vec(),
        b"b".to_vec(),
        b"c".to_vec(),
        b"d".to_vec(),
        b"e".to_vec(),
    ];
    let tree = MerkleTree::build_from_leaves_bytes(&leaves);
    let root = tree.root();

    for (i, leaf) in leaves.iter().enumerate() {
        let proof = tree.prove(i);
        assert!(
            verify(&root, leaf, &proof),
            "odd-count proof failed at idx {i}"
        );
    }
}

// Property tests using proptest
proptest! {
    #[test]
    fn merkle_property_tests(
        leaves in prop::collection::vec(prop::collection::vec(any::<u8>(), 1..=100), 1..=50)
    ) {
        let tree = MerkleTree::build_from_leaves_bytes(&leaves);
        let root = tree.root();

        // For each leaf, verify that the correct proof works
        for (i, leaf) in leaves.iter().enumerate() {
            let proof = tree.prove(i);
            assert!(verify(&root, leaf, &proof),
                "Failed for leaf {} at index {}",
                String::from_utf8_lossy(leaf), i);
        }

        // Verify that wrong leaf content fails
        for (i, leaf) in leaves.iter().enumerate() {
            let proof = tree.prove(i);
            let mut wrong_leaf = leaf.clone();
            if !wrong_leaf.is_empty() {
                wrong_leaf[0] = wrong_leaf[0].wrapping_add(1);
                assert!(!verify(&root, &wrong_leaf, &proof),
                    "Should have failed for modified leaf at index {}", i);
            }
        }
    }

    #[test]
    fn merkle_proof_consistency(
        leaves in prop::collection::vec(prop::collection::vec(any::<u8>(), 1..=50), 2..=20)
    ) {
        let tree = MerkleTree::build_from_leaves_bytes(&leaves);
        let root = tree.root();

        // Test that proof for index i only works for leaves[i]
        for i in 0..leaves.len() {
            let proof = tree.prove(i);

            // Should work for the correct leaf
            assert!(verify(&root, &leaves[i], &proof));

            // Should fail for any other leaf
            for (j, leaf) in leaves.iter().enumerate() {
                if i != j {
                    assert!(!verify(&root, leaf, &proof),
                        "Proof for index {} should not work for leaf at index {}", i, j);
                }
            }
        }
    }
}
