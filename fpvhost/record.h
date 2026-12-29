/* Included by fpvhost.c. The host's side of video recording: when, where and how it is shown. The
 * recording itself is in recorder.h, inside analog.dll, which already sees every finished frame. */

static RecorderStart g_rec_start;
static RecorderStop g_rec_stop;
static RecorderPoll g_rec_poll;
static RecorderPause g_rec_pause;
static int g_rec_kind, g_rec_index = -1, g_rec_btn_was;
static uint32_t g_rec_flags;
static double g_rec_failed_us;

static void record_connect(HMODULE dll) {
    FARPROC start = GetProcAddress(dll, "recorder_start_v3"), stop = GetProcAddress(dll, "recorder_stop"),
            poll = GetProcAddress(dll, "recorder_poll"), pause = GetProcAddress(dll, "recorder_pause");
    if (!start || !stop || !poll || !pause) return;
    memcpy(&g_rec_start, &start, sizeof start);
    memcpy(&g_rec_stop, &stop, sizeof stop);
    memcpy(&g_rec_poll, &poll, sizeof poll);
    memcpy(&g_rec_pause, &pause, sizeof pause);
}

static void record_note(uint32_t state, const char *text) {
    if (state == 3) g_rec_failed_us = qpc_us();
    g_bridge.rec_state = state;
    snprintf(g_bridge.rec_message, sizeof g_bridge.rec_message, "%s", text);
}

static void record_stop(const char *why) {
    if (!g_rec_stop || g_bridge.rec_state != 1) return;
    logf_("recording: stopping (%s)", why);
    g_rec_stop();
}

/* The game's pause menu holds the recording too, so the video goes straight on after it. The
 * recorder itself leaves out the menu's first moments. The game's blur fades out for up to 0.9 s
 * once it runs again, so the recording waits for that too. A stutter has no blur: it goes on at once. */
static void record_hold(int on) {
    static int held, was;
    static double paused_us, started_us, since_us;
    int running = g_bridge.rec_state == 1;
    if (running && !was) started_us = qpc_us();
    was = running;
    if (on) {
        paused_us = qpc_us();
        if (since_us == 0) since_us = paused_us;
    } else if (held && paused_us - since_us > 400000.0 && qpc_us() - paused_us < 1050000.0) {
        on = 1;
    } else {
        since_us = 0;
    }
    /* The game still shows the movie's grid for a frame or two: the video starts without it. */
    if (running && g_bridge.camera_grid && qpc_us() - started_us < 250000.0) on = 1;
    if (!g_rec_pause || g_bridge.rec_state != 1) held = 0; /* each recording starts running */
    else if (on != held) {
        held = on;
        g_rec_pause(on);
        logf_("recording: %s", on ? "held" : "goes on");
    }
}

/* The game's window closes (Alt+F4, its close button): the file gets a proper end first. The
 * window's thread waits for it, for a few seconds at most. */
static HWND g_game; /* ui.c finds it */
static WNDPROC g_rec_window_next;
static void record_finish(void) {
    RecorderStatus s;
    g_rec_poll(&s);
    if (s.state != 1 && s.state != 2) return;
    logf_("recording: the game is closing, finishing the file");
    g_rec_stop();
    for (int i = 0; i < 400 && (s.state == 1 || s.state == 2); i++) {
        Sleep(10);
        g_rec_poll(&s);
    }
}
static LRESULT CALLBACK record_window(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_CLOSE || (msg == WM_ENDSESSION && wp)) record_finish();
    return IsWindowUnicode(h) ? CallWindowProcW(g_rec_window_next, h, msg, wp, lp) : CallWindowProcA(g_rec_window_next, h, msg, wp, lp);
}
static void record_watch_window(void) {
    static HWND watched;
    if (!g_game || g_game == watched || !IsWindow(g_game)) return;
    LONG_PTR was = IsWindowUnicode(g_game) ? GetWindowLongPtrW(g_game, GWLP_WNDPROC) : GetWindowLongPtrA(g_game, GWLP_WNDPROC);
    if (!was || was == (LONG_PTR)record_window) return;
    if (watched && IsWindow(watched)) return; /* one window at a time: `next` is its own */
    g_rec_window_next = (WNDPROC)was;
    watched = g_game;
    if (IsWindowUnicode(g_game)) SetWindowLongPtrW(g_game, GWLP_WNDPROC, (LONG_PTR)record_window);
    else SetWindowLongPtrA(g_game, GWLP_WNDPROC, (LONG_PTR)record_window);
}

/* <Videos>\LeonidaFPV, or [settings] record_folder. */
static int record_folder(wchar_t *folder) {
    /* The ini holds only this Windows' own letters. The menu writes any other as *1234, its
     * code; a path has no * of its own. */
    wchar_t kept[MAX_PATH * 5];
    if (GetPrivateProfileStringW(L"settings", L"record_folder", L"", kept, MAX_PATH * 5, g_ini)) {
        int n = 0;
        for (const wchar_t *k = kept; *k && n < MAX_PATH - 1; n++) {
            unsigned code;
            if (*k == L'*' && wcslen(k) >= 5 && swscanf(k + 1, L"%4x", &code) == 1) {
                folder[n] = (wchar_t)code;
                k += 5;
            } else {
                folder[n] = *k++;
            }
        }
        folder[n] = 0;
        return 1;
    }
    if (SHGetFolderPathW(NULL, CSIDL_MYVIDEO | CSIDL_FLAG_CREATE, NULL, SHGFP_TYPE_CURRENT, folder) != S_OK) return 0;
    wcscat(folder, L"\\LeonidaFPV");
    return 1;
}
static void record_show_folder(void) {
    wchar_t folder[MAX_PATH * 2];
    g_bridge.rec_folder[0] = 0;
    if (record_folder(folder) &&
        !WideCharToMultiByte(CP_UTF8, 0, folder, -1, g_bridge.rec_folder, sizeof g_bridge.rec_folder, NULL, NULL))
        g_bridge.rec_folder[sizeof g_bridge.rec_folder - 1] = 0; /* longer than the menu shows */
}

/* The file for a new recording. The folder is made if needed, and must take a file. */
static int record_path(wchar_t *path, size_t size) {
    wchar_t folder[MAX_PATH * 2];
    if (!record_folder(folder)) return 0;
    int made = SHCreateDirectoryExW(NULL, folder, NULL);
    if (made != ERROR_SUCCESS && made != ERROR_ALREADY_EXISTS && made != ERROR_FILE_EXISTS) {
        SetLastError((DWORD)made);
        return 0;
    }
    /* Copies a closing game never finished. Their videos are whole beside them. */
    WIN32_FIND_DATAW found;
    wchar_t part[MAX_PATH * 3];
    _snwprintf(part, MAX_PATH * 3, L"%ls\\LeonidaFPV *.mp4.part", folder);
    HANDLE search = FindFirstFileW(part, &found);
    if (search != INVALID_HANDLE_VALUE) {
        do {
            _snwprintf(part, MAX_PATH * 3, L"%ls\\%ls", folder, found.cFileName);
            DeleteFileW(part);
        } while (FindNextFileW(search, &found));
        FindClose(search);
    }
    SYSTEMTIME t;
    GetLocalTime(&t);
    int n = _snwprintf(path, size, L"%ls\\LeonidaFPV %04u-%02u-%02u %02u-%02u-%02u.mp4", folder, t.wYear, t.wMonth, t.wDay,
                       t.wHour, t.wMinute, t.wSecond);
    if (n <= 0 || (size_t)n >= size) return 0;
    HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_NEW, FILE_FLAG_DELETE_ON_CLOSE, NULL);
    if (f == INVALID_HANDLE_VALUE) return 0;
    CloseHandle(f);
    return 1;
}

/* The settings the menu offers. Any other value in the ini is kept until the menu changes it. */
enum { REC_SET_OSD, REC_SET_HEIGHT, REC_SET_FPS, REC_SET_MBPS, REC_SETS };
static const wchar_t *const REC_KEYS[REC_SETS] = {L"record_osd", L"record_height", L"record_fps", L"record_mbps"};
static void record_set(int which, int value) {
    uint32_t *const at[REC_SETS] = {&g_bridge.rec_osd, &g_bridge.rec_height, &g_bridge.rec_fps, &g_bridge.rec_mbps};
    static const int least[REC_SETS] = {0, 0, 24, 5}, most[REC_SETS] = {1, 4320, 120, 200};
    if (which < 0 || which >= REC_SETS || value < least[which] || value > most[which]) return;
    wchar_t text[16];
    *at[which] = (uint32_t)value;
    _snwprintf(text, 16, L"%d", value);
    WritePrivateProfileStringW(L"settings", REC_KEYS[which], text, g_ini);
}
static void record_load_settings(void) {
    int h = (int)GetPrivateProfileIntW(L"settings", REC_KEYS[REC_SET_HEIGHT], 1080, g_ini);
    int fps = (int)GetPrivateProfileIntW(L"settings", REC_KEYS[REC_SET_FPS], 60, g_ini);
    int mbps = (int)GetPrivateProfileIntW(L"settings", REC_KEYS[REC_SET_MBPS], 40, g_ini);
    g_bridge.rec_osd = GetPrivateProfileIntW(L"settings", REC_KEYS[REC_SET_OSD], 1, g_ini) != 0;
    g_bridge.rec_height = h <= 0 ? 0 : h < 360 ? 360 : (uint32_t)h;
    g_bridge.rec_fps = fps < 24 || fps > 120 ? 60 : (uint32_t)fps;
    g_bridge.rec_mbps = mbps < 5 || mbps > 200 ? 40 : (uint32_t)mbps;
    record_show_folder();
}

/* Windows' own folder window, on a thread of its own: the flight must not wait for it. */
static const GUID REC_DIALOG = {0xdc1c5a9c, 0xe88a, 0x4dde, {0xa5, 0xa1, 0x60, 0xf8, 0x2a, 0x20, 0xae, 0xf7}};
static const GUID REC_IDIALOG = {0xd57c7288, 0xd4ad, 0x4768, {0xbe, 0x02, 0x9d, 0x96, 0x95, 0x32, 0xd9, 0x60}};
static const GUID REC_IITEM = {0x43826d1e, 0xe718, 0x42ee, {0xbc, 0x55, 0xa1, 0xe2, 0x61, 0xc3, 0x7b, 0xfe}};
static wchar_t g_rec_picked[MAX_PATH];
static volatile LONG g_rec_picking; /* 0 no, 1 open, 2 picked */
static DWORD WINAPI record_pick(void *owner) {
    LONG result = 0;
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    IFileOpenDialog *d = NULL;
    if (SUCCEEDED(CoCreateInstance(&REC_DIALOG, NULL, CLSCTX_INPROC_SERVER, &REC_IDIALOG, (void **)&d))) {
        wchar_t folder[MAX_PATH * 2];
        IShellItem *item = NULL;
        d->lpVtbl->SetOptions(d, FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR);
        d->lpVtbl->SetTitle(d, L"Save videos in");
        if (record_folder(folder) && SUCCEEDED(SHCreateItemFromParsingName(folder, NULL, &REC_IITEM, (void **)&item))) {
            d->lpVtbl->SetFolder(d, item);
            item->lpVtbl->Release(item);
        }
        item = NULL;
        if (SUCCEEDED(d->lpVtbl->Show(d, (HWND)owner)) && SUCCEEDED(d->lpVtbl->GetResult(d, &item))) {
            wchar_t *name = NULL;
            if (SUCCEEDED(item->lpVtbl->GetDisplayName(item, SIGDN_FILESYSPATH, &name))) {
                if (wcslen(name) < MAX_PATH - 40) { /* room for the file's name */
                    wcscpy(g_rec_picked, name);
                    result = 2;
                }
                CoTaskMemFree(name);
            }
            item->lpVtbl->Release(item);
        }
        d->lpVtbl->Release(d);
    }
    CoUninitialize();
    InterlockedExchange(&g_rec_picking, result);
    return 0;
}
static void record_flags(void) {
    g_bridge.rec_ready = g_rec_picking == 1 ? 2u : 0u;
}
static void record_use_folder(const wchar_t *folder) {
    wchar_t kept[MAX_PATH * 5];
    int n = 0;
    for (const wchar_t *c = folder; c && *c && n < MAX_PATH * 5 - 6; c++) {
        if (*c < 128) kept[n++] = *c;
        else n += _snwprintf(kept + n, 6, L"*%04x", *c);
    }
    kept[n] = 0;
    WritePrivateProfileStringW(L"settings", L"record_folder", folder ? kept : NULL, g_ini);
    record_show_folder();
    logf_("recording: folder %s", g_bridge.rec_folder);
}
static void record_folder_command(int what) {
    wchar_t folder[MAX_PATH * 2];
    if (what == 0 && InterlockedCompareExchange(&g_rec_picking, 1, 0) == 0) {
        DWORD pid = 0;
        HWND front = GetForegroundWindow();
        GetWindowThreadProcessId(front, &pid);
        HANDLE t = CreateThread(NULL, 0, record_pick, pid == GetCurrentProcessId() ? front : NULL, 0, NULL);
        if (t) CloseHandle(t);
        else InterlockedExchange(&g_rec_picking, 0);
        record_flags();
    } else if (what == 1 && record_folder(folder)) {
        SHCreateDirectoryExW(NULL, folder, NULL);
        ShellExecuteW(NULL, L"open", folder, NULL, NULL, SW_SHOWNORMAL);
    } else if (what == 2) {
        record_use_folder(NULL);
    }
}

static void record_toggle(const char *who) {
    if (g_bridge.rec_state == 1) {
        record_stop(who);
        return;
    }
    if (g_bridge.rec_state == 2) return; /* the last file is still being finished */
    if (!g_drone || g_parked) return;
    if (!g_rec_start) {
        record_note(3, "Recording needs analog_gpu on in leonidafpv.ini");
        return;
    }
    wchar_t path[MAX_PATH * 2];
    if (!record_path(path, MAX_PATH * 2)) {
        record_note(3, "The recording folder can't be written to");
        logf_("recording: no folder to write to (%lu)", GetLastError());
        return;
    }
    RecorderSettings want = {path, g_bridge.rec_height, g_bridge.rec_fps, g_bridge.rec_mbps,
                             GetPrivateProfileIntW(L"settings", L"record_same_card", 0, g_ini) != 0};
    logf_("recording: starting (%s), height %u, %u fps, %u Mbit/s, OSD %s", who, want.height, want.fps, want.mbps,
          g_bridge.rec_osd ? "on" : "off");
    record_watch_window();
    if (g_rec_start(&want)) record_note(1, "");
}

/* The switch on whichever flies. A press held right now (one that just bound it) does not count. */
static void record_use_binding(void) {
    const HostBind *b = &g_rec_bind[g_pad_flies];
    g_bridge.rec_aux_kind = g_rec_kind = b->kind;
    g_bridge.rec_aux_index = g_rec_index = b->index;
    g_bridge.rec_aux_flags = g_rec_flags = b->flags;
    g_rec_btn_was = 1;
}
static void record_bind(int kind, int index, uint32_t flags) {
    g_rec_bind[g_pad_flies] = (HostBind){kind, index, flags};
    record_use_binding();
    save_settings();
    logf_("record binding: kind %d idx %d flags %u", kind, index, flags);
}

static void record_load(void) {
    host_bind_load(L"record", g_rec_bind);
    record_use_binding();
    record_load_settings();
}

/* Every host pass: the radio's record switch, and what the recorder is doing. */
static void record_poll(void) {
    if (pad_in_menu()) g_rec_btn_was = 1;
    else if (g_rec_kind && g_rec_index >= 0 && g_drone && !g_parked) {
        fpv_raw_radio rr;
        memset(&rr, 0, sizeof rr);
        rr.struct_size = sizeof rr;
        if (fpv_input_get_raw_radio(&rr)) {
            int inv = (g_rec_flags & 1u) != 0, pressed = 0;
            if (g_rec_kind == 2 && g_rec_index < rr.button_count && g_rec_index < 32) {
                pressed = ((rr.raw_buttons >> g_rec_index) & 1u) != 0;
                if (inv) pressed = !pressed;
            } else if (g_rec_kind == 1 && g_rec_index < rr.axis_count && g_rec_index < 8) {
                float v = rr.raw_axes[g_rec_index];
                pressed = inv ? v < -0.25f : v > 0.25f;
            }
            static double since;
            if (bind_pressed(&rr, g_rec_kind, g_rec_index, pressed, &g_rec_btn_was, &since)) record_toggle(g_pad_flies ? "gamepad" : "radio");
        }
    }
    static uint32_t passes;
    if (++passes % 16) return;
    /* Shown for a while, then cleared, so the next failure is news again. */
    if (g_bridge.rec_state == 3 && qpc_us() - g_rec_failed_us > 5e6) g_bridge.rec_state = 0;
    if (g_rec_picking == 2) {
        record_use_folder(g_rec_picked);
        InterlockedExchange(&g_rec_picking, 0);
    }
    if (!g_rec_poll) return;
    RecorderStatus s;
    g_rec_poll(&s);
    g_bridge.rec_available = (uint32_t)s.available;
    record_flags();
    g_bridge.rec_seconds = s.seconds;
    if (g_bridge.rec_state == 1 || g_bridge.rec_state == 2) {
        if ((uint32_t)s.state != g_bridge.rec_state) {
            record_note((uint32_t)s.state, s.state == 0 || s.state == 3 ? s.text : "");
            logf_("recording: %s %s", s.state == 0 ? "saved" : s.state == 2 ? "finishing the file" : "failed:", s.text);
        }
    }
}
