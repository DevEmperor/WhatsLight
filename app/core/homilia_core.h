#pragma once

// The C interface of core/src/lib.rs, where everything is explained

#include <cstddef>
#include <cstdint>

extern "C" {

struct HomiliaCore;
struct HomiliaAnimation;

struct HomiliaAnimationFrame {
    const uint8_t *rgba;
    uint32_t width;
    uint32_t height;
    uint32_t milliseconds;
};

using HomiliaChanged = void (*)(void *context, const char *json, size_t length);
using HomiliaFrame = void (*)(void *context, const char *slot, uint32_t width, uint32_t height, const uint8_t *rgba);

HomiliaCore *homilia_start(const char *options, void *context, HomiliaChanged changed, HomiliaFrame frame);
void homilia_send(HomiliaCore *core, const char *json);
void homilia_stop(HomiliaCore *core);

uint8_t *homilia_emoji(size_t *length);
uint8_t *homilia_thumbnail(const char *key, size_t *length);
void homilia_free(uint8_t *bytes, size_t length);

HomiliaAnimation *homilia_animation_open(const char *path, bool still);
size_t homilia_animation_length(const HomiliaAnimation *animation);
HomiliaAnimationFrame homilia_animation_frame(const HomiliaAnimation *animation, size_t index);
void homilia_animation_close(HomiliaAnimation *animation);
}
