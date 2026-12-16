//! KasGrid job escrow (job_escrow.sil) on the real Kaspa script engine.

use kaspa_consensus_core::config::params::TESTNET_PARAMS;
use kaspa_consensus_core::hashing::sighash::{SigHashReusedValuesUnsync, calc_schnorr_signature_hash};
use kaspa_consensus_core::hashing::sighash_type::SIG_HASH_ALL;
use kaspa_consensus_core::mass::{ComputeBudget, MassCalculator, ScriptUnits};
use kaspa_consensus_core::tx::{
    MutableTransaction, PopulatedTransaction, Transaction, TransactionId, TransactionInput, TransactionOutpoint, TransactionOutput,
    UtxoEntry, VerifiableTransaction,
};
use kaspa_txscript::caches::Cache;
use kaspa_txscript::covenants::CovenantsContext;
use kaspa_txscript::{EngineCtx, EngineFlags, TxScriptEngine, pay_to_address_script, pay_to_script_hash_script};
use rand::{RngCore, thread_rng};
use secp256k1::{Keypair, Secp256k1, SecretKey};
use silverscript_abi::{ArtifactValue, SilAbiArtifact};
use silverscript_lang::compiler::{CompileOptions, compile_to_sil_abi_artifact_with_options};
use std::fs;

mod common;
use common::{bytecode, encode_entry_sig_script, push_redeem_script};

const KAS: i64 = 100_000_000;
const PRICE: i64 = 40 * KAS;
const FEE: i64 = PRICE / 40; // 2.5%
const MAX_NET: i64 = KAS / 10; // 0.1 KAS
const ESCAPE: u64 = 5_000_000;
const NET: i64 = 5_000;

fn keypair() -> Keypair {
    let secp = Secp256k1::new();
    let mut b = [0u8; 32];
    loop {
        thread_rng().fill_bytes(&mut b);
        if let Ok(sk) = SecretKey::from_slice(&b) {
            return Keypair::from_secret_key(&secp, &sk);
        }
    }
}
fn xonly(k: &Keypair) -> [u8; 32] {
    k.x_only_public_key().0.serialize()
}
fn p2pk(k: &Keypair) -> kaspa_consensus_core::tx::ScriptPublicKey {
    pay_to_address_script(&kaspa_addresses::Address::new(kaspa_addresses::Prefix::Testnet, kaspa_addresses::Version::PubKey, &xonly(k)))
}
fn out(k: &Keypair, v: i64) -> TransactionOutput {
    TransactionOutput { value: v as u64, script_public_key: p2pk(k), covenant: None }
}

struct Job {
    buyer: Keypair,
    seller: Keypair,
    kasgrid: Keypair,
    treasury: Keypair,
    fee: i64,
}

impl Job {
    fn new(fee: i64) -> Self {
        Job { buyer: keypair(), seller: keypair(), kasgrid: keypair(), treasury: keypair(), fee }
    }
    fn art(&self) -> SilAbiArtifact {
        let src = fs::read_to_string(format!("{}/tests/examples/kasgrid_job_escrow.sil", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let args = vec![
            ArtifactValue::Bytes(xonly(&self.buyer).to_vec()),
            ArtifactValue::Bytes(xonly(&self.seller).to_vec()),
            ArtifactValue::Bytes(xonly(&self.kasgrid).to_vec()),
            ArtifactValue::Bytes(xonly(&self.treasury).to_vec()),
            ArtifactValue::Int(self.fee),
            ArtifactValue::Int(MAX_NET),
            ArtifactValue::Int(ESCAPE as i64),
        ];
        compile_to_sil_abi_artifact_with_options(&src, &args, CompileOptions::default()).unwrap()
    }
}

fn input(i: u32) -> TransactionInput {
    TransactionInput::new_with_compute_budget(
        TransactionOutpoint { transaction_id: TransactionId::from_bytes([i as u8 + 1; 32]), index: i },
        vec![],
        0,
        0,
    )
}

fn sign(t: &Transaction, entries: &[UtxoEntry], idx: usize, k: &Keypair) -> Vec<u8> {
    let mtx = MutableTransaction::with_entries(t.clone(), entries.to_vec());
    let h = calc_schnorr_signature_hash(&mtx.as_verifiable(), idx, SIG_HASH_ALL, &SigHashReusedValuesUnsync::new());
    let mut sig = k.sign_schnorr(secp256k1::Message::from_digest_slice(h.as_bytes().as_slice()).unwrap()).as_ref().to_vec();
    sig.push(SIG_HASH_ALL.to_u8());
    sig
}

fn run(t: &Transaction, entries: &[UtxoEntry], idx: usize) -> Result<u64, String> {
    let reused = SigHashReusedValuesUnsync::new();
    let cache = Cache::new(100);
    let populated = PopulatedTransaction::new(t, entries.to_vec());
    let cov = CovenantsContext::from_tx(&populated).map_err(|e| format!("{e:?}"))?;
    let utxo = populated.utxo(idx).expect("utxo");
    let mut vm = TxScriptEngine::from_transaction_input_with_script_units_limit(
        &populated,
        &t.inputs[idx],
        idx,
        utxo,
        EngineCtx::new(&cache).with_reused(&reused).with_covenants_ctx(&cov),
        EngineFlags::default(),
        ScriptUnits(u64::MAX),
    );
    vm.execute().map_err(|e| format!("input {idx}: {e}"))?;
    Ok(vm.used_script_units().0)
}

/// A spend of the escrow coin (input 0), optionally with a second escrow coin of the same job as input 1.
struct Spend<'a> {
    job: &'a Job,
    entry: &'a str,
    signer: &'a Keypair,
    outputs: Vec<TransactionOutput>,
    lock_time: u64,
    second_input: bool,
}

impl Spend<'_> {
    fn build(&self) -> (Transaction, Vec<UtxoEntry>) {
        let art = self.job.art();
        let spk = pay_to_script_hash_script(&bytecode(&art));
        let mut entries = vec![UtxoEntry::new(PRICE as u64, spk.clone(), 0, false, None)];
        let mut inputs = vec![input(0)];
        if self.second_input {
            entries.push(UtxoEntry::new(PRICE as u64, spk, 0, false, None));
            inputs.push(input(1));
        }
        let mut t = Transaction::new(1, inputs, self.outputs.clone(), self.lock_time, Default::default(), 0, vec![]);
        for i in 0..entries.len() {
            let sig = sign(&t, &entries, i, self.signer);
            let mut s = encode_entry_sig_script(&art, self.entry, &[ArtifactValue::Bytes(sig)]).unwrap();
            s.extend(push_redeem_script(&bytecode(&art)));
            t.inputs[i].signature_script = s;
        }
        (t, entries)
    }
    fn run(&self) -> Result<u64, String> {
        let (t, e) = self.build();
        let mut used = 0;
        for i in 0..e.len() {
            used = used.max(run(&t, &e, i)?);
        }
        Ok(used)
    }
}

fn release<'a>(j: &'a Job, signer: &'a Keypair, outputs: Vec<TransactionOutput>) -> Spend<'a> {
    Spend { job: j, entry: "release", signer, outputs, lock_time: 0, second_input: false }
}
fn refund<'a>(j: &'a Job, signer: &'a Keypair, outputs: Vec<TransactionOutput>) -> Spend<'a> {
    Spend { job: j, entry: "refund", signer, outputs, lock_time: 0, second_input: false }
}
fn escape<'a>(j: &'a Job, signer: &'a Keypair, lock_time: u64, outputs: Vec<TransactionOutput>) -> Spend<'a> {
    Spend { job: j, entry: "escape", signer, outputs, lock_time, second_input: false }
}

fn good_release(j: &Job) -> Vec<TransactionOutput> {
    vec![out(&j.seller, PRICE - j.fee - NET), out(&j.treasury, j.fee)]
}

#[test]
fn release_pays_seller_and_fee() {
    let j = Job::new(FEE);
    release(&j, &j.kasgrid, good_release(&j)).run().expect("release");
    // the network fee may come out of the seller's share, up to the cap
    release(&j, &j.kasgrid, vec![out(&j.seller, PRICE - FEE - MAX_NET), out(&j.treasury, FEE)]).run().expect("max net fee");
}

#[test]
fn release_without_fee_output() {
    let j = Job::new(0);
    release(&j, &j.kasgrid, vec![out(&j.seller, PRICE - NET)]).run().expect("release, no fee");
}

#[test]
fn release_refuses_wrong_signer() {
    let j = Job::new(FEE);
    assert!(release(&j, &j.buyer, good_release(&j)).run().is_err(), "buyer can't release");
    assert!(release(&j, &j.seller, good_release(&j)).run().is_err(), "seller can't release");
    assert!(release(&j, &keypair(), good_release(&j)).run().is_err(), "stranger can't release");
}

#[test]
fn release_refuses_wrong_recipient() {
    let j = Job::new(FEE);
    let thief = keypair();
    assert!(release(&j, &j.kasgrid, vec![out(&thief, PRICE - FEE - NET), out(&j.treasury, FEE)]).run().is_err());
    assert!(release(&j, &j.kasgrid, vec![out(&j.seller, PRICE - FEE - NET), out(&thief, FEE)]).run().is_err());
    assert!(release(&j, &j.kasgrid, vec![out(&j.treasury, FEE), out(&j.seller, PRICE - FEE - NET)]).run().is_err(), "order is fixed");
}

#[test]
fn release_refuses_skim() {
    let j = Job::new(FEE);
    let thief = keypair();
    // seller short by more than the network-fee cap, the rest sent elsewhere
    let r = release(&j, &j.kasgrid, vec![out(&j.seller, PRICE - FEE - MAX_NET - 1), out(&j.treasury, FEE), out(&thief, MAX_NET - NET)]);
    assert!(r.run().is_err());
    // treasury overpaid from the seller's share is fine for the contract only if the seller still gets its floor
    assert!(release(&j, &j.kasgrid, vec![out(&j.seller, PRICE / 2), out(&j.treasury, PRICE / 2 - NET)]).run().is_err());
    // fee output missing
    assert!(release(&j, &j.kasgrid, vec![out(&j.seller, PRICE - FEE - NET)]).run().is_err());
    // the network-fee allowance can't be sent to anyone: no extra outputs
    let extra = vec![out(&j.seller, PRICE - FEE - MAX_NET), out(&j.treasury, FEE), out(&thief, MAX_NET - NET)];
    assert!(release(&j, &j.kasgrid, extra).run().is_err(), "third output");
    let j0 = Job::new(0);
    assert!(release(&j0, &j0.kasgrid, vec![out(&j0.seller, PRICE - MAX_NET), out(&thief, MAX_NET - NET)]).run().is_err(), "extra output, no fee");
}

#[test]
fn refund_returns_everything_to_buyer() {
    let j = Job::new(FEE);
    refund(&j, &j.kasgrid, vec![out(&j.buyer, PRICE - NET)]).run().expect("refund");
    assert!(refund(&j, &j.kasgrid, vec![out(&j.buyer, PRICE - MAX_NET - 1)]).run().is_err(), "short refund");
    assert!(refund(&j, &j.kasgrid, vec![out(&j.seller, PRICE - NET)]).run().is_err(), "refund can't go to seller");
    assert!(refund(&j, &j.buyer, vec![out(&j.buyer, PRICE - NET)]).run().is_err(), "only KasGrid signs a refund");
    assert!(refund(&j, &j.seller, vec![out(&j.buyer, PRICE - NET)]).run().is_err());
    assert!(refund(&j, &j.kasgrid, vec![out(&j.buyer, PRICE - MAX_NET), out(&keypair(), MAX_NET - NET)]).run().is_err(), "extra output");
}

#[test]
fn one_escrow_coin_per_transaction() {
    let j = Job::new(FEE);
    // two coins of the same job paid out as if one: the second coin's money would leak
    let mut s = release(&j, &j.kasgrid, good_release(&j));
    s.second_input = true;
    assert!(s.run().is_err());
    let mut r = refund(&j, &j.kasgrid, vec![out(&j.buyer, PRICE - NET)]);
    r.second_input = true;
    assert!(r.run().is_err());
}

#[test]
fn buyer_escapes_only_after_deadline() {
    let j = Job::new(FEE);
    escape(&j, &j.buyer, ESCAPE, vec![out(&j.buyer, PRICE - NET)]).run().expect("escape after deadline");
    assert!(escape(&j, &j.buyer, ESCAPE - 1, vec![out(&j.buyer, PRICE - NET)]).run().is_err(), "too early");
    assert!(escape(&j, &j.seller, ESCAPE, vec![out(&j.seller, PRICE - NET)]).run().is_err(), "seller can't escape");
    assert!(escape(&j, &j.kasgrid, ESCAPE, vec![out(&j.kasgrid, PRICE - NET)]).run().is_err(), "KasGrid can't escape");
}

#[test]
fn spends_fit_standard_mass() {
    let j = Job::new(FEE);
    for s in [release(&j, &j.kasgrid, good_release(&j)), refund(&j, &j.kasgrid, vec![out(&j.buyer, PRICE - NET)])] {
        let (mut t, e) = s.build();
        let used = run(&t, &e, 0).unwrap();
        let b = ComputeBudget::checked_covering_script_units(ScriptUnits(used)).expect("budget fits");
        let old = t.inputs[0].clone();
        t.inputs[0] = TransactionInput::new_with_compute_budget(old.previous_outpoint, old.signature_script.clone(), 0, b.0 + 1);
        let calc = MassCalculator::new_with_consensus_params(&TESTNET_PARAMS);
        let nc = calc.calc_non_contextual_masses(&t);
        println!("{}: script units {used}, budget {}, compute mass {}, sig script {} bytes", s.entry, b.0 + 1, nc.compute_mass, old.signature_script.len());
        assert!(nc.compute_mass < 100_000);
    }
}
