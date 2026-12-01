#ifndef TALOS_DROP_H
#define TALOS_DROP_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define TALOS_DROP_OK                    0
#define TALOS_DROP_ERR_NULL_POINTER     -1
#define TALOS_DROP_ERR_INVALID_UTF8     -2
#define TALOS_DROP_ERR_STARTER_NOT_FOUND -3
#define TALOS_DROP_ERR_GAME_NOT_FOUND   -4
#define TALOS_DROP_ERR_PANIC            -5

/**
 * Launch Endfield with a suspended Games.exe as its parent process, wait until
 * the game exits, terminate the suspended starter, and optionally write the
 * game's exit code to `out_exit_code`.
 *
 * @param starter_path  UTF-8 path to Games.exe, Launcher.exe, or launcher root directory.
 * @param game_path     UTF-8 path to Endfield.exe or game directory.
 * @param args          Optional UTF-8 extra arguments for Endfield.exe (may be NULL).
 * @param out_exit_code Optional pointer receiving the game's exit code (may be NULL).
 * @return 0 on success, negative TALOS_DROP_ERR_* on invalid input/missing files,
 *         or a positive Win32 GetLastError() code (e.g. 740 = ERROR_ELEVATION_REQUIRED).
 */
int32_t talos_drop_launch(
    const char *starter_path,
    const char *game_path,
    const char *args,
    uint32_t *out_exit_code
);

#ifdef __cplusplus
}
#endif

#endif /* TALOS_DROP_H */
