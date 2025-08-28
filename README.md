# Codigo x Superteam – Metaplex Core Anchor Demo

### 🚀 What this repo does

- Creates a **Metaplex Core Collection**
- Mints an **NFT asset** into that collection
- Attaches **ImmutableMetadata** + **Royalties plugin** at mint time

This shows off **plugins, collections, minting, and metadata immutability** in a clean Anchor program.

---

### 🛠 Requirements

- Solana CLI v2.x
- Anchor v0.31.1 (preferred)  
  If `mpl-core` conflicts, downgrade both `anchor-lang` + `anchor-spl` to `0.30.1`.

---

### ▶️ Quickstart

```bash
# Start local validator
solana-test-validator -q &

# Install deps
yarn

# Build program
anchor build

# Run tests
anchor test
```
