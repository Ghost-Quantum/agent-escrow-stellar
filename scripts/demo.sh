#!/usr/bin/env bash
# One-command testnet demo: build, deploy, escrow -> release, escrow -> refund.
# Uses throwaway friendbot-funded testnet identities. No real funds.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
stellar contract build
for k in demo-buyer demo-seller demo-arbiter; do
  stellar keys generate "$k" --network testnet --fund --overwrite >/dev/null 2>&1 || true
done
ID=$(stellar contract deploy --wasm target/wasm32v1-none/release/agent_escrow.wasm \
  --source-account demo-buyer --network testnet 2>/dev/null | tail -1)
echo "Contract: $ID"
BUYER=$(stellar keys address demo-buyer); SELLER=$(stellar keys address demo-seller)
ARB=$(stellar keys address demo-arbiter)
TOKEN=CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC # native XLM SAC (testnet)
INV="inv-demo-$(date +%s)"
stellar contract invoke --id "$ID" --source-account demo-buyer --network testnet -- \
  create --invoice_id "$INV" --buyer "$BUYER" --seller "$SELLER" --arbiter "$ARB" \
  --token "$TOKEN" --amount 50000000
stellar contract invoke --id "$ID" --source-account demo-buyer --network testnet -- \
  release --invoice_id "$INV" --evidence_hash "sha256:demo-evidence"
stellar contract invoke --id "$ID" --source-account demo-buyer --network testnet -- \
  get --invoice_id "$INV"
