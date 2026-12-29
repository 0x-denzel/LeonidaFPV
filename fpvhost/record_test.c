/* record.h without a game: a stand-in recorder and window.
 *   gcc -O2 -o build\fpvhost\record-test.exe fpvhost\record_test.c <the flags in BUILDING.md>
 * Makes and removes record-test-<pid> in the working directory. */
#include "fpvhost.c"

#define CHECK(x) do { if (!(x)) { printf("FAIL line %d: %s\n", __LINE__, #x); return 1; } } while (0)
static volatile LONG fake_state, stops, pauses, resumes, closed_after;
static int fake_start(const RecorderSettings *s) { (void)s; fake_state = 1; return 1; }
static DWORD WINAPI fake_finish(void *u) { (void)u; Sleep(300); fake_state = 0; return 0; }
static void fake_stop(void) { stops++; fake_state = 2; CloseHandle(CreateThread(NULL, 0, fake_finish, NULL, 0, NULL)); }
static void fake_poll(RecorderStatus *s) { memset(s, 0, sizeof *s); s->state = fake_state; }
static void fake_pause(int on) { if (on) pauses++; else resumes++; }

static LRESULT CALLBACK game_proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if (m == WM_CLOSE) { closed_after = fake_state == 0 ? 1 : 2; return 0; }
    return DefWindowProcW(h, m, w, l);
}
static DWORD WINAPI game_window(void *u) {
    WNDCLASSW c = {.lpfnWndProc = game_proc, .hInstance = GetModuleHandleW(NULL), .lpszClassName = L"record-test"};
    RegisterClassW(&c);
    g_game = CreateWindowW(L"record-test", L"", WS_OVERLAPPEDWINDOW, 0, 0, 90, 90, NULL, NULL, c.hInstance, NULL);
    SetEvent((HANDLE)u);
    MSG m;
    while (GetMessageW(&m, NULL, 0, 0) > 0) DispatchMessageW(&m);
    return 0;
}
static void settle(void) { for (int i = 0; i < 16; i++) record_poll(); }

int main(void) {
    wchar_t home[MAX_PATH], own[MAX_PATH * 2], file[MAX_PATH * 2], part[MAX_PATH * 3];
    GetCurrentDirectoryW(MAX_PATH - 60, home);
    _snwprintf(home + wcslen(home), 50, L"\\record-test-%lu", GetCurrentProcessId());
    CreateDirectoryW(home, NULL);
    _snwprintf(g_ini, sizeof g_ini / sizeof *g_ini, L"%ls\\test.ini", home);
    g_rec_start = fake_start; g_rec_stop = fake_stop; g_rec_poll = fake_poll; g_rec_pause = fake_pause;
    HANDLE up = CreateEventW(NULL, FALSE, FALSE, NULL);
    CreateThread(NULL, 0, game_window, up, 0, NULL);
    WaitForSingleObject(up, 5000);
    g_drone = (fpv_drone *)&g_drone; /* only asked whether there is one */

    camera_load();
    record_load();
    CHECK(g_bridge.rec_osd == 1 && g_bridge.rec_mbps == 40);
    record_set(REC_SET_MBPS, 80); record_set(REC_SET_MBPS, 9000); record_set(77, 1);
    g_bridge.rec_mbps = 0;
    record_load();
    CHECK(g_bridge.rec_mbps == 80);

    /* A folder with letters this Windows' own code page may lack. */
    _snwprintf(own, MAX_PATH * 2, L"%ls\\vid\u00e9os \u65e5\u672c", home);
    CreateDirectoryW(own, NULL);
    record_use_folder(own);
    CHECK(record_path(file, MAX_PATH * 2));
    HANDLE f = CreateFileW(file, GENERIC_WRITE, 0, NULL, CREATE_NEW, 0, NULL);
    CHECK(f != INVALID_HANDLE_VALUE);
    CloseHandle(f);
    WIN32_FIND_DATAW d;
    _snwprintf(part, MAX_PATH * 3, L"%ls\\*.mp4", own);
    HANDLE s = FindFirstFileW(part, &d);
    CHECK(s != INVALID_HANDLE_VALUE);
    FindClose(s);
    _snwprintf(part, MAX_PATH * 3, L"%ls.part", file);
    CloseHandle(CreateFileW(part, GENERIC_WRITE, 0, NULL, CREATE_NEW, 0, NULL));
    record_path(own + MAX_PATH, 1); /* too small a buffer: refused, but the leftover copy goes */
    CHECK(GetFileAttributesW(part) == INVALID_FILE_ATTRIBUTES && GetFileAttributesW(file) != INVALID_FILE_ATTRIBUTES);
    DeleteFileW(file);

    /* The pause menu holds a recording, once, and each recording starts running. */
    record_hold(1);
    CHECK(!pauses);
    record_toggle("test");
    CHECK(g_bridge.rec_state == 1);
    Sleep(5);
    record_hold(0);
    record_hold(1); record_hold(1);
    CHECK(pauses == 1 && !resumes);
    Sleep(450);
    record_hold(1);
    record_hold(0);
    CHECK(!resumes); /* the game's blur is still fading */
    Sleep(1100);
    record_hold(0); record_hold(0);
    CHECK(pauses == 1 && resumes == 1);
    /* A stutter is no menu: no blur, so the recording goes on at once. */
    record_hold(1);
    Sleep(150);
    record_hold(1);
    record_hold(0);
    CHECK(pauses == 2 && resumes == 2);
    settle();
    CHECK(g_bridge.rec_ready == 0);

    /* The gamepad and the radio keep a switch each, also in the ini. */
    record_bind(2, 5, 0);
    g_pad_flies = 1;
    record_use_binding();
    CHECK(g_rec_kind == 0);
    record_bind(2, 9, 2);
    g_pad_flies = 0;
    record_load();
    CHECK(g_rec_kind == 2 && g_rec_index == 5 && g_rec_bind[1].index == 9 && g_rec_bind[1].flags == 2);

    /* Tilt starts on the D-pad alone. A trigger tilts only once the pilot binds it, and then instead. */
    g_pad_flies = 1;
    hold_use_binding();
    fpv_raw_radio pad;
    memset(&pad, 0, sizeof pad);
    pad.axis_count = 6; pad.button_count = 16;
    for (int k = 0; k < 6; k++) pad.aux_index[k] = -1;
    pad.raw_axes[4] = pad.raw_axes[5] = 1.0f;
    for (int k = 0; k < HOLDS; k++) CHECK(!hold_held(&pad, &g_hold_bind[k][1]));
    pad.raw_buttons = 1u << 14 | 1u << 13;
    CHECK(hold_held(&pad, &g_hold_bind[2][1]) && hold_held(&pad, &g_hold_bind[3][1]));
    hold_bind(2, 1, 5, 0);
    hold_bind(3, 1, 4, 0);
    memset(g_hold_bind, 0, sizeof g_hold_bind);
    camera_load();
    CHECK(hold_held(&pad, &g_hold_bind[2][1]) && hold_held(&pad, &g_hold_bind[3][1]));
    pad.raw_axes[4] = pad.raw_axes[5] = 0.0f;
    CHECK(!hold_held(&pad, &g_hold_bind[2][1]) && !hold_held(&pad, &g_hold_bind[3][1]));
    /* The further it is pressed, the more: nothing at rest, a little when touched, all at the end. */
    float light, half;
    pad.raw_axes[5] = 0.1f;
    CHECK(hold_held(&pad, &g_hold_bind[2][1]) == 0.0f);
    pad.raw_axes[5] = 0.3f; light = hold_held(&pad, &g_hold_bind[2][1]);
    pad.raw_axes[5] = 0.6f; half = hold_held(&pad, &g_hold_bind[2][1]);
    pad.raw_axes[5] = 0.98f;
    CHECK(light > 0.03f && light < 0.15f && half > 0.25f && half < 0.5f && hold_held(&pad, &g_hold_bind[2][1]) == 1.0f);
    HostBind dial[2] = {{1, 3, 0}, {1, 3, 1}}; /* the two ways of one dial */
    pad.raw_axes[3] = -0.6f;
    CHECK(hold_held(&pad, &dial[0]) == 0.0f && hold_held(&pad, &dial[1]) == half);
    g_pad_flies = 0;

    /* Closing the game's window finishes the file first, then reaches the game. */
    SendMessageW(g_game, WM_CLOSE, 0, 0);
    CHECK(stops == 1 && closed_after == 1);
    settle();
    CHECK(g_bridge.rec_state == 0);
    SendMessageW(g_game, WM_CLOSE, 0, 0);
    CHECK(stops == 1);

    record_use_folder(NULL);
    CHECK(strstr(g_bridge.rec_folder, "\\LeonidaFPV"));
    DeleteFileW(g_ini);
    RemoveDirectoryW(own);
    CHECK(RemoveDirectoryW(home));
    puts("PASS");
    return 0;
}
