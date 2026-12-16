# Job escrow covenant

Every KasGrid job is paid into its own address on Kaspa L1. That address is this
contract, [`contracts/job_escrow.sil`](contracts/job_escrow.sil) (SilverScript), with
the job's terms filled in: buyer, seller, KasGrid's escrow key, treasury, job fee,
network-fee cap and escape time. Anyone with those terms can rebuild the address and
check what the funds are locked to.

The money can leave in only three ways:

| Entry | Signed by | Where the money goes |
| --- | --- | --- |
| `release` | KasGrid | To the seller, less the job fee, which goes to the treasury |
| `refund` | KasGrid | Back to the buyer |
| `escape` | The buyer alone, after the escape time | Wherever the buyer chooses |

KasGrid's key can only choose between paying the seller and refunding the buyer. The
outputs are fixed by the contract, so it can never send the money anywhere else, and
the network fee it can take is capped. One escrow coin per transaction, so two coins
can't share one payout.

## Tests

[`tests/job_escrow_tests.rs`](tests/job_escrow_tests.rs) compiles the contract and runs
each entry on the real Kaspa script engine (rusty-kaspa `kaspa-txscript`): every
allowed path, and the attacks that must fail, such as paying the wrong address,
taking more than the fee cap, spending two coins at once, or the buyer escaping early.

```sh
bash covenant/run-tests.sh
```

Needs git and Rust 1.94 or newer. The script fetches SilverScript at a pinned commit.

Testnet draft, not audited: do not lock real funds.
