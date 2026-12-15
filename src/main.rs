#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-a2dp — manage A2DP codec preferences per Bluetooth device.
//!
//! Commands:
//!   list                          show configured devices
//!   codecs                        list supported codecs
//!   set <device> <role> <codec> [bitpool]
//!   clear <device>
//!   show <device>
//!
//! Config: $XDG_CONFIG_HOME/sigmaos/a2dp.conf (or --config PATH).

use std::process::ExitCode;

use a2dp::{Codec, CodecStore, DeviceCodec, EndpointRole};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-a2dp: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-a2dp [--config PATH] <command>\n\
         \n\
         commands:\n\
         \x20 list\n\
         \x20 codecs\n\
         \x20 set <device> <source|sink> <codec|auto> [bitpool]\n\
         \x20 clear <device>\n\
         \x20 show <device>";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let mut store = CodecStore::new();
    if let Some(pos) = args.iter().position(|a| a == "--config") {
        match args.get(pos + 1) {
            Some(p) => store = CodecStore::at_path(p),
            None => return fail("--config requires a path"),
        }
        args.drain(pos..=pos + 1);
    }
    if let Err(e) = store.load() {
        return fail(format!("cannot load {}: {e}", store.path().display()));
    }
    let Some(cmd) = args.first().map(String::as_str) else {
        usage()
    };
    let rest = &args[1..];

    match cmd {
        "codecs" => {
            for c in [
                Codec::Sbc,
                Codec::Aac,
                Codec::Aptx,
                Codec::AptxHd,
                Codec::Ldac,
                Codec::Lc3,
            ] {
                println!("{}", c.name());
            }
            ExitCode::SUCCESS
        }
        "list" => {
            // CodecStore keeps devices private; expose via save+parse? Use
            // a dedicated iterator instead.
            for dc in store.iter_devices() {
                println!(
                    "{}\t{:?}\t{}",
                    dc.device,
                    dc.role,
                    dc.preferred.map(|c| c.name()).unwrap_or("auto")
                );
            }
            ExitCode::SUCCESS
        }
        "show" => {
            let Some(dev) = rest.first() else { usage() };
            match store.get(dev) {
                Some(dc) => {
                    println!("device: {}", dc.device);
                    println!("role: {:?}", dc.role);
                    println!(
                        "codec: {}",
                        dc.preferred.map(|c| c.name()).unwrap_or("auto")
                    );
                    println!("bitpool: {}", dc.effective_bitpool());
                    ExitCode::SUCCESS
                }
                None => fail(format!("no preferences for {dev}")),
            }
        }
        "set" => {
            let (Some(dev), Some(role_s), Some(codec_s)) = (rest.first(), rest.get(1), rest.get(2))
            else {
                usage()
            };
            let role = match role_s.as_str() {
                "source" => EndpointRole::Source,
                "sink" => EndpointRole::Sink,
                _ => return fail(format!("bad role {role_s}")),
            };
            let mut dc = DeviceCodec::new(dev.clone(), role);
            if codec_s != "auto" {
                let Some(c) = Codec::from_name(codec_s) else {
                    return fail(format!("unknown codec {codec_s}"));
                };
                if let Err(e) = dc.set_preferred(c) {
                    return fail(e);
                }
            }
            if let Some(bp) = rest.get(3) {
                match bp.parse::<u8>() {
                    Ok(v) => dc.bitpool = Some(v),
                    Err(_) => return fail(format!("bad bitpool {bp}")),
                }
            }
            if let Err(e) = store.put(dc) {
                return fail(e);
            }
            if let Err(e) = store.save() {
                return fail(format!("cannot save: {e}"));
            }
            ExitCode::SUCCESS
        }
        "clear" => {
            let Some(dev) = rest.first() else { usage() };
            store.remove(dev);
            if let Err(e) = store.save() {
                return fail(format!("cannot save: {e}"));
            }
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
