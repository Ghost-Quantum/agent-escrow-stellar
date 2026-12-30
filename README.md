# Agent Commerce Escrow on Stellar

**x402 settles the payment. This contract settles the trust.**

Agent payments on Stellar (x402 / MPP) are pay-per-request: money moves
before anyone proves the work was delivered. When a seller agent fails to
deliver, there is no escrow, no delivery evidence, and no dispute path.
Agent Commerce Escrow is that missing layer — a Soroban escrow where a
buyer agent funds an invoice, release requires buyer approval bound to an
evidence hash, and a named arbiter can refund on dispute. It sits above an
x402 facilitator, not instead of one.

**Status: live on Stellar testnet, verified 30 Dec 2026. Not mainnet, not
audited, no custody of real funds.**

## Judge path (60 seconds)

1. Contract on explorer: https://stellar.expert/explorer/testnet/contract/CCXPJPYRA7TKWUMXCWYKMWGFAY4P7T2BM5VJTLUYGSQV456JMCEXKJVA
2. Two settled escrows, both paths: `inv-orbit-001` Released with evidence
   hash, `inv-orbit-002` Refunded by arbiter (tx table below).
3. Reproduce: `cargo test` (6/6) or `bash scripts/demo.sh` (fresh deploy +
   escrow → release on testnet, throwaway friendbot accounts).

## Why this is not another policy vault

Most agent-payment builds cap *how much* an agent may spend. This contract
answers the other half: *was the work delivered?*

| Layer | Question it settles | Mechanism |
|---|---|---|
| x402 / MPP | Can the agent pay per request? | HTTP 402 payment |
| Policy vaults | How much may the agent spend? | Caps, allowlists, expiry |
| **This escrow** | **Was delivery proven before money moved?** | **Invoice escrow, evidence-hash-bound release, arbiter refund** |

Spending caps do not help when a seller agent takes payment and never
delivers. Escrow with recorded delivery evidence does.

## Who it is for

- **Agent marketplaces** selling services agent-to-agent (data, compute,
  API work) where delivery is not instant or not guaranteed.
- **Buyer agents** that need a refund path when a seller agent disappears.
- **Seller agents** that need proof the money is locked before they work.

## What it does

- `create(invoice_id, buyer, seller, arbiter, token, amount)` — buyer
  authorizes; SEP-41 tokens move buyer → contract. One escrow per invoice
  id, ever (duplicates rejected, zero amounts rejected).
- `release(invoice_id, evidence_hash)` — buyer accepts delivery; funds move
  contract → seller; the evidence hash is recorded on-chain.
- `refund(invoice_id)` — the named arbiter resolves a dispute; funds return
  contract → buyer.
- `get(invoice_id)` — read escrow state.
- Settled escrows cannot move again. `Created` / `Released` / `Refunded`
  events are emitted for indexers and agent runtimes, and escrow state TTL
  is extended ~30 days so records survive demo and dispute windows.

Flow: quote → invoice → **escrow** → delivery evidence → accept/release or
dispute/refund.

## Verified on Stellar testnet (30 Dec 2026)

Contract: `CCXPJPYRA7TKWUMXCWYKMWGFAY4P7T2BM5VJTLUYGSQV456JMCEXKJVA`
WASM hash: `605cd08a33ba99f6e45e1537442d5e575a51fe1037aa15b5f319941714bbc29e` (5,836 bytes)
Token: native XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
Throwaway testnet accounts only (friendbot-funded, no real money).

| Step | Tx |
|---|---|
| Deploy | `27ce2f31c5de6b10ecad24363311518f35eec9170a20b4830d338224f477e80f` |
| Create escrow `inv-orbit-001` (5 XLM) | `185d944264bff55bbaf7b36a99658e1ead99732a34439a71866e6a7d471873ef` |
| Release with evidence hash | `da67a167f5b6fd581d5a5d24222af6d273dc8a34bbadeca290f7a25b17b5a198` |
| Create escrow `inv-orbit-002` (3 XLM) | `3372dee180e1aff65b91868b48c2fe55c36ab9f777ef8f486e4328b352c9ab94` |
| Arbiter refund (dispute path) | `e31fa91ff317fddf85b146b927a268c5805bfc1e44b14c680bc6bf7e51065a83` |

Explorer: https://stellar.expert/explorer/testnet/contract/CCXPJPYRA7TKWUMXCWYKMWGFAY4P7T2BM5VJTLUYGSQV456JMCEXKJVA

Final state read back on-chain: `inv-orbit-001` = Released with
`evidence_hash=sha256:demo-evidence-orbit-001`; `inv-orbit-002` = Refunded.

Unit tests: **6/6 pass** — release pays seller + records evidence + double
release rejected; refund returns to buyer; duplicate invoice rejected;
zero amount rejected; unknown invoice rejected; settled escrow cannot
move again.

## How to run

Prerequisites: Rust 1.84+ (`rustup target add wasm32v1-none`) and the
Stellar CLI. No environment variables, no secrets.

```sh
cargo test            # 6 unit tests
bash scripts/demo.sh  # build + deploy to testnet + escrow -> release demo
```

`scripts/demo.sh` creates throwaway friendbot-funded testnet identities,
deploys the contract, funds a 5 XLM escrow, releases it against an
evidence hash, and prints the final on-chain state.

## Honest limits / next steps

- Testnet only, unaudited; native XLM SAC proven, USDC (SEP-41) is the
  same interface but not yet run end-to-end.
- No timeouts or partial release yet — a silent buyer needs the arbiter.
- Next: timeouts, partial/milestone release, USDC end-to-end, and a bridge
  from an agent-commerce runtime (invoice → escrow → evidence → release)
  with an auditor veto that fails closed before release.

License: MIT.
