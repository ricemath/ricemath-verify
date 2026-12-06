#ifndef XLL_REPLAY_H
#define XLL_REPLAY_H
#include <stddef.h>
#include <minwindef.h>
/* Replay the results file against the loaded XLL; return the failure count. */
unsigned replay(HMODULE module, const char *path);
/* Name of the C export behind replay function number index, or NULL. */
const char *replay_name(size_t index);
#endif
