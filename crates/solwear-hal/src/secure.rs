//! Secure-element contract, modeled on the Microchip **ATECC608**.
//!
//! Design decision (locked): the ATECC608 is P-256 only, which cannot produce
//! the ed25519 signatures Solana requires. So the SE is used as a **vault**,
//! not a signer:
//!
//! * it stores the AES wrap-key that encrypts the wallet seed,
//! * it enforces a monotonic counter (anti-rollback), and
//! * once locked, its config/data zones are immutable for the device's life.
//!
//! ed25519 signing stays in the MCU: `SE.read_wrapped_key -> AES-unwrap seed
//! -> crypto_ed25519_sign -> wipe`. The emulator models this exact flow so a
//! real ATECC608 drops in later against the same trait.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeError {
    /// Config/data zone already locked; write refused.
    Locked,
    /// Slot has not been provisioned yet.
    NotProvisioned,
    /// Authentication value did not match the stored secret.
    AuthFailed,
    /// Slot index out of range.
    BadSlot,
    /// Anti-rollback counter is exhausted.
    CounterExhausted,
}

pub trait SecureElement {
    /// True once [`provision`](Self::provision) has run for `slot`.
    fn is_provisioned(&self, slot: u8) -> bool;

    /// True once the data/config zones have been permanently locked.
    fn is_locked(&self) -> bool;

    /// One-time write of the 32-byte AES wrap-key protecting the wallet seed.
    /// Fails after [`lock`](Self::lock).
    fn provision(&mut self, slot: u8, wrap_key: &[u8; 32]) -> Result<(), SeError>;

    /// Read back the wrap-key, gated by a 32-byte auth secret (e.g. a value
    /// derived from the user passphrase). Returns [`SeError::AuthFailed`] on
    /// mismatch.
    fn read_wrapped_key(&mut self, slot: u8, auth: &[u8; 32]) -> Result<[u8; 32], SeError>;

    /// Increment and return the monotonic anti-rollback counter.
    fn counter_increment(&mut self) -> Result<u32, SeError>;

    /// Current counter value without incrementing.
    fn counter_value(&self) -> u32;

    /// Permanently lock config/data zones. Irreversible on real silicon.
    fn lock(&mut self) -> Result<(), SeError>;
}
