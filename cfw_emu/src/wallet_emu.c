// Emulator wallet + crypto: enough to drive the UI (onboarding, pubkey, name,
// fake signing). NOT cryptographically real — desktop UI testing only.
#include "compat.h"
#include <string.h>
#include <stdlib.h>
#include "wallet.h"
#include "crypto.h"

static bool s_onboarded = false;
static bool s_unlocked = false;
static uint8_t s_pub[32] = {
    0x50, 0x11, 0x77, 0xEA, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0,
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC,
    0xDD, 0xEE, 0xFF, 0x01, 0x02, 0x03, 0x04, 0x05,
};
static char s_name[17] = "PROTO V2";

bool wallet_is_onboarded(void) { return s_onboarded; }
bool wallet_is_unlocked(void) { return s_unlocked; }
const uint8_t *wallet_pubkey(void) { return s_pub; }
const char *wallet_name(void) { return s_name; }

bool wallet_generate(const char *pw, const char *name) {
    (void)pw;
    if (name && *name) { strncpy(s_name, name, sizeof(s_name) - 1); s_name[sizeof(s_name) - 1] = 0; }
    for (int i = 0; i < 32; i++) s_pub[i] = (uint8_t)rand();
    s_onboarded = true; s_unlocked = true;
    return true;
}
bool wallet_import_seed(const uint8_t seed[32], const char *pw, const char *name) {
    (void)pw;
    if (seed) memcpy(s_pub, seed, 32);
    if (name && *name) { strncpy(s_name, name, sizeof(s_name) - 1); s_name[sizeof(s_name) - 1] = 0; }
    s_onboarded = true; s_unlocked = true;
    return true;
}
bool wallet_unlock(const char *pw) { (void)pw; s_unlocked = true; return true; }
void wallet_lock(void) { s_unlocked = false; }
bool wallet_sign(const uint8_t *tx, size_t len, uint8_t sig[64]) {
    (void)tx; (void)len;
    for (int i = 0; i < 64; i++) sig[i] = (uint8_t)(0xA0 + i);
    return true;
}
bool wallet_change_password(const char *o, const char *n) { (void)o; (void)n; return true; }
bool wallet_load_public(void) { return true; }

// ---- crypto stubs (fake) -------------------------------------------------
void crypto_derive_key(const char *pw, const uint8_t salt[16], uint8_t key[32]) {
    (void)salt;
    for (int i = 0; i < 32; i++) key[i] = (uint8_t)((pw && pw[i % 8] ? pw[i % 8] : 0x5A) ^ i);
}
bool crypto_aes_encrypt(const uint8_t k[32], const uint8_t iv[16], const uint8_t *in, uint8_t *out, size_t len) {
    (void)k; (void)iv; memcpy(out, in, len); return true;
}
bool crypto_aes_decrypt(const uint8_t k[32], const uint8_t iv[16], const uint8_t *in, uint8_t *out, size_t len) {
    (void)k; (void)iv; memcpy(out, in, len); return true;
}
void crypto_ed25519_pubkey(const uint8_t seed[32], uint8_t pubkey[32]) { memcpy(pubkey, seed, 32); }
bool crypto_ed25519_sign(const uint8_t seed[32], const uint8_t pk[32], const uint8_t *msg, size_t len, uint8_t sig[64]) {
    (void)seed; (void)pk; (void)msg; (void)len;
    for (int i = 0; i < 64; i++) sig[i] = (uint8_t)(0xA0 + i);
    return true;
}
void crypto_random(uint8_t *buf, size_t len) { for (size_t i = 0; i < len; i++) buf[i] = (uint8_t)rand(); }
void crypto_wipe(void *buf, size_t len) { memset(buf, 0, len); }
