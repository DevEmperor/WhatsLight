#pragma once

// The C interface of core/src/lib.rs, where everything is explained

#include <cstddef>
#include <cstdint>

extern "C" {

struct WhatsLightCore;
struct WhatsLightAnimation;

struct WhatsLightAnimationFrame {
    const uint8_t *rgba;
    uint32_t width;
    uint32_t height;
    uint32_t milliseconds;
};

using WhatsLightChanged = void (*)(void *context, const char *json, size_t length);
using WhatsLightFrame = void (*)(void *context, const char *slot, uint32_t width, uint32_t height, const uint8_t *rgba);

WhatsLightCore *whatslight_start(const char *options, void *context, WhatsLightChanged changed, WhatsLightFrame frame);
void whatslight_send(WhatsLightCore *core, const char *json);
void whatslight_stop(WhatsLightCore *core);

uint8_t *whatslight_language(const char *wanted, const char *desktop, size_t *length);
size_t whatslight_plural(const char *language, uint64_t number);
uint8_t *whatslight_emoji(size_t *length);
uint8_t *whatslight_thumbnail(const char *key, size_t *length);
void whatslight_free(uint8_t *bytes, size_t length);
bool whatslight_signed(const uint8_t *key, size_t keyLength, const uint8_t *data, size_t dataLength, const uint8_t *signature, size_t signatureLength);

WhatsLightAnimation *whatslight_animation_open(const char *path, bool still);
WhatsLightAnimation *whatslight_video_still(const char *path, uint32_t side);
size_t whatslight_animation_length(const WhatsLightAnimation *animation);
WhatsLightAnimationFrame whatslight_animation_frame(const WhatsLightAnimation *animation, size_t index);
void whatslight_animation_close(WhatsLightAnimation *animation);
}
