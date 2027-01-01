# cargo-zigbuild

[![CI](https://github.com/rust-cross/cargo-zigbuild/workflows/CI/badge.svg)](https://github.com/rust-cross/cargo-zigbuild/actions?query=workflow%3ACI)
[![Crates.io](https://img.shields.io/crates/v/cargo-zigbuild.svg)](https://crates.io/crates/cargo-zigbuild)
[![docs.rs](https://docs.rs/cargo-zigbuild/badge.svg)](https://docs.rs/cargo-zigbuild/)
[![PyPI](https://img.shields.io/pypi/v/cargo-zigbuild.svg)](https://pypi.org/project/cargo-zigbuild)
[![Docker Image](https://img.shields.io/docker/pulls/messense/cargo-zigbuild.svg?maxAge=2592000)](https://hub.docker.com/r/messense/cargo-zigbuild/)

> 🚀 Help me to become a full-time open-source developer by [sponsoring me on GitHub](https://github.com/sponsors/messense)

Compile Cargo project with [zig](https://github.com/ziglang/zig) as [linker](https://andrewkelley.me/post/zig-cc-powerful-drop-in-replacement-gcc-clang.html) for
[easier cross compiling](https://actually.fyi/posts/zig-makes-rust-cross-compilation-just-work/).

## Installation

```bash
cargo install --locked cargo-zigbuild
```

You can also install it using pip which will also install [`ziglang`](https://pypi.org/project/ziglang/) automatically:

```bash
pip install cargo-zigbuild
```

We also provide Docker images which has macOS SDK pre-installed in addition to cargo-zigbuild and Rust, for example to build for x86_64 macOS:

- Linux docker image ([ghcr.io](https://github.com/rust-cross/cargo-zigbuild/pkgs/container/cargo-zigbuild), [Docker Hub](https://hub.docker.com/r/messense/cargo-zigbuild)):
```bash
docker run --rm -it -v $(pwd):/io -w /io ghcr.io/rust-cross/cargo-zigbuild \
  cargo zigbuild --release --target x86_64-apple-darwin
```

[![Packaging status](https://repology.org/badge/vertical-allrepos/cargo-zigbuild.svg?columns=4)](https://repology.org/project/cargo-zigbuild/versions)

### Uninstalling and clearing caches

To remove `cargo-zigbuild`, use the same package manager you installed it with:

```bash
cargo uninstall cargo-zigbuild
# Or, for a pip installation:
python -m pip uninstall cargo-zigbuild
```

`cargo-zigbuild` writes generated linker wrappers and support files under a
**versioned cache directory**. You can remove its `cargo-zigbuild` cache tree
after stopping any builds that use it:

| OS | Default cache tree |
|----|--------------------|
| Linux | `${XDG_CACHE_HOME:-$HOME/.cache}/cargo-zigbuild/` |
| macOS | `~/Library/Caches/cargo-zigbuild/` |
| Windows | `%LOCALAPPDATA%\cargo-zigbuild\` |

If `CARGO_ZIGBUILD_CACHE_DIR` was set, the tree is instead
`<CARGO_ZIGBUILD_CACHE_DIR>/cargo-zigbuild/`. In all cases, each installed
version stores its own files beneath `<version>/`. The override specifies a
**parent directory**, not the complete cache path (see `src/zig/locate.rs`).

Other caches belong to the tools used by `cargo-zigbuild`:

- **Zig** maintains a separate global compiler cache. Run `zig env` (or
  `python -m ziglang env` for a pip-installed Zig) and inspect
  `global_cache_dir` to locate it; delete that directory only if no other Zig
  projects need it. To uninstall a pip-installed Zig, use
  `python -m pip uninstall ziglang` if nothing else depends on it.
- **Cargo** stores per-project build artifacts under `target/` (or the
  configured `CARGO_TARGET_DIR`); run `cargo clean` **in each project** to
  remove them. Cargo's registry, Git and toolchain caches are shared with other
  Rust projects, so uninstalling `cargo-zigbuild` does not remove them.

Removing `cargo-zigbuild`'s versioned cache does not uninstall Zig or Rust, and
Zig and Cargo caches do not get deleted automatically when the binary is
uninstalled. See [#492](https://github.com/rust-cross/cargo-zigbuild/issues/492).

## Usage

1. Install [zig](https://ziglang.org/) following the [official documentation](https://ziglang.org/learn/getting-started/#installing-zig),
on macOS, Windows and Linux you can also install zig from PyPI via `pip3 install ziglang`
2. Install Rust target via rustup, for example, `rustup target add aarch64-unknown-linux-gnu`
3. Run `cargo zigbuild`, for example, `cargo zigbuild --target aarch64-unknown-linux-gnu`

To list cargo-zigbuild's rule-based Rust-to-Zig target translations for your
installed Zig version, run:

```console
cargo zigbuild --list-target-mappings
```

This prints two tab-separated columns (Rust target, Zig target) in alphabetical
order, using the same mapping code as a build. It checks your local `rustc`
and Zig versions without building a project. The translated triples are not
validated against `zig targets`; some may not be supported by that Zig version.
The list also does not check whether the compiler, SDK, system libraries, or Rust
target stdlib needed for a particular cross-build are installed. Cargo-zigbuild's
synthetic `universal2-apple-darwin` target is not listed because it is not a rustc
target. The listing cannot be combined with build flags such as `--target`
or `--release`.

ARM Linux builds with Zig 0.10.1 or newer do not modify the Zig installation.
Older Zig versions require a writable installation if the bundled glibc is missing
`arm-features.h`, so that `cargo-zigbuild` can apply its compatibility workaround.

On Unix, if a Zig compiler or tool process is terminated by a signal, its wrapper
prints the signal and exits with `128 + signal` (for example, `139` for `SIGSEGV`).
This diagnostic also appears in Cargo's linker or compiler-probe error output.

### Environment Variables

| Variable | Description |
|----------|-------------|
| `CARGO_ZIGBUILD_PYTHON_PATH` | Python executable path when using Python `ziglang` package (default: `python3`) |
| `CARGO_ZIGBUILD_ZIG_PATH` | Zig executable path (default: `zig`) |
| `CARGO_ZIGBUILD_CACHE_DIR` | Cache directory for zig tools and wrappers |
| `CARGO_ZIGBUILD_RUSTC_VERSION` | Override detected rustc version |
| `CARGO_ZIGBUILD_TARGET` | Resolved zig target triple exported to build scripts, for example `x86_64-linux-gnu.2.36` (also `CARGO_ZIGBUILD_TARGET_<target>`, which is always set; the unsuffixed name only when a single `--target` is given) |
| `SDKROOT` | Path to macOS SDK (auto-detected on macOS) |
| `CMAKE_TOOLCHAIN_FILE` | Path to CMake toolchain file (also `CMAKE_TOOLCHAIN_FILE_<target>`, `TARGET_CMAKE_TOOLCHAIN_FILE`) |
| `BINDGEN_EXTRA_CLANG_ARGS` | Extra clang arguments for bindgen (also `BINDGEN_EXTRA_CLANG_ARGS_<target>`) |
| `PKG_CONFIG_SYSROOT_DIR` | System root for pkg-config (auto-set to `SDKROOT` for Apple targets) |
| `OHOS_NDK_HOME` | Path to OpenHarmony NDK (required for `ohos` targets) |
| `CFLAGS` | Additional C compiler flags |
| `RUSTFLAGS` | Additional Rust compiler flags |

### Select a Rust toolchain

Rustup toolchain selectors work in both forms:

```console
cargo +nightly zigbuild --target x86_64-pc-windows-gnu
cargo-zigbuild +nightly build --target x86_64-pc-windows-gnu
```

When invoking `cargo-zigbuild` directly, the `+toolchain` selector is passed
to Cargo and rustc through `RUSTUP_TOOLCHAIN` while preserving Zig linker
configuration.

### Specify glibc version

By default `--target` for `*-gnu` will have Zig implicitly build for a default version of glibc that varies based on the release of Zig ([v12 to v14 releases default to glibc 2.28](https://github.com/ziglang/zig/blob/0.14.1/lib/std/Target.zig#L473)).

To build for a specific minimum glibc version, add that version as a suffix to the `--target` value. For example, to compile with `--target aarch64-unknown-linux-gnu` for glibc 2.17:

```bash
cargo zigbuild --target aarch64-unknown-linux-gnu.2.17
```

> [!NOTE]
> There are [various caveats](https://github.com/rust-cross/cargo-zigbuild/issues/231#issuecomment-1983434802) with the glibc version targeting feature:
> - If you do not provide a `--target`, Zig is not used and the command effectively runs a regular `cargo build`.
> - If you specify an invalid glibc version, `cargo zigbuild` will not relay the warning emitted from `zig cc` about the fallback version selected.
> - This feature does not necessarily match the behaviour of dynamically linking to a specific version of glibc on the build host.
>   - Version 2.32 can be specified, but runs on a host with only 2.31 available when it should instead abort with an error.
>   - Meanwhile specifying 2.33 will correctly be detected as incompatible when run on a host with glibc 2.31.
> - Certain `RUSTFLAGS` like `-C linker` opt-out of using Zig, while `-L path/to/files` will have Zig ignore `-C target-feature=+crt-static`.
> - `-C target-feature=+crt-static` for statically linking to a glibc version is **not supported** (_upstream `zig cc` lacks support_). Use a `*-musl` target instead if you need a fully static binary.

#### Tip - `cargo zigbuild` cannot find headers (`*.h` files) or libraries that exist

You may need to prepend the following ENV to your `cargo zigbuild` command with the following system paths or similar:
- `CFLAGS='-isystem /usr/include'`
- `RUSTFLAGS='-L /usr/lib64'`

---

`cargo zigbuild` always uses the `zig cc` option `-nostdinc` which excludes standard header locations like `/usr/include`. This is also a default behaviour for Zig whenever it is configured with a `--target`, which additionally opts out of standard system search paths.

This can lead to a common difference between `cargo build` being successful, while `cargo zigbuild` fails without extra configuration:

```console
# Cannot find a header file to build:
fatal error: 'libelf.h' file not found

# Cannot find a shared library to link:
error: unable to find dynamic system library 'elf' using strategy 'no_fallback'. searched paths
```

There is a variety of ways to resolve this, but for system paths like `/usr/include` you must be careful to avoid getting the system glibc headers mixed with the glibc headers Zig provides itself, otherwise this will produce errors like from `CPATH=/usr/include`:

```rust
In file included from /usr/local/lib64/python3.13/site-packages/ziglang/lib/libunwind/src/gcc_personality_v0.c:21:
In file included from /usr/local/lib64/python3.13/site-packages/ziglang/lib/libunwind/include/unwind.h:18:
In file included from /usr/include/stdint.h:26:
In file included from /usr/include/bits/libc-header-start.h:33:
/usr/include/features.h:516:9: warning: '__GLIBC_MINOR__' macro redefined [-Wmacro-redefined]
  516 | #define __GLIBC_MINOR__ 41
      |         ^
<command line>:2:9: note: previous definition is here
    2 | #define __GLIBC_MINOR__ 37
      |
```

When you have installed system packages that added headers to `/usr/include` that your project needs to build, you will want Zig to fallback to `/usr/include` just for those headers while using it's own for glibc. This can be done with `zig cc -isystem /usr/include`, which for `cargo zigbuild` can be configured through the common ENV `CFLAGS='-isystem /usr/include'`.

For the similar issue with shared libraries, if your packages are installing system libraries at `/usr/lib64` you would normally use `LDFLAGS='-L /usr/lib64'`, but `rustc` and `cargo` do not read this ENV but they must be configured with the search path for crates with a `build.rs` that searches for a library to link dynamically/statically. Instead you will need to use `RUSTFLAGS='-L /usr/lib64'`.

#### Tip - Verify minimum GLIBC version required

Provided you have no stripped the symbols from your binary built, on Linux you can run the following script to scan for glibc versioned symbols and find the highest version (the minimum required to run)

1. Create a file **`/usr/local/bin/get-min-glibc`:**

   ```bash
   #!/bin/bash
   
   FILE_NAME=$1
   LANG=C readelf -W --version-info --dyn-syms ${FILE_NAME} \
     | grep 'Name: GLIBC' \
     | sed -re 's/.*GLIBC_(.+) Flags.*/\1/g' \
     | sort -t . -k1,1n -k2,2n \
     | tail -n 1
   ```

2. Make the script command executable:

   ```bash
   chmod +x /usr/local/bin/get-min-glibc
   ```

3. Run the command with the path to your executable / library to check:

   ```console
   $ get-min-glibc target/x86_64-unknown-linux-gnu/release/hello-world
   2.28
   ```

### Specify macOS version

To build for a specific minimum macOS version, set the `MACOSX_DEPLOYMENT_TARGET` environment variable:

```bash
MACOSX_DEPLOYMENT_TARGET=13.0 cargo zigbuild --target aarch64-apple-darwin
```

`rustc` and C/C++ build scripts read this variable directly, and `cargo-zigbuild` also passes the version to `zig cc`.

> [!NOTE]
> Without `MACOSX_DEPLOYMENT_TARGET`, Zig builds for its own default minimum macOS version. This version depends on the Zig release, and it is not the same as the one `rustc` uses. For example, Zig 0.16 defaults to macOS 13.0, while `rustc` defaults to 11.0 for `aarch64-apple-darwin`.

> [!NOTE]
> Unlike glibc versions, macOS versions cannot be specified as a suffix to the `--target` value.

### Specify target CPU

When cross-compiling for a CPU newer than the target's baseline — for example AWS Graviton (ARM Neoverse) instances — specify the target CPU via `RUSTFLAGS`, or you may hit hard-to-diagnose `Illegal instruction` (SIGILL, exit code 132) errors at runtime, or leave performance on the table:

```bash
RUSTFLAGS='-C target-cpu=neoverse-n1' cargo zigbuild --release --target aarch64-unknown-linux-gnu.2.34
```

`cargo zigbuild` picks up `-C target-cpu` and passes a matching `-mcpu` to `zig cc` so that C/C++ dependencies are built for the same CPU.

Since environment variables can't be set in cargo aliases, you can also pass the rustflags via cargo's `--config` option — `cargo zigbuild` honors it the same way:

```bash
cargo zigbuild --release --target x86_64-unknown-linux-gnu \
    --config "target.x86_64-unknown-linux-gnu.rustflags=['-C', 'target-cpu=x86-64-v4']"
```

This makes it possible to scope a `target-cpu` to a specific alias in `.cargo/config.toml` instead of applying it to every build for that target:

```toml
[alias]
build-prod = "zigbuild --release --target x86_64-unknown-linux-gnu --config target.x86_64-unknown-linux-gnu.rustflags=['-C','target-cpu=x86-64-v4']"
```

Conversely, if a binary built for `x86_64-unknown-linux-gnu` dies with `Illegal instruction` on older hardware, check whether your `RUSTFLAGS`/`.cargo/config.toml` sets a `target-cpu` newer than the machines you deploy to.

### macOS universal2 target

`cargo zigbuild` supports a special `universal2-apple-darwin` target for building macOS universal2 binaries/libraries on Rust 1.64.0 and later.

```bash
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
cargo zigbuild --target universal2-apple-darwin
```

> **Note**
>
> Note that Cargo `--message-format` option doesn't work with universal2 target currently.

## Caveats

1. Currently only Linux and macOS targets are supported,
   other target platforms can be added if you can make it work,
   pull requests are welcome.
2. Only current Rust **stable** and **nightly** versions are regularly tested on CI, other versions may not work.
3. When using zig 0.15+ with crates that use [bindgen](https://github.com/rust-lang/rust-bindgen),
   you may need clang 18+ installed for bindgen to work correctly. This is because zig 0.15+
   bundles libc++ 19 headers which require a compatible libclang version.

Known upstream zig [issues](https://github.com/ziglang/zig/labels/zig%20cc):

1. [zig cc: parse `-target` and `-mcpu`/`-march`/`-mtune` flags according to clang](https://github.com/ziglang/zig/issues/4911):
   Some Rust targets aren't recognized by `zig cc`, for example `armv7-unknown-linux-gnueabihf`, workaround by using `-mcpu=generic` and
   explicitly passing target features in [#58](https://github.com/rust-cross/cargo-zigbuild/pull/58)
2. [ability to link against darwin frameworks (such as CoreFoundation) when cross compiling](https://github.com/ziglang/zig/issues/1349):
   Set the `SDKROOT` environment variable to a macOS SDK path to workaround it
3. [zig misses some `compiler_rt` functions](https://github.com/ziglang/zig/issues/1290) that may lead to undefined symbol error for certain
   targets. See also: [zig compiler-rt status](https://github.com/ziglang/zig/blob/master/lib/compiler_rt/README.md).
4. [CPU features are not passed to clang](https://github.com/ziglang/zig/issues/10411)

## License

This work is released under the MIT license. A copy of the license is provided
in the [LICENSE](./LICENSE) file.
