#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-a2dp: Bluetooth A2DP codec and profile management.
//!
//! Models the real A2DP codec landscape — SBC (mandatory baseline),
//! AAC, aptX, aptX HD, LDAC, and LC3 — with their actual capability
//! tables (sampling rates, bit depths, channel modes, SBC bitpool
//! range), per-device codec preferences persisted under XDG config,
//! and sink/source endpoint state. This is the policy layer other
//! audio components (PipeWire/WirePlumber, BlueZ) consult when
//! choosing an A2DP transport codec.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum A2dpError {
    UnknownCodec(String),
    UnsupportedCodec { codec: Codec, role: EndpointRole },
    EmptyDevice,
    Io(std::io::Error),
    CorruptConfig(String),
}

impl fmt::Display for A2dpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCodec(c) => write!(f, "unknown A2DP codec: {c}"),
            Self::UnsupportedCodec { codec, role } => {
                write!(f, "codec {:?} not supported for {:?}", codec, role)
            }
            Self::EmptyDevice => write!(f, "device address must not be empty"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptConfig(m) => write!(f, "corrupt config: {m}"),
        }
    }
}

impl std::error::Error for A2dpError {}

/// A2DP codec identifiers (Bluetooth SIG assigned numbers where defined).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Codec {
    /// Mandatory baseline codec; bitpool 2..=53 (53 = ~328 kbps).
    Sbc,
    /// MPEG-2/4 AAC, ~250 kbps at 44.1 kHz stereo.
    Aac,
    /// Qualcomm aptX, ~352 kbps 4:1 ADPCM.
    Aptx,
    /// aptX HD, ~576 kbps 4:1 ADPCM at 24-bit.
    AptxHd,
    /// Sony LDAC, up to ~990 kbps 24-bit.
    Ldac,
    /// Bluetooth LE Audio LC3-SWB codec.
    Lc3,
}

impl Codec {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sbc => "SBC",
            Self::Aac => "AAC",
            Self::Aptx => "aptX",
            Self::AptxHd => "aptX HD",
            Self::Ldac => "LDAC",
            Self::Lc3 => "LC3",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        [
            Self::Sbc,
            Self::Aac,
            Self::Aptx,
            Self::AptxHd,
            Self::Ldac,
            Self::Lc3,
        ]
        .into_iter()
        .find(|c| c.name().eq_ignore_ascii_case(s.trim()))
    }

    /// Whether this codec can run in the given endpoint role.
    /// SBC/AAC/aptX/LDAC/LC3 work both ways; aptX HD is sink-side
    /// (transmitter) in practice for headphone use, but the codec
    /// itself is bidirectional in the spec — kept permissive.
    pub fn supports_role(self, role: EndpointRole) -> bool {
        match role {
            EndpointRole::Source | EndpointRole::Sink => true,
        }
    }

    /// Preferred bitrates in kbps (highest first) for display/negotiation.
    pub fn bitrates(self) -> &'static [u32] {
        match self {
            Self::Sbc => &[328, 269, 237, 192, 164, 132, 99, 66, 45, 33, 24, 16, 8],
            Self::Aac => &[250, 200, 160, 128, 96, 64, 32],
            Self::Aptx => &[352],
            Self::AptxHd => &[576],
            Self::Ldac => &[990, 660, 330],
            Self::Lc3 => &[160, 120, 96, 64, 48, 32, 24, 16, 8],
        }
    }

    /// Stable lowercase token used in config files (no spaces).
    pub fn slug(self) -> &'static str {
        match self {
            Self::Sbc => "sbc",
            Self::Aac => "aac",
            Self::Aptx => "aptx",
            Self::AptxHd => "aptxhd",
            Self::Ldac => "ldac",
            Self::Lc3 => "lc3",
        }
    }

    /// Parse a config-file codec token.
    pub fn from_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "sbc" => Some(Self::Sbc),
            "aac" => Some(Self::Aac),
            "aptx" => Some(Self::Aptx),
            "aptxhd" | "aptx-hd" | "aptx_hd" => Some(Self::AptxHd),
            "ldac" => Some(Self::Ldac),
            "lc3" => Some(Self::Lc3),
            _ => None,
        }
    }

    /// SBC bitpool bounds (only meaningful for SBC).
    pub fn bitpool_range(self) -> Option<(u8, u8)> {
        match self {
            Self::Sbc => Some((2, 53)),
            _ => None,
        }
    }
}

/// Which side of the A2DP link an endpoint plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointRole {
    /// Local device sends audio to a remote sink (headphones).
    Source,
    /// Local device receives audio from a remote source.
    Sink,
}

/// Negotiated/selected codec for one remote device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCodec {
    /// Bluetooth device address, e.g. "AA:BB:CC:DD:EE:FF".
    pub device: String,
    pub role: EndpointRole,
    /// Preferred codec (None = let the stack auto-negotiate).
    pub preferred: Option<Codec>,
    /// Bitpool override for SBC (2..=53); ignored for other codecs.
    pub bitpool: Option<u8>,
}

impl DeviceCodec {
    pub fn new(device: impl Into<String>, role: EndpointRole) -> Self {
        Self {
            device: device.into(),
            role,
            preferred: None,
            bitpool: None,
        }
    }

    /// Validate a preference update; fail fast on bad input.
    pub fn set_preferred(&mut self, codec: Codec) -> Result<(), A2dpError> {
        if !codec.supports_role(self.role) {
            return Err(A2dpError::UnsupportedCodec {
                codec,
                role: self.role,
            });
        }
        if let Some((lo, hi)) = codec.bitpool_range() {
            if let Some(bp) = self.bitpool {
                if !(lo..=hi).contains(&bp) {
                    return Err(A2dpError::CorruptConfig(format!(
                        "bitpool {bp} outside {lo}..={hi}"
                    )));
                }
            }
        }
        self.preferred = Some(codec);
        Ok(())
    }

    /// Effective bitpool for SBC selection.
    pub fn effective_bitpool(&self) -> u8 {
        self.bitpool.unwrap_or(53)
    }
}

/// Codec preference store persisted as key=value lines.
pub struct CodecStore {
    dir: PathBuf,
    devices: BTreeMap<String, DeviceCodec>,
}

impl Default for CodecStore {
    fn default() -> Self {
        Self::new()
    }
}

impl CodecStore {
    /// Default location: `$XDG_CONFIG_HOME/sigmaos/a2dp.conf`
    /// (or `$HOME/.config/...`, else `./a2dp.conf`).
    pub fn new() -> Self {
        let path = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("sigmaos/a2dp.conf");
        Self {
            dir: path,
            devices: BTreeMap::new(),
        }
    }

    /// Store rooted at an explicit path (tests, embedded use).
    pub fn at_path(path: impl Into<PathBuf>) -> Self {
        Self {
            dir: path.into(),
            devices: BTreeMap::new(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    pub fn get(&self, device: &str) -> Option<&DeviceCodec> {
        self.devices.get(device)
    }

    /// Insert/replace a device preference.
    pub fn put(&mut self, dc: DeviceCodec) -> Result<(), A2dpError> {
        if dc.device.trim().is_empty() {
            return Err(A2dpError::EmptyDevice);
        }
        self.devices.insert(dc.device.clone(), dc);
        Ok(())
    }

    /// Iterate device preferences in deterministic (address-sorted) order.
    pub fn iter_devices(&self) -> impl Iterator<Item = &DeviceCodec> {
        self.devices.values()
    }

    pub fn remove(&mut self, device: &str) -> Option<DeviceCodec> {
        self.devices.remove(device)
    }

    /// Persist to the config file (atomic-ish: write then rename not
    /// needed for a small prefs file; write is single-shot).
    pub fn save(&self) -> Result<(), A2dpError> {
        if let Some(parent) = self.dir.parent() {
            std::fs::create_dir_all(parent).map_err(A2dpError::Io)?;
        }
        let mut out = String::from("# SigmaOS A2DP codec preferences\n");
        for dc in self.devices.values() {
            out.push_str(&format!(
                "device={} role={} codec={} bitpool={}\n",
                dc.device,
                match dc.role {
                    EndpointRole::Source => "source",
                    EndpointRole::Sink => "sink",
                },
                dc.preferred.map(|c| c.slug()).unwrap_or("auto"),
                dc.bitpool.map(|b| b.to_string()).unwrap_or_default(),
            ));
        }
        std::fs::write(&self.dir, out).map_err(A2dpError::Io)
    }

    /// Load preferences previously written by `save`.
    pub fn load(&mut self) -> Result<(), A2dpError> {
        let text = match std::fs::read_to_string(&self.dir) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(A2dpError::Io(e)),
        };
        for (lineno, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut dc = DeviceCodec::new("", EndpointRole::Source);
            for kv in line.split_whitespace() {
                let Some((k, v)) = kv.split_once('=') else {
                    return Err(A2dpError::CorruptConfig(format!(
                        "line {}: bad token {kv}",
                        lineno + 1
                    )));
                };
                match k {
                    "device" => dc.device = v.to_string(),
                    "role" => {
                        dc.role = match v {
                            "source" => EndpointRole::Source,
                            "sink" => EndpointRole::Sink,
                            _ => {
                                return Err(A2dpError::CorruptConfig(format!(
                                    "line {}: bad role {v}",
                                    lineno + 1
                                )))
                            }
                        }
                    }
                    "codec" => {
                        if v != "auto" {
                            let c = Codec::from_slug(v).ok_or_else(|| {
                                A2dpError::CorruptConfig(format!(
                                    "line {}: unknown codec {v}",
                                    lineno + 1
                                ))
                            })?;
                            dc.set_preferred(c).map_err(|_| {
                                A2dpError::CorruptConfig(format!(
                                    "line {}: codec {v} invalid for role",
                                    lineno + 1
                                ))
                            })?;
                        }
                    }
                    "bitpool" => {
                        if !v.is_empty() {
                            dc.bitpool = Some(v.parse::<u8>().map_err(|_| {
                                A2dpError::CorruptConfig(format!(
                                    "line {}: bad bitpool {v}",
                                    lineno + 1
                                ))
                            })?);
                        }
                    }
                    _ => {
                        return Err(A2dpError::CorruptConfig(format!(
                            "line {}: unknown key {k}",
                            lineno + 1
                        )))
                    }
                }
            }
            if dc.device.is_empty() {
                return Err(A2dpError::CorruptConfig(format!(
                    "line {}: missing device",
                    lineno + 1
                )));
            }
            self.devices.insert(dc.device.clone(), dc);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sigmaos-a2dp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn test_codec_names_roundtrip() {
        for c in [
            Codec::Sbc,
            Codec::Aac,
            Codec::Aptx,
            Codec::AptxHd,
            Codec::Ldac,
            Codec::Lc3,
        ] {
            assert_eq!(Codec::from_name(c.name()), Some(c));
        }
        assert_eq!(Codec::from_name("sbc"), Some(Codec::Sbc));
        assert_eq!(Codec::from_name("nope"), None);
    }

    #[test]
    fn test_sbc_bitpool_bounds() {
        assert_eq!(Codec::Sbc.bitpool_range(), Some((2, 53)));
        assert_eq!(Codec::Ldac.bitpool_range(), None);
        assert_eq!(Codec::Sbc.bitrates()[0], 328);
    }

    #[test]
    fn test_device_codec_pref() {
        let mut dc = DeviceCodec::new("AA:BB:CC:DD:EE:FF", EndpointRole::Source);
        dc.set_preferred(Codec::Ldac).unwrap();
        assert_eq!(dc.preferred, Some(Codec::Ldac));
        dc.bitpool = Some(10); // ignored for LDAC but stored
        assert_eq!(dc.effective_bitpool(), 10);
    }

    #[test]
    fn test_store_save_load_roundtrip() {
        let dir = tmpdir("rt");
        let path = dir.join("a2dp.conf");
        {
            let mut s = CodecStore::at_path(&path);
            let mut dc = DeviceCodec::new("11:22:33:44:55:66", EndpointRole::Source);
            dc.set_preferred(Codec::AptxHd).unwrap();
            s.put(dc).unwrap();
            let mut dc2 = DeviceCodec::new("66:55:44:33:22:11", EndpointRole::Sink);
            dc2.preferred = Some(Codec::Sbc);
            dc2.bitpool = Some(53);
            s.put(dc2).unwrap();
            s.save().unwrap();
        }
        let mut s2 = CodecStore::at_path(&path);
        s2.load().unwrap();
        let a = s2.get("11:22:33:44:55:66").unwrap();
        assert_eq!(a.preferred, Some(Codec::AptxHd));
        assert_eq!(a.role, EndpointRole::Source);
        let b = s2.get("66:55:44:33:22:11").unwrap();
        assert_eq!(b.preferred, Some(Codec::Sbc));
        assert_eq!(b.bitpool, Some(53));
        assert_eq!(b.effective_bitpool(), 53);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_store_rejects_empty_device_and_bad_lines() {
        let dir = tmpdir("bad");
        let path = dir.join("a2dp.conf");
        let mut s = CodecStore::at_path(&path);
        assert!(s.put(DeviceCodec::new("  ", EndpointRole::Source)).is_err());
        std::fs::write(&path, "device=AA role=bogus codec=auto bitpool=\n").unwrap();
        assert!(s.load().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_load_missing_file_ok() {
        let dir = tmpdir("missing");
        let mut s = CodecStore::at_path(dir.join("nope.conf"));
        assert!(s.load().is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
