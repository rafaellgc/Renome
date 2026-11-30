#!/usr/bin/env python3
"""Builds `chdman` (MAME's CHD tool) from the MAME source tree, for Linux
and macOS, with nothing but a C/C++ compiler. See README.md.

    python3 build.py MAME_SRC OUT [--cxx g++] [--cc gcc] [--target linux|macos]

MAME_SRC is a checkout of the MAME repository (only 3rdparty/, src/lib/,
src/osd/ and src/tools/ are read). The sources and defines are the ones
MAME's own build scripts give the `chdman` project (scripts/src/*.lua).
"""
import argparse, concurrent.futures, glob, os, platform, subprocess, sys, tempfile

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src"); ap.add_argument("out")
    ap.add_argument("--cxx", default="c++"); ap.add_argument("--cc", default="cc")
    ap.add_argument("--target", default="macos" if sys.platform == "darwin" else "linux")
    ap.add_argument("--arch", action="append", default=[], help="macOS: x86_64 or arm64 (one per run; join the two with lipo)")
    ap.add_argument("--version", default="0.0")
    a = ap.parse_args()
    S = os.path.abspath(a.src)
    p = lambda *x: os.path.join(S, *x)
    mac = a.target == "macos"
    arch = [f for ar in a.arch for f in ("-arch", ar)]
    machine = (a.arch[0] if a.arch else platform.machine()).lower()

    inc = ["src/osd", "src/lib/util", "3rdparty", "3rdparty/zlib", "3rdparty/zstd/lib",
           "3rdparty/flac/include", "3rdparty/flac/src/libFLAC/include", "3rdparty/utf8proc",
           "3rdparty/expat/lib", "3rdparty/lzma/C", "3rdparty/asio/include", "src/lib", "src/osd/modules/lib"]
    inc = [f"-I{p(i)}" for i in inc if os.path.isdir(p(i))] + ["-I" + os.path.join(os.path.dirname(os.path.abspath(__file__)), "shim")]

    common = ["-O2", "-DNDEBUG", "-fno-strict-aliasing", "-w", "-fPIC"] + arch
    cxxflags = ["-std=gnu++20", "-DPTR64=1", "-DLSB_FIRST", "-DCRLF=2", "-DUTF8PROC_STATIC",
                "-DASIO_STANDALONE", "-DASIO_HAS_STD_CHRONO", "-DASIO_NO_DEPRECATED"] \
               + (["-DSDLMAME_MACOSX"] if mac else ["-DSDLMAME_LINUX"]) + ["-DSDLMAME_UNIX"]
    cflags = ["-DZLIB_CONST", "-DUTF8PROC_STATIC", "-DXXH_NAMESPACE=ZSTD_", "-DDEBUGLEVEL=0",
              "-DZSTD_DISABLE_ASM", "-DZ7_ST", "-DZ7_PPMD_SUPPORT", "-DNDEBUG",
              "-DHAVE_CONFIG_H", "-DENABLE_64_BIT_WORDS=1", "-DOGG_FOUND=0", "-DFLAC__HAS_OGG=0",
              "-DHAVE_LROUND=1", "-DHAVE_INTTYPES_H", "-DHAVE_STDBOOL_H", "-DHAVE_STDINT_H",
              "-DHAVE_STDIO_H", "-DHAVE_STDLIB_H", "-DHAVE_STRING_H", "-D_FILE_OFFSET_BITS=64",
              "-D_LARGEFILE_SOURCE", "-DHAVE_BSWAP16", "-DHAVE_BSWAP32", "-DCPU_IS_BIG_ENDIAN=0",
              "-DCPU_IS_LITTLE_ENDIAN=1", "-DWORDS_BIGENDIAN=0",
              "-DFLAC__SYS_DARWIN" if mac else "-DFLAC__SYS_LINUX",
              "-DHAVE_CXX11", "-DHAVE_MEMMOVE", "-DXML_CONTEXT_BYTES=1024", "-DXML_DTD", "-DXML_GE=1",
              "-DXML_NS", "-DBYTEORDER=1234", "-DHAVE_FCNTL_H", "-DHAVE_MMAP", "-DHAVE_SYS_STAT_H",
              "-DHAVE_SYS_TYPES_H", "-DHAVE_UNISTD_H", "-DHAVE_DLFCN_H", "-DXML_DEV_URANDOM",
              '-DPACKAGE="expat"', '-DPACKAGE_BUGREPORT=""', '-DPACKAGE_NAME="expat"',
              '-DPACKAGE_STRING="expat"', '-DPACKAGE_TARNAME="expat"', '-DPACKAGE_URL=""',
              '-DPACKAGE_VERSION="2"', "-DSTDC_HEADERS", '-DVERSION="2"'] \
             + (["-DHAVE_ARC4RANDOM", "-DHAVE_ARC4RANDOM_BUF"] if mac else ["-DHAVE_GETENTROPY"])

    srcs = []  # (file, is_cxx)
    def add(patterns, cxx=False, skip=()):
        for pat in patterns:
            for f in sorted(glob.glob(p(pat))):
                if os.path.basename(f) not in skip:
                    srcs.append((f, cxx))
    add(["src/tools/chdman.cpp"], True)
    add(["src/lib/util/*.cpp"], True, skip=("disasmintf.cpp", "nanosvg.cpp"))
    osd = ["osdcore.cpp", "strconv.cpp", "osdsync.cpp",
           "modules/lib/osdlib_macosx.cpp" if mac else "modules/lib/osdlib_unix.cpp",
           "modules/file/posixdir.cpp", "modules/file/posixfile.cpp",
           "modules/file/posixptty.cpp", "modules/file/posixsocket.cpp"]
    add([f"src/osd/{f}" for f in osd], True)
    add([f"3rdparty/zlib/{f}.c" for f in "adler32 compress crc32 deflate inffast inflate infback inftrees trees uncompr zutil".split()])
    add(["3rdparty/zstd/lib/common/*.c", "3rdparty/zstd/lib/compress/*.c",
         "3rdparty/zstd/lib/decompress/huf_decompress.c", "3rdparty/zstd/lib/decompress/zstd_ddict.c",
         "3rdparty/zstd/lib/decompress/zstd_decompress_block.c", "3rdparty/zstd/lib/decompress/zstd_decompress.c"])
    # libFLAC: the generic files; the SIMD ones only where the CPU has them.
    flac = "bitmath bitreader bitwriter cpu crc fixed float format lpc md5 memory stream_decoder stream_encoder stream_encoder_framing window".split()
    add([f"3rdparty/flac/src/libFLAC/{f}.c" for f in flac])
    # The SIMD files (the encoder calls them when the CPU has the feature).
    simd = {"sse2": "-msse2", "ssse3": "-mssse3", "sse41": "-msse4.1", "sse42": "-msse4.2",
            "avx2": "-mavx2", "fma": "-mavx2 -mfma"}
    extra_flags = {}
    if machine in ("x86_64", "amd64"):
        for f in ("fixed_intrin_sse2", "fixed_intrin_ssse3", "fixed_intrin_sse42", "fixed_intrin_avx2",
                  "lpc_intrin_sse2", "lpc_intrin_sse41", "lpc_intrin_avx2", "lpc_intrin_fma",
                  "stream_encoder_intrin_sse2", "stream_encoder_intrin_ssse3", "stream_encoder_intrin_avx2"):
            add([f"3rdparty/flac/src/libFLAC/{f}.c"])
            extra_flags[p(f"3rdparty/flac/src/libFLAC/{f}.c")] = simd[f.rsplit("_", 1)[1]].split()
    elif machine in ("arm64", "aarch64"):
        add(["3rdparty/flac/src/libFLAC/lpc_intrin_neon.c"])
    add(["3rdparty/utf8proc/utf8proc.c"])
    rnd = "random_arc4random random_arc4random_buf" if mac else "random_getentropy random_dev_urandom"
    add([f"3rdparty/expat/lib/{f}.c" for f in ("xmlparse xmlrole xmltok " + rnd).split()])
    lz = "7zAlloc 7zArcIn 7zBuf 7zBuf2 7zCrc 7zCrcOpt 7zDec 7zFile 7zStream Aes AesOpt Alloc Bcj2 Bra Bra86 BraIA64 CpuArch Delta LzFind LzFindOpt Lzma2Dec LzmaDec LzmaEnc Ppmd7 Ppmd7Dec Sha256 Sha256Opt Sort".split()
    add([f"3rdparty/lzma/C/{f}.c" for f in lz])

    work = tempfile.mkdtemp(prefix="chdman-build-")
    ver = os.path.join(work, "version.cpp")
    open(ver, "w").write(f'extern const char bare_build_version[];\nextern const char build_version[];\n'
                         f'const char bare_build_version[] = "{a.version}";\nconst char build_version[] = "{a.version}";\n')
    srcs.append((ver, True))

    def compile(item):
        f, cxx = item
        o = os.path.join(work, str(abs(hash(f))) + ".o")
        cmd = ([a.cxx] + cxxflags if cxx else [a.cc] + cflags) + common + inc + extra_flags.get(f, []) + ["-c", f, "-o", o]
        r = subprocess.run(cmd, capture_output=True, text=True)
        return f, o, r
    objs, bad = [], []
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 4) as ex:
        for f, o, r in ex.map(compile, srcs):
            if r.returncode:
                bad.append((f, r.stderr[-1500:]))
            else:
                objs.append(o)
    for f, err in bad:
        print("FAILED", f, "\n", err, file=sys.stderr)
    if bad:
        sys.exit(1)
    link = [a.cxx] + arch + objs + ["-o", a.out] + (["-framework", "CoreFoundation", "-framework", "Foundation", "-framework", "ApplicationServices", "-framework", "CoreServices"] if mac else ["-lpthread", "-ldl", "-static-libstdc++", "-static-libgcc"])
    r = subprocess.run(link)
    if r.returncode and not mac:
        # No static libstdc++ here: link it dynamically (fine to test with,
        # not to ship: the release build is made where `libstdc++.a` exists).
        print("warning: linking libstdc++ dynamically", file=sys.stderr)
        subprocess.check_call([x for x in link if x not in ("-static-libstdc++", "-static-libgcc")])
    elif r.returncode:
        sys.exit(r.returncode)
    subprocess.check_call(["strip", "-x" if mac else "-s", a.out])
    print("built", a.out, os.path.getsize(a.out), "bytes")

main()
