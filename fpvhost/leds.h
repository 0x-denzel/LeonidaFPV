/* The drone's LEDs as lights for the game, in one colour of the pilot's choice. Ported from Vice City FPV (bwcon, GPL-3.0; led_color.h and drone.cpp).
 * Included by fpvhost.c and by race-led-test.c. */
#ifndef LEONIDA_LEDS_H
#define LEONIDA_LEDS_H

#include <libfpv.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

enum { LED_OFF = 0, LED_PINK = 2, LED_CHOICES = 9, LED_LIGHTS = 4 };

/* The number is what leonidafpv.ini keeps (led_color): new ones go at the end. 1 was the colours of
 * Betaflight's own LED setup and is pink now (led_choice). */
static const uint8_t LED_COLOR[LED_CHOICES][3] = {
    {0, 0, 0},    {255, 0, 127}, {255, 0, 127}, {0, 255, 255}, {0, 0, 255},
    {255, 127, 0}, {0, 255, 0},  {255, 0, 0},   {127, 0, 255},
};

typedef struct {
    uint32_t count;
    float at[LED_LIGHTS][3];  /* from the drone's centre: right, forward, up (m) */
    uint32_t rgb[LED_LIGHTS]; /* 0xRRGGBB */
} LedLights;

static int led_choice(int saved) { return saved == 1 || saved < 0 || saved >= LED_CHOICES ? LED_PINK : saved; }

/* One light for each quarter of the drone that has a lit LED, so a long strip costs the game no
 * more than a short one. A quad with no strip in Betaflight gets a light on each arm. */
static void led_lights(const fpv_frame *f, int choice, LedLights *out) {
    float at[LED_LIGHTS][2] = {{0}}, reach = 0.0f;
    uint8_t rgb[LED_LIGHTS][3] = {{0}};
    int lit[LED_LIGHTS] = {0};
    memset(out, 0, sizeof *out);
    if (choice <= LED_OFF || choice >= LED_CHOICES || (f->flags & FPV_DRONE_CHUPITO)) return;
    for (int m = 0; m < 4; m++) reach += hypotf(f->motors[m].position[0], f->motors[m].position[1]) * 0.25f;
    if (!(reach > 0.0f && reach < 1.0f)) return;
    const uint8_t *paint = LED_COLOR[choice];
    if (f->led_count == 0) {
        for (int q = 0; q < LED_LIGHTS; q++) {
            lit[q] = 1;
            at[q][0] = q & 1 ? 15.0f : 0.0f;
            at[q][1] = q & 2 ? 15.0f : 0.0f;
            memcpy(rgb[q], paint, 3);
        }
    }
    for (uint32_t i = 0; i < f->led_count && i < FPV_MAX_LEDS; i++) {
        const uint8_t *c = f->led_rgb[i], *g = f->led_grid[i];
        int bright = c[0] > c[1] ? c[0] : c[1];
        if (c[2] > bright) bright = c[2];
        if (c[0] + c[1] + c[2] < 24) continue; /* off, or blinking and dark now */
        int q = (g[0] >= 8 ? 1 : 0) | (g[1] >= 8 ? 2 : 0);
        for (int k = 0; k < 3; k++) {
            uint8_t v = (uint8_t)(paint[k] * bright / 255);
            if (v > rgb[q][k]) rgb[q][k] = v;
        }
        at[q][0] += g[0];
        at[q][1] += g[1];
        lit[q]++;
    }
    /* A corner cell's centre lands halfway out along an arm of an X frame. Grid y 0 is the front. */
    const float spread = 0.55f * 0.754f * reach;
    for (int q = 0; q < LED_LIGHTS; q++) {
        if (!lit[q]) continue;
        float *p = out->at[out->count];
        p[0] = ((at[q][0] / lit[q] + 0.5f) / 8.0f - 1.0f) * spread;
        p[1] = (1.0f - (at[q][1] / lit[q] + 0.5f) / 8.0f) * spread;
        p[2] = 0.0f;
        out->rgb[out->count++] = (uint32_t)rgb[q][0] << 16 | (uint32_t)rgb[q][1] << 8 | rgb[q][2];
    }
}

#endif
