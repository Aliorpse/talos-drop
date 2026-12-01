# talos-drop

A minimal tool to bypass the *Arknights: Endfield* launcher and start the game directly.

It spawns the official `Games.exe` suspended and launches `Endfield.exe` with it as the parent process so the game's launcher check passes without running the launcher UI.
  
## Usage

### Executable

```text
talos-drop.exe [-- <game_args...>]
talos-drop.exe <starter_path> <game_path> [-- <game_args...>]
```

When no paths are provided, the program reads from the registry. If missing or invalid, it prompts via the Windows Open File dialog and saves the paths to the registry.

- **`<starter_path> <game_path>`**: Uses both paths explicitly (accepts either `.exe` files or directories).
- **`-- <game_args...>`**: Passed through verbatim to `Endfield.exe`.

### Library

#### Rust (`rlib`)

```rust
use std::ffi::OsStr;

let exit_code = talos_drop::launch(
    r"C:\Program Files\Hypergryph Launcher",
    r"D:\Games\Arknights Endfield",
    Some(OsStr::new("-launcher_lang=zh-cn -force-d3d11")),
)?;
```

#### C (`staticlib`)

See [`include/talos_drop.h`](include/talos_drop.h):

```c
#include "talos_drop.h"

uint32_t exit_code = 0;
int32_t rc = talos_drop_launch(
    "C:\\Program Files\\Hypergryph Launcher",
    "D:\\Games\\Arknights Endfield",
    "-launcher_lang=zh-cn -force-d3d11",
    &exit_code
);
```

## Common Launch Arguments

`Endfield.exe` defaults to Vulkan and the system/Wine locale when started without arguments. You can customize it by:

| Flag | Description |
| --- | --- |
| `-launcher_lang=<lang>` | Set game language (e.g. `zh-cn`, `zh-tw`, `en-us`, `ja-jp`, `ko-kr`) |
| `-force-d3d11` | Force Direct3D 11 renderer instead of Vulkan |
| `-BeyondGameDeepProfiler` | Enable deep profiler diagnostics |
| `-launcher_sub_channel=<id>` | Pass launcher sub-channel identifier |
| `-tracking_code="<code_str>"` | Pass launcher tracking code |
| `-wid=<hwnd>` | Pass parent launcher window handle (used by the official launcher) |

## Build

```bash
cargo build-all
```

Artifacts under `target/x86_64-pc-windows-gnu/release/`:

- `libtalos_drop.rlib`
- `libtalos_drop.a`
- `talos-drop.exe`

# Credits

[LLauncher](https://github.com/AugustLigh/LLauncher) - Original implementation
