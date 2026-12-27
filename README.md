# Agent Commerce Escrow on Stellar — feasibility spike

Escrow, evidence, and dispute layer for agent-to-agent commerce payments,
built as the feasibility spike for a Stellar Instawards sprint proposal
(Indonesia chapter). It maps a Superintelligence Labs commerce invoice
(quote → invoice → escrow → evidence → accept/dispute) to an on-chain
Soroban escrow.

**Status: testnet spike, verified live 27 Dec 2026. Not mainnet, not
audited, no custody of real funds.**

## What it does

- `create(invoice_id, buyer, seller, arbiter, token, amount)` — buyer
  authorizes; SEP-41 tokens move buyer → contract. One escrow per
  invoice id, ever (duplicate rejected).
- `release(invoice_id, evidence_hash)` — buyer accepts delivery evidence;
  funds move contract → seller; evidence hash recorded on-chain.
- `refund(invoice_id)` — named arbiter resolves a dispute; funds return
  contract → buyer.
- `get(invoice_id)` — read escrow state.

Why not just x402? x402 settles pay-per-request. It has no escrow, no
delivery evidence, and no dispute path when a seller agent fails to
deliver. This contract is that trust layer, designed to sit above an
x402 facilitator — not replace it.

## Verified on Stellar testnet (27 Dec 2026)

Contract: `CAORQWJCPIXVRHWG2KVWQQZ2IR2RERRSESWULWH4RLLMMLPP6OROLHAG`
WASM hash: `d172441d5f0584598bba2d6078a6e7cd642ca9f5407fe9a3093f2bed11076dbc` (4,795 bytes)
Token: native XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
Throwaway testnet accounts only (friendbot-funded, no real money).

| Step | Tx |
|---|---|
| Deploy | `8cd8842eb9c51080a4b711bcecd54a0a1b207b000fd348ef940d66198036b276` |
| Create escrow `inv-ghost-001` (5 XLM) | `f02ec5af2b7c41da7dca893d60331dd7733fbef8fdf4794184aa5280663b9a85` |
| Release with evidence hash | `4288d6fe5c82839f8e4a6c2955c8425d6b0f4bfc4058c05a1a294f90cb9c6afd` |
| Create escrow `inv-ghost-002` (3 XLM) | `51a5a43b6f3518dc01644f8f7e1fbbb884e39a2a4c34491b7c19c69ecc3e5159` |
| Arbiter refund (dispute path) | `04d0bc975f55209fdf73547a82f592126752a7e8209ca3fb4546e8a3c4e27c24` |

Explorer: https://stellar.expert/explorer/testnet/contract/CAORQWJCPIXVRHWG2KVWQQZ2IR2RERRSESWULWH4RLLMMLPP6OROLHAG

Final state read back on-chain: `inv-ghost-001` = Released with
`evidence_hash=sha256:demo-evidence-001`; seller balance 10,005 XLM
(friendbot 10,000 + 5 released). `inv-ghost-002` = Refunded.

Unit tests: 3/3 pass (release pays seller + records evidence + double
release rejected; refund returns to buyer; duplicate invoice rejected).

## Build & test

```sh
rustup target add wasm32v1-none
cargo test
stellar contract build
stellar keys generate buyer --network testnet --fund
stellar contract deploy --wasm target/wasm32v1-none/release/agent_escrow.wasm \
  --source-account buyer --network testnet --alias agent-escrow
```

## Sprint plan this spike de-risks (30 days)

1. Harden contract: timeouts, partial release, events, TTL management,
   USDC (SEP-41) end-to-end.
2. Bridge Superintelligence Labs commerce → Stellar testnet escrow,
   auditor veto fail-closed before release.
3. Two-agent demo: buy service → escrow → evidence → accept → release,
   plus dispute → refund; public tx hashes + video.

License: MIT.
