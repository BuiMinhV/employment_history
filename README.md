# employment_history

## Project Title
employment_history

## Project Description
`employment_history` is a Soroban smart contract on Stellar that lets employers issue tamper-proof, on-chain attestations of a worker's past and current jobs. Each attestation is signed by the employer's Stellar account, attached to the worker's Stellar address, and can be independently verified by any third party — for example, a recruiter running a background check — without having to phone or email the former employer. The worker owns the resulting history, can carry it across platforms and borders, and can revoke or share it at will.

## Project Vision
Our vision is to make professional work history portable, verifiable, and worker-owned. Today, verifying a CV means chasing references over email, paying for background-check services, or trusting PDFs that anyone can forge. By anchoring employer attestations on Stellar, we cut the friction, the cost, and the fraud out of background checks — turning a worker's Stellar address into a CV they can hand to any future employer with a single signature.

## Key Features
- **Employer-attested records** — an employer signs and stores a `(company, role, start, end)` tuple against a worker's Stellar address using `add_record`.
- **Independent verification** — any third party can call `verify` to check whether a shared record is still `Active` or has been `Revoked`, without contacting the original employer.
- **Revocable but auditable** — the original employer can revoke a record via `revoke_record` (e.g. to fix a typo or withdraw a mistake), but the original entry stays on-chain for transparency.
- **Current-job flag** — `is_current` exposes whether a record is for a still-ongoing job, by detecting the absence of an end date (`end == 0`).
- **Worker-keyed history** — every record is stored under the worker's address, so iterating the full list with `list_records` is cheap and predictable.
- **Identity-only, no money movement** — the contract never touches XLM or any token; it is a pure identity / attestation layer that any dApp can compose with.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** identity dApp — see `contracts/employment_history/src/lib.rs` for the full employment_history business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<CDRKUY32JLXPBIU5ZZGIB3FVJHFO7OVCSCAYBRJGDAJTFTWCIHM26FAL>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/02eb30531a0989cf6cc481a1cd52a7d21ed6358621cb9da555ef2a425aea4333`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(Screenshot of the contract page on Stellar Expert will appear here after deploy.)_`


## Future Scope
- **Worker consent / countersign** — require the worker to also sign before a record is publicly visible, so the worker controls disclosure.
- **Selective disclosure with zero-knowledge proofs** — let a worker prove "I worked at a Series-B startup for 2+ years" without revealing which company or role.
- **Optional compensation bands** — let an employer attach an encrypted salary range that only the worker (or a consented verifier) can decrypt.
- **Reputation aggregation** — derive a portable reputation score from the count, longevity, and revocation rate of a worker's active records.
- **Cross-chain hash anchor** — periodically anchor a Merkle root of all records to a public chain (e.g. Bitcoin or a public L2) for redundancy if Soroban is ever unavailable.
- **Full dApp frontend** — a web UI where a worker can sign in with Freighter, browse their history, share a single deep-link with a recruiter, and revoke an employer's attestation if needed.
- **HR-system connectors** — adapters so existing ATS / HRIS tools can publish records to the contract automatically when a worker leaves.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `employment_history` (identity)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
