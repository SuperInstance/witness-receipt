//! The actor's act, bound into their self-biography.

use honest_core::Digest;
use receipt_ledger::Receipt;

/// The actor's action as a receipt in their self-biography, bound to its
/// origin.
///
/// The act's identity is its position in the self-biography chain: the chain
/// head its canonical row produced (the `receipt-ledger` chain — this crate
/// does not reimplement it). A [`crate::WitnessReceipt`] references the act
/// by that head, which is what makes the reception chain-bound: the witness
/// cannot attest "an act" but *this* act, at *this* position of *this*
/// biography.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActReceipt {
    /// The self-biography receipt (a `receipt-ledger` `Receipt`), with the
    /// seq the ledger assigned.
    pub receipt: Receipt,
    /// The self-biography chain head this act extends — its origin.
    pub origin_head: Digest,
    /// The self-biography chain head this act produced — its identity.
    pub head: Digest,
}

impl ActReceipt {
    /// The act's identity digest: the value a witness receipt must carry as
    /// its `act_ref` to be chain-bound to this act.
    pub fn act_ref(&self) -> Digest {
        self.head
    }
}
