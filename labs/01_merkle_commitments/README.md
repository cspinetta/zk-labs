# 🧪 Lab 01 – Merkle Commitments

## 🎯 Goal
Explore how **Merkle trees** can be used as cryptographic commitments that provide a compact, tamper-evident summary of a dataset.  
The goal is to understand how a single root hash can represent trust in a large or distributed dataset and how inclusion proofs make verification efficient without exposing all data.

Merkle trees are one of the foundational tools in modern cryptography and distributed systems. They enable **efficient verification without full data disclosure**, an idea that extends naturally into **Zero-Knowledge proofs**.  
This lab builds intuition for how verifiable integrity and privacy coexist in many modern cryptographic protocols.

## 💡 Question
How can we commit to a large dataset in a way that allows others to verify individual elements without revealing or recomputing the whole set?

## ⚙️ Approach
1. Implement a simple Merkle tree using a standard hash function (e.g., SHA-256).  
2. Compute the **root hash** as the cryptographic commitment.  
3. Generate an **inclusion proof** for a leaf and verify it using only the root and the proof.  
4. Analyze trade-offs between **security**, **proof size**, and **efficiency**.

## 🧩 Result
| Metric | Value |
|--------|-------|
| Proof length | O(log n) nodes (32 bytes each) |
| Verification time | O(log n) hash operations |
| Hash algorithm | SHA-256 with domain separation |
| Tree structure | Binary tree with duplicate padding |
| Domain separation | Leaf: 0x00, Node: 0x01 |

## 🧠 Learnings
- A Merkle tree provides **logarithmic proof size** relative to the dataset size, making it scalable for verification.  
- The **root hash** serves as a compact, public commitment to the entire dataset.  
- This principle underlies many blockchain and Zero-Knowledge systems, where data integrity must be provable without revealing raw data.  
- Understanding this structure creates a bridge toward more advanced experiments in **succinct proofs** and **verifiable computation**.

## 🚀 Next Steps
The next lab explores how to **prove knowledge of a preimage** for a public hash — an introduction to **zkSNARK circuits** and constraint-based reasoning.
