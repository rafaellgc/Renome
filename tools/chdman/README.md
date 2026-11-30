# chdman for Renome

Renome carries a copy of MAME's `chdman` to create, check, extract and
recompress CHD disk images. The binaries live in
`crates/renome-core/assets/chdman/`; their licenses are in
`THIRD-PARTY-NOTICES.md` there (BSD-3-Clause, zlib, BSD, MIT, public domain:
nothing in chdman is GPL).

| File | Where it comes from |
|---|---|
| `chdman-windows-x86_64.exe` | the official MAME 0.289 release `mame0289b_x64.exe` (SHA-256 `a1aa7912…c7d`), file `chdman.exe` extracted with 7-Zip |
| `chdman-linux-x86_64` | `build.py` in an Ubuntu 22.04 container (glibc 2.35, static libstdc++) |
| `chdman-macos-universal` | `build.py` once per architecture on macOS, joined with `lipo -create` |

## Building (Linux, macOS)

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/mamedev/mame.git
cd mame && git sparse-checkout set 3rdparty src/lib src/osd src/tools docs/legal && git checkout mame0289
python3 tools/chdman/build.py mame chdman-linux-x86_64 --version 0.289
```

On Linux, do it in an `ubuntu:22.04` container (`apt install g++ gcc python3
binutils`) so the program asks for nothing newer than glibc 2.35. On macOS
run it twice with `--arch x86_64` and `--arch arm64` and join the results:
`lipo -create -output chdman-macos-universal chdman-x86_64 chdman-arm64`.

`build.py` compiles the sources and definitions MAME's own build scripts
(`scripts/src/lib.lua`, `3rdparty.lua`, `tools.lua`) give the `chdman`
project; `shim/SDL2/SDL.h` stands in for SDL, whose clipboard calls chdman
never makes.
