# NetHop Pay
> Decentralized, per-minute Wi-Fi micro-paywall powered by Soroban on Stellar.

## Problem & Solution
- **Problem:** Commuters and micro-vendors at transport hubs in Manila pay exorbitant rates ($0.90/500MB) for mobile data, while surrounding merchants waste idle broadband capacity.
- **Solution:** NetHop Pay allows merchants to host public Wi-Fi hotspots where commuters pay strictly for used time (e.g., $0.005/min) via automated, sub-cent USDC Soroban escrows.

## Timeline
- **Hackathon MVP:** Complete contract suite, unit tests, and terminal simulator.

## Stellar Features Used
- **USDC Micropayments:** Sub-cent asset settlement with negligible gas fees.
- **Soroban Smart Contracts:** Secure time-locked escrow and prorated session settlement.
- **Trustlines:** Guaranteed asset handling for merchants accepting USDC.

## Vision and Purpose
To democratize digital access across emerging markets by transforming every local storefront into an automated internet service provider.

## Prerequisites
- **Rust Toolchain:** `nightly` or `stable` (`wasm32-unknown-unknown` target installed)
- **Soroban CLI:** `v21.0.0` or higher

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli
✅ Transaction submitted successfully!
🔗 https://stellar.expert/explorer/testnet/tx/6a126690fb8a26f045ea461e631fe54199b78fac624f1d40b4ba6c1de1ced05a
🔗 https://lab.stellar.org/r/testnet/contract/CD7HGRTXT3SAMCCTMRQLPSV4D7LQZPI4Y4AQWBBSBPCICU3M2NG4XLWD
✅ Deployed!