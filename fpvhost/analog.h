#pragma once
#include <windows.h>
// Only exchange a small snapshot, never a pointer to the live flight frame.
// Matches register b1. Each uint4 holds two packed libfpv rows.
typedef struct AnalogSignal {
    unsigned count;
    float roll, boost, sweep;
    float tint[2], loss, reserved;
    unsigned char lines[320 * 8];
} AnalogSignal;
typedef struct AnalogFeed {
    unsigned height, field, wide;
    float luma, chroma, sharp;
    AnalogSignal link;
} AnalogFeed;
typedef int (*AnalogPublish)(const AnalogFeed *);
typedef AnalogPublish (*AnalogStart)(void (*log_line)(const char *, ...), int mode);
// Framing lines over the picture: 0 none, 1 3x3, 2 diagonals, 3 both. Drawn after the recorder has
// its copy, so never in a video. Call it every pass: they go when the calls stop.
typedef void (*OverlayGrid)(int lines, int wide);
// The OSD over the picture, kept out of the video the same way. The text is what lib.rs pilot_osd()
// writes, NULL for none.
typedef void (*OverlayOsd)(const char *text);
// Video recording (recorder.h). Start and stop return at once; the file is
// finished in the background, and poll says how it went.
typedef struct RecorderStatus {
    int state;              // 0 off (text: the last file), 1 recording, 2 finishing the file, 3 failed (text: why)
    int available;          // the game's picture has been seen
    unsigned seconds, dropped;
    char text[68];
} RecorderStatus;
typedef struct RecorderSettings {
    const wchar_t *path;
    unsigned height;        // 0: the game's own
    unsigned fps, mbps;
    int same_card;          // encode on the card that draws the game, even if another one can
} RecorderSettings;
typedef int (*RecorderStart)(const RecorderSettings *);
typedef void (*RecorderPause)(int on); // time stands still in the file while on
typedef void (*RecorderStop)(void);
typedef void (*RecorderPoll)(RecorderStatus *);
