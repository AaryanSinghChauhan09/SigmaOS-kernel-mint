#![forbid(unsafe_code)]

//! sigmaos-kernel-mint — Linux Mint kernel profile CLI.
//!
//! Commands:
//!   params <root> [--rw] [--extra K=V]...   print kernel cmdline (ro default)
//!   plan <root> [--rw] [--extra K=V]...     print install plan
//!   modules                                print INITRAMFS_MODULES
//!   conf                                   print /etc/initramfs-tools/modules
//!   packages                               print package list
//!   meta                                   print profile metadata
//!   demo                                   full plan for a sample root
//!
//! With no arguments, prints the SigmaOS identity banner and usage.

use sigmaos_kernel_mint_lib::profile::{self, InstallStep, KernelParams};
use std::process::ExitCode;

const BANNER: &str = "SigmaOS-kernel-mint — Linux Mint kernel meta-component";
const USAGE: &str = "usage: sigmaos-kernel-mint <command> [args]\n\
commands:\n\
  params <root> [--rw] [--extra K=V]...   print kernel cmdline (ro default)\n\
  plan <root> [--rw] [--extra K=V]...     print install plan\n\
  modules                                print initramfs module list\n\
  conf                                   print /etc/initramfs-tools/modules\n\
  packages                               print apt package list\n\
  meta                                   print profile metadata\n\
  demo                                   full plan for a sample root\n\
  -h|--help                              show this help\n\
  -V|--version                           print version";

fn parse_args(args: &[String]) -> Result<(String, bool, Vec<String>), String> {
    let root = args.first().ok_or("missing root device spec")?.clone();
    let mut rw = false; // Mint defaults to ro
    let mut extra = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--rw" => rw = true,
            "--ro" => rw = false,
            "--extra" => {
                let v = args.get(i + 1).ok_or("--extra needs K=V")?;
                extra.push(v.clone());
                i += 1;
            }
            other => return Err(format!("unknown arg: {other}")),
        }
        i += 1;
    }
    Ok((root, rw, extra))
}

fn params_from(args: &[String]) -> Result<KernelParams, String> {
    let (root, rw, extra) = parse_args(args)?;
    profile::kernel_params(&root, rw, extra).map_err(|e| e.to_string())
}

fn modules_vec() -> Vec<String> {
    profile::INITRAMFS_MODULES
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn print_plan(p: &KernelParams) {
    for step in profile::install_plan(p, &modules_vec()) {
        match step {
            InstallStep::AptInstall { packages } => {
                println!("{}", profile::render_apt_step(&packages));
            }
            InstallStep::WriteInitramfsModules { .. } => {
                println!("# write /etc/initramfs-tools/modules:");
                print!("{}", profile::render_initramfs_modules(&modules_vec()));
            }
            InstallStep::UpdateInitramfs => println!("update-initramfs -u -k all"),
            InstallStep::UpdateGrub => println!("update-grub"),
            InstallStep::BootloaderEntry { cmdline } => {
                println!("# bootloader entry cmdline: {cmdline}");
            }
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Ok(format!("{BANNER}\n{USAGE}"));
    };
    let rest = &args[1..];
    match cmd {
        "-h" | "--help" => Ok(format!("{BANNER}\n{USAGE}")),
        "-V" | "--version" => Ok(format!("sigmaos-kernel-mint {}", env!("CARGO_PKG_VERSION"))),
        "params" => Ok(params_from(rest)?.cmdline()),
        "plan" => {
            let p = params_from(rest)?;
            print_plan(&p);
            Ok(String::new())
        }
        "modules" => Ok(profile::INITRAMFS_MODULES.join(" ")),
        "conf" => Ok(profile::render_initramfs_modules(&modules_vec())),
        "packages" => Ok(profile::MINT_KERNEL_PACKAGES.join(" ")),
        "meta" => Ok(format!(
            "suite=mint\nkernel-release={}\ninit={}\ndisplay={}\npackage=linux-image-generic",
            profile::KERNEL_RELEASE,
            profile::INIT_SYSTEM,
            profile::DISPLAY_SERVER
        )),
        "demo" => {
            let p = profile::kernel_params(
                "UUID=1234-ABCD",
                false,
                vec!["quiet".into(), "splash".into()],
            )
            .map_err(|e| e.to_string())?;
            let mut out = format!("cmdline: {}\n\n", p.cmdline());
            print_plan(&p);
            out.push_str("\n# (plan printed above)");
            Ok(out)
        }
        other => Err(format!("unknown command: {other}\n{USAGE}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
