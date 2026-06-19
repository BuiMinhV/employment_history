#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec};

/// A single verified employment record attached to a worker's identity.
///
/// `end == 0` is used as a sentinel meaning the worker is still
/// employed in this role (the job is "current").
/// `status` is `0` for an active record and `1` for a revoked one.
/// `reason` carries a short text explaining the revocation, or the
/// placeholder `none` while the record is still active.
#[contracttype]
#[derive(Clone, Debug)]
pub struct EmploymentRecord {
    pub employer: Address,
    pub company: Symbol,
    pub role: Symbol,
    pub start: u64,
    pub end: u64,
    pub status: u32,
    pub reason: Symbol,
}

#[contract]
pub struct EmploymentHistory;

#[contractimpl]
impl EmploymentHistory {
    /// Add a verified employment record to a worker's on-chain history.
    ///
    /// Only the `employer` (or its signer) is allowed to attach a
    /// record. The record becomes part of the worker's verifiable
    /// identity that any third party (e.g. a prospective new employer)
    /// can later inspect.
    ///
    /// `end == 0` means the worker is still in the role (current job).
    /// Returns the index at which the new record was stored, so the
    /// caller can refer back to it from `verify`, `revoke_record`,
    /// `get_employer`, or `is_current`.
    pub fn add_record(
        env: Env,
        employer: Address,
        worker: Address,
        company: Symbol,
        role: Symbol,
        start: u64,
        end: u64,
    ) -> u32 {
        // Authorization: only the employer attests to employment.
        employer.require_auth();

        // Basic invariant: a non-zero end date must come after start.
        if end != 0 && start > end {
            panic!("start must be <= end");
        }

        let key = records_key(&worker);
        let mut records: Vec<EmploymentRecord> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));

        let record = EmploymentRecord {
            employer: employer.clone(),
            company,
            role,
            start,
            end,
            status: 0, // Active
            reason: symbol_short!("none"),
        };

        records.push_back(record);
        let index = records.len() - 1;
        env.storage().instance().set(&key, &records);

        index
    }

    /// Revoke a previously-added record.
    ///
    /// The original `employer` may revoke its own record — for example,
    /// to correct a typo, remove a duplicate, or withdraw a mistaken
    /// attestation. The record stays in storage for auditability, but
    /// its `status` is flipped to `Revoked` and a short `reason` is
    /// attached. A revoked record cannot be revoked twice.
    pub fn revoke_record(
        env: Env,
        employer: Address,
        worker: Address,
        index: u32,
        reason: Symbol,
    ) {
        employer.require_auth();

        let key = records_key(&worker);
        let mut records: Vec<EmploymentRecord> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));

        if index >= records.len() {
            panic!("record index out of bounds");
        }

        let mut record = records.get(index).unwrap();
        if record.employer != employer {
            panic!("only the original employer can revoke this record");
        }
        if record.status == 1 {
            panic!("record already revoked");
        }

        record.status = 1; // Revoked
        record.reason = reason;
        records.set(index, record);
        env.storage().instance().set(&key, &records);
    }

    /// Verify the status of a worker's record at `index`.
    ///
    /// Returns `0` for an active record, or `1` if the original
    /// employer has revoked it. This is the function a prospective
    /// new employer calls to confirm the authenticity of a record
    /// that the worker has shared with them.
    pub fn verify(env: Env, worker: Address, index: u32) -> u32 {
        let records = load_records(&env, &worker);
        if index >= records.len() {
            panic!("record index out of bounds");
        }
        records.get(index).unwrap().status
    }

    /// Return the total number of records (active + revoked) attached
    /// to a worker. The worker — or a UI iterating on their behalf —
    /// uses this to walk the full employment history.
    pub fn list_records(env: Env, worker: Address) -> u32 {
        load_records(&env, &worker).len()
    }

    /// Return the original employer who attached the record at `index`
    /// for `worker`. This lets a verifier confirm that the attestation
    /// really came from the company the worker claims.
    pub fn get_employer(env: Env, worker: Address, index: u32) -> Address {
        let records = load_records(&env, &worker);
        if index >= records.len() {
            panic!("record index out of bounds");
        }
        records.get(index).unwrap().employer
    }

    /// Return `true` if the record at `index` represents a current job,
    /// i.e. the employer did not set an end date (encoded as `end == 0`).
    pub fn is_current(env: Env, worker: Address, index: u32) -> bool {
        let records = load_records(&env, &worker);
        if index >= records.len() {
            panic!("record index out of bounds");
        }
        records.get(index).unwrap().end == 0
    }
}

/// Build the storage key that holds a worker's list of records.
fn records_key(worker: &Address) -> (Symbol, Address) {
    (symbol_short!("recs"), worker.clone())
}

/// Load a worker's record list from instance storage, returning an
/// empty vector if the worker has no records yet.
fn load_records(env: &Env, worker: &Address) -> Vec<EmploymentRecord> {
    let key = records_key(worker);
    env.storage()
        .instance()
        .get(&key)
        .unwrap_or(Vec::new(env))
}
