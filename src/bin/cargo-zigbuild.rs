use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

use cargo_zigbuild::{Build, Check, Clippy, Doc, Install, Run, Rustc, Test, Zig};
use clap::Parser;

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Parser)]
#[command(
    version,
    name = "cargo-zigbuild",
    display_order = 1,
    styles = cargo_options::styles(),
)]
pub enum Opt {
    #[command(name = "zigbuild", aliases = &["build", "b"] )]
    Build(BuildArgs),
    #[command(name = "clippy")]
    Clippy(Clippy),
    #[command(name = "check", aliases = &["c"])]
    Check(Check),
    #[command(name = "doc")]
    Doc(Doc),
    #[command(name = "install")]
    Install(Install),
    #[command(name = "rustc")]
    Rustc(Rustc),
    #[command(name = "run", alias = "r")]
    Run(Run),
    #[command(name = "test", alias = "t")]
    Test(Test),
    #[command(subcommand)]
    Zig(Zig),
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

/// Compile a local package and all of its dependencies using zig as the linker
#[derive(Debug, clap::Args)]
#[command(
    after_help = "Run `cargo help build` for more detailed information.",
    display_order = 1
)]
pub struct BuildArgs {
    #[command(flatten)]
    build: Build,

    /// List rule-based Rust-to-Zig target translations (not validated against `zig targets`)
    #[arg(long, exclusive = true)]
    list_target_mappings: bool,
}

fn cargo_global_arg_width(arg: &str) -> Option<usize> {
    let short_flags = arg
        .strip_prefix('-')
        .is_some_and(|flags| !flags.is_empty() && flags.chars().all(|c| matches!(c, 'q' | 'v')));
    let attached_value = arg.starts_with("--color=") || arg.starts_with("--config=");
    let attached_unstable = arg
        .strip_prefix("-Z")
        .is_some_and(|value| !value.is_empty());

    if matches!(arg, "--color" | "--config" | "-Z") {
        Some(2)
    } else if matches!(
        arg,
        "--quiet" | "--verbose" | "--locked" | "--offline" | "--frozen"
    ) || short_flags
        || attached_value
        || attached_unstable
    {
        Some(1)
    } else {
        None
    }
}

/// Direct `cargo-zigbuild +toolchain build` invocations do not pass through
/// rustup's `cargo +toolchain` proxy. Extract the selector so the build still
/// uses zigbuild's linker setup rather than the external Cargo fallback.
fn take_rustup_toolchain(args: &mut Vec<OsString>) -> Option<OsString> {
    let toolchain = args.get(1)?.to_str()?.strip_prefix('+')?;
    if toolchain.is_empty() {
        return None;
    }
    let toolchain = OsString::from(toolchain);
    args.remove(1);
    Some(toolchain)
}

/// Cargo accepts global options on either side of its subcommand, while the
/// command-specific parsers used here accept them after the subcommand.
/// Normalize the former form into the latter before handing argv to clap.
fn normalize_global_cargo_args<I>(args: I) -> Vec<OsString>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter().collect::<Vec<_>>();
    let mut index = 1;

    while let Some(arg) = args.get(index).and_then(|arg| arg.to_str()) {
        if let Some(width) = cargo_global_arg_width(arg) {
            index += width;
            continue;
        }
        if arg.starts_with('-') || index == 1 || arg == "zig" {
            return args;
        }

        let global_args = args.drain(1..index).collect::<Vec<_>>();
        args.splice(2..2, global_args);
        return args;
    }

    args
}

fn write_target_mappings(
    writer: &mut impl Write,
    zig_version: &semver::Version,
    mappings: &[(String, String)],
) -> io::Result<()> {
    let result = (|| {
        writeln!(writer, "Rust target\tZig target (Zig {zig_version})")?;
        for (rust_target, zig_target) in mappings {
            writeln!(writer, "{rust_target}\t{zig_target}")?;
        }
        writer.flush()
    })();
    match result {
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn main() -> anyhow::Result<()> {
    let mut args = env::args();
    let program_path = PathBuf::from(args.next().expect("no program path"));
    let program_name = program_path.file_stem().expect("no program name");
    if program_name.eq_ignore_ascii_case("ar") {
        let zig = Zig::Ar {
            args: args.collect(),
        };
        zig.execute()?;
    } else if program_name.eq_ignore_ascii_case("lib") {
        let zig = Zig::Lib {
            args: args.collect(),
        };
        zig.execute()?;
    } else if program_name.to_string_lossy().ends_with("dlltool") {
        let zig = Zig::Dlltool {
            args: args.collect(),
        };
        zig.execute()?;
    } else if program_name.eq_ignore_ascii_case("install_name_tool") {
        cargo_zigbuild::macos::install_name_tool::execute(args)?;
    } else {
        let mut argv = env::args_os().collect::<Vec<_>>();
        if let Some(toolchain) = take_rustup_toolchain(&mut argv) {
            // Executed before spawning any threads; set the toolchain for
            // rustc_version probes and all child Cargo/rustc commands.
            unsafe { env::set_var("RUSTUP_TOOLCHAIN", toolchain) };
        }
        let opt = Opt::parse_from(normalize_global_cargo_args(argv));
        match opt {
            Opt::Build(mut args) => {
                if args.list_target_mappings {
                    let (version, mappings) = Zig::target_mappings()?;
                    write_target_mappings(&mut io::stdout().lock(), &version, &mappings)?;
                } else {
                    args.build.enable_zig_ar = true;
                    args.build.execute()?;
                }
            }
            Opt::Clippy(mut clippy) => {
                clippy.enable_zig_ar = true;
                clippy.execute()?
            }
            Opt::Check(mut check) => {
                check.enable_zig_ar = true;
                check.execute()?
            }
            Opt::Doc(mut doc) => {
                doc.enable_zig_ar = true;
                doc.execute()?
            }
            Opt::Install(mut install) => {
                install.enable_zig_ar = true;
                install.execute()?
            }

            Opt::Rustc(mut rustc) => {
                rustc.enable_zig_ar = true;
                rustc.execute()?
            }
            Opt::Run(mut run) => {
                run.enable_zig_ar = true;
                run.execute()?
            }
            Opt::Test(mut test) => {
                test.enable_zig_ar = true;
                test.execute()?
            }
            Opt::Zig(zig) => zig.execute()?,
            Opt::External(args) => {
                let mut child = Command::new(env::var_os("CARGO").unwrap_or("cargo".into()))
                    .args(args)
                    .env_remove("CARGO")
                    .spawn()?;
                let status = child.wait().expect("Failed to wait on cargo process");
                if !status.success() {
                    std::process::exit(status.code().unwrap_or(1));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(|value| OsString::from(*value)).collect()
    }

    #[test]
    fn normalize_cargo_global_options() {
        let cases: &[(&[&str], &[&str])] = &[
            (
                &["cargo-zigbuild", "--color=auto", "test", "--no-run"],
                &["cargo-zigbuild", "test", "--color=auto", "--no-run"],
            ),
            (
                &[
                    "cargo-zigbuild",
                    "--color",
                    "auto",
                    "--config",
                    "net.offline=true",
                    "-Z",
                    "unstable-options",
                    "-qv",
                    "check",
                ],
                &[
                    "cargo-zigbuild",
                    "check",
                    "--color",
                    "auto",
                    "--config",
                    "net.offline=true",
                    "-Z",
                    "unstable-options",
                    "-qv",
                ],
            ),
            (
                &[
                    "cargo-zigbuild",
                    "--offline",
                    "metadata",
                    "--format-version",
                    "1",
                ],
                &[
                    "cargo-zigbuild",
                    "metadata",
                    "--offline",
                    "--format-version",
                    "1",
                ],
            ),
            (
                &["cargo-zigbuild", "test", "--color=always"],
                &["cargo-zigbuild", "test", "--color=always"],
            ),
            (
                &[
                    "cargo-zigbuild",
                    "--target",
                    "aarch64-unknown-linux-gnu",
                    "build",
                ],
                &[
                    "cargo-zigbuild",
                    "--target",
                    "aarch64-unknown-linux-gnu",
                    "build",
                ],
            ),
            (
                &[
                    "cargo-zigbuild",
                    "--color=auto",
                    "zig",
                    "cc",
                    "--",
                    "hello.c",
                ],
                &[
                    "cargo-zigbuild",
                    "--color=auto",
                    "zig",
                    "cc",
                    "--",
                    "hello.c",
                ],
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(
                normalize_global_cargo_args(args(input)),
                args(expected),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn clap_accepts_list_target_mappings() {
        let parsed = Opt::try_parse_from(["cargo-zigbuild", "zigbuild", "--list-target-mappings"]);
        assert!(matches!(
            parsed,
            Ok(Opt::Build(BuildArgs {
                list_target_mappings: true,
                ..
            }))
        ));
    }

    #[test]
    fn listing_rejects_conflicting_build_flags() {
        for flags in [
            &["--target", "aarch64-unknown-linux-gnu"][..],
            &["--release"][..],
            &["--offline"][..],
        ] {
            let mut argv = args(&["cargo-zigbuild", "zigbuild", "--list-target-mappings"]);
            argv.extend(args(flags));
            let err = Opt::try_parse_from(argv).unwrap_err();
            assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        }
        let normalized = normalize_global_cargo_args(args(&[
            "cargo-zigbuild",
            "--offline",
            "zigbuild",
            "--list-target-mappings",
        ]));
        assert_eq!(
            Opt::try_parse_from(normalized).unwrap_err().kind(),
            clap::error::ErrorKind::ArgumentConflict
        );
    }

    #[test]
    fn listing_accepts_toolchain_selector() {
        let mut argv = args(&[
            "cargo-zigbuild",
            "+stable",
            "zigbuild",
            "--list-target-mappings",
        ]);
        assert_eq!(take_rustup_toolchain(&mut argv), Some("stable".into()));
        assert!(matches!(
            Opt::try_parse_from(normalize_global_cargo_args(argv)),
            Ok(Opt::Build(BuildArgs {
                list_target_mappings: true,
                ..
            }))
        ));
    }

    struct FailingWriter {
        remaining: usize,
        kind: io::ErrorKind,
        flush_fails: bool,
    }

    impl Write for FailingWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.remaining == 0 {
                return Err(self.kind.into());
            }
            let n = self.remaining.min(buf.len());
            self.remaining -= n;
            Ok(n)
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.flush_fails {
                Err(self.kind.into())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn mapping_output_only_ignores_broken_pipe() {
        let version = semver::Version::new(0, 17, 0);
        let mappings = vec![("rust".into(), "zig".into())];
        let header = "Rust target\tZig target (Zig 0.17.0)\n";
        let mut output = Vec::new();
        write_target_mappings(&mut output, &version, &mappings).unwrap();
        assert_eq!(output, format!("{header}rust\tzig\n").as_bytes());

        for (remaining, flush_fails) in [(0, false), (header.len(), false), (usize::MAX, true)] {
            for kind in [io::ErrorKind::BrokenPipe, io::ErrorKind::PermissionDenied] {
                let mut writer = FailingWriter {
                    remaining,
                    kind,
                    flush_fails,
                };
                let result = write_target_mappings(&mut writer, &version, &mappings);
                if kind == io::ErrorKind::BrokenPipe {
                    assert!(result.is_ok());
                } else {
                    assert_eq!(result.unwrap_err().kind(), kind);
                }
            }
        }
    }

    #[test]
    fn direct_rustup_toolchain_is_parsed_as_a_zigbuild_command() {
        for toolchain in ["nightly", "stable", "1.88.0", "nightly-2026-10-01"] {
            let mut argv = args(&[
                "cargo-zigbuild",
                &format!("+{toolchain}"),
                "build",
                "--release",
            ]);
            assert_eq!(
                take_rustup_toolchain(&mut argv),
                Some(OsString::from(toolchain))
            );
            assert!(matches!(Opt::try_parse_from(argv), Ok(Opt::Build(_))));
        }
    }

    #[test]
    fn existing_cargo_plugin_and_external_paths_are_unchanged() {
        let mut plugin_argv = args(&["cargo-zigbuild", "zigbuild", "--release"]);
        assert_eq!(take_rustup_toolchain(&mut plugin_argv), None);
        assert!(matches!(
            Opt::try_parse_from(plugin_argv),
            Ok(Opt::Build(_))
        ));
        let mut external_argv = args(&["cargo-zigbuild", "metadata", "--no-deps"]);
        assert_eq!(take_rustup_toolchain(&mut external_argv), None);
        assert!(matches!(
            Opt::try_parse_from(external_argv),
            Ok(Opt::External(_))
        ));
        let mut plus_only = args(&["cargo-zigbuild", "+", "build"]);
        assert_eq!(take_rustup_toolchain(&mut plus_only), None);
    }

    #[test]
    fn clap_accepts_global_options_before_cargo_subcommand() {
        let normalized = normalize_global_cargo_args(args(&[
            "cargo-zigbuild",
            "--color=auto",
            "--offline",
            "test",
            "--no-run",
        ]));
        assert!(matches!(Opt::try_parse_from(normalized), Ok(Opt::Test(_))));
    }
}
