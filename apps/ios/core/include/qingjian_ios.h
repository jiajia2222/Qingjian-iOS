#ifndef QINGJIAN_IOS_H
#define QINGJIAN_IOS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct QJHandle QJHandle;

/// Free a UTF-8 string returned by a `qj_*` function.
void qj_string_free(char *value);

/// Initialize shared file logging and forward native UI logs to Rust tracing.
void qj_logging_init(const char *log_dir);
void qj_logging_write(const char *level, const char *tag, const char *message);

/// Create one Engine + Session handle. `data_dir` must contain `dict.qj` or `dict.tsv`.
QJHandle *qj_engine_create(const char *data_dir, const char *user_dir);
QJHandle *qj_engine_create_translation(const char *data_dir, const char *user_dir, const char *language);
void qj_engine_destroy(QJHandle *handle);
void qj_session_reset(QJHandle *handle);
void qj_session_flush(QJHandle *handle);

/// Input operations return an owned Frame JSON string, released with `qj_string_free`.
char *qj_session_push(QJHandle *handle, uint32_t code_point);
char *qj_session_backspace(QJHandle *handle, bool repeat);
char *qj_session_select(QJHandle *handle, size_t index);
char *qj_session_space(QJHandle *handle);
char *qj_session_clear(QJHandle *handle);
char *qj_session_punctuate(QJHandle *handle, uint32_t code_point);
char *qj_session_commit_raw(QJHandle *handle);
char *qj_session_set_english_mode(QJHandle *handle, bool on);
char *qj_session_set_nine_key(QJHandle *handle, bool on, bool fourteen);
char *qj_session_set_zhuyin(QJHandle *handle, bool on);
char *qj_session_set_shuangpin(QJHandle *handle, const char *scheme, bool raw_preedit);
char *qj_session_set_wubi(QJHandle *handle, bool on, bool mixed, bool clear_on_empty);
char *qj_session_set_traditional(QJHandle *handle, bool on);
char *qj_session_set_japanese(QJHandle *handle, bool on);
char *qj_session_set_options(QJHandle *handle, const char *options_json);
void qj_session_set_private(QJHandle *handle, bool is_private);
bool qj_session_has_offer(QJHandle *handle);
void qj_session_set_surrounding(QJHandle *handle, const char *before, const char *after);
char *qj_session_poll_prediction(QJHandle *handle);
char *qj_session_load_neural_model(QJHandle *handle, const char *model_path, const char *kind);
void qj_session_unload_neural_model(QJHandle *handle);
bool qj_session_request_rescoring(QJHandle *handle);
char *qj_session_poll_rescoring(QJHandle *handle);
char *qj_neural_benchmark(const char *model_path, const char *kind);

/// AI config uses the `CloudSettings` JSON schema from the Rust adapter.
bool qj_session_set_cloud(QJHandle *handle, const char *cloud_json);
bool qj_session_translate(QJHandle *handle, const char *text);
bool qj_session_translate_between(QJHandle *handle, const char *text, const char *source, const char *target);
/// Polls translation state as JSON string: null while pending, or a JSON string when complete.
char *qj_session_poll_translation(QJHandle *handle);
void qj_session_cancel_translation(QJHandle *handle);
char *qj_cloud_test_connection(const char *cloud_json);

/// Optional voice recognition. PCM is signed 16-bit mono input at the supplied sample rate.
void qj_session_set_voice(QJHandle *handle, const char *settings_json);
bool qj_session_voice_available(QJHandle *handle);
void qj_session_voice_start(QJHandle *handle, uint32_t sample_rate);
void qj_session_voice_feed(QJHandle *handle, const int16_t *samples, size_t count);
void qj_session_voice_finish(QJHandle *handle);
void qj_session_voice_cancel(QJHandle *handle);
char *qj_session_poll_voice(QJHandle *handle);
char *qj_session_commit_voice(QJHandle *handle, const char *text);
char *qj_voice_test_connection(const char *settings_json);

/// Data-only APIs used by the host app. JSON responses are owned strings.
char *qj_store_setting_choices(void);
char *qj_store_shuangpin_choices(void);
char *qj_store_shuangpin_keycaps(const char *scheme);
char *qj_store_catalog(void);
char *qj_store_catalog_common(const char *user_dir, const char *group);
void qj_store_catalog_record_use(const char *user_dir, const char *item);
char *qj_store_themes(void);
char *qj_store_keyboard_palette(const char *theme_id, bool dark);
char *qj_store_clipboard(const char *user_dir, const char *request_json, size_t limit);
char *qj_store_clipboard_add_image(const char *user_dir, const uint8_t *bytes, size_t len, const char *extension, size_t limit);
char *qj_store_code_view(const char *text);
char *qj_store_phrases(const char *user_dir, const char *request_json);
char *qj_store_phrase_rules(void);
char *qj_store_dictionaries(const char *data_dir, const char *user_dir, const char *request_json);
char *qj_store_downloads(const char *user_dir, const char *request_json);
char *qj_store_stats(const char *user_dir);
char *qj_store_stats_detail(const char *data_dir, const char *user_dir, const char *language);
char *qj_store_vocabulary(const char *data_dir, const char *user_dir, const char *request_json);
char *qj_store_export_files(const char *user_dir);
size_t qj_store_clear_learning(const char *user_dir, bool habits, bool vocabulary);

/// Cross-platform clipboard sync. Sync only runs while the host app is active on iOS.
char *qj_clipboard_sync_default_name(const char *user_dir, bool chinese);
bool qj_clipboard_sync_start(const char *user_dir, const char *name, const char *model, int32_t limit);
void qj_clipboard_sync_stop(void);
char *qj_clipboard_sync_info(void);
void qj_clipboard_sync_found(const char *device_id, const char *name, const char *model, const char *address);
void qj_clipboard_sync_gone(const char *device_id);
void qj_clipboard_sync_changed(void);
char *qj_clipboard_sync_poll(int32_t timeout_millis);
char *qj_clipboard_sync_devices(void);
void qj_clipboard_sync_watch(bool watching);
char *qj_clipboard_sync_begin_pairing(void);
void qj_clipboard_sync_cancel_pairing(void);
bool qj_clipboard_sync_join(const char *address, const char *code);
void qj_clipboard_sync_unpair(const char *device_id);
/// Optional self-hosted relay. Pairing and clipboard payloads stay end-to-end encrypted.
bool qj_clipboard_relay_start(const char *relay_address, const char *token);
void qj_clipboard_relay_stop(void);
bool qj_clipboard_relay_join(const char *relay_address, const char *token,
                             const char *target_device_id, const char *code);
bool qj_clipboard_relay_sync_peer(const char *relay_address, const char *token,
                                  const char *target_device_id);

#ifdef __cplusplus
}
#endif

#endif /* QINGJIAN_IOS_H */
