// A stand-in for SDL's header: MAME's `osdlib_unix.cpp` includes it only for
// the clipboard calls, which chdman never makes. These stubs let the file
// build without SDL (the clipboard then reads empty and writes nothing).
#pragma once
static inline int SDL_HasClipboardText() { return 0; }
static inline char *SDL_GetClipboardText() { return nullptr; }
static inline void SDL_free(void *) {}
static inline int SDL_SetClipboardText(const char *) { return -1; }
