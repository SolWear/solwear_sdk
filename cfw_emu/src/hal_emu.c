// Emulator HALs: buttons come from injected events, battery from emu state,
// NFC is inert (no PN532 on the desktop).
#include "compat.h"
#include <string.h>
#include "hal_buttons.h"
#include "hal_nfc.h"
#include "hal_battery.h"

// ---- buttons -------------------------------------------------------------
static btn_callback_t s_btn_cb = 0;
void hal_buttons_init(btn_callback_t cb) { s_btn_cb = cb; }
btn_event_t hal_buttons_poll(void) { return BTN_NONE; }

// Called by the emulator to feed a physical/UI button press into the firmware.
void csw_inject_button(int ev) {
    if (s_btn_cb) s_btn_cb((btn_event_t)ev);
}

// ---- battery -------------------------------------------------------------
static int s_bat_mv = 3900;
static int s_bat_chg = 0;
void csw_set_battery(int mv, int charging) { s_bat_mv = mv; s_bat_chg = charging ? 1 : 0; }

void hal_battery_init(void) {}
void hal_battery_update(void) {}
int hal_battery_mv(void) { return s_bat_mv; }
bool hal_battery_charging(void) { return s_bat_chg != 0; }
uint8_t hal_battery_percent(void) {
    int mv = s_bat_mv;
    if (mv <= 3000) return 0;
    if (mv >= 4200) return 100;
    return (uint8_t)(((mv - 3000) * 100) / (4200 - 3000));
}
bool hal_battery_low(void) { return hal_battery_percent() < 15; }
bool hal_battery_critical(void) { return hal_battery_percent() < 5; }

// ---- nfc (inert) + shared globals ---------------------------------------
nfc_tx_payload_t g_nfc_tx = {0};
nfc_key_import_t g_nfc_key_import = {0};
nfc_sync_status_t g_nfc_sync = {0};

void hal_nfc_init(void) {}
bool hal_nfc_ensure_init(void) { return false; }
void hal_nfc_shutdown(void) {}
bool hal_nfc_is_ready(void) { return false; }
bool hal_nfc_wait_tag(uint16_t t, nfc_tag_t *tag) { (void)t; (void)tag; return false; }
bool hal_nfc_process_ndef(void) { return false; }
bool hal_nfc_write_sign_response(const uint8_t sig[64], const char *nonce) { (void)sig; (void)nonce; return false; }
bool hal_nfc_write_wallet_ndef(const uint8_t pk[32]) { (void)pk; return false; }
bool hal_nfc_emulate_wallet_target(const uint8_t pk[32], uint16_t t) { (void)pk; (void)t; return false; }
bool hal_nfc_set_sign_response_target(const uint8_t sig[64], const char *nonce) { (void)sig; (void)nonce; return false; }
void hal_nfc_set_wallet_pubkey(const uint8_t pk[32]) { (void)pk; }
void hal_nfc_set_service_enabled(bool e) { (void)e; }
