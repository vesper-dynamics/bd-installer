//! Pure typed plans; there is deliberately no block-device target type.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};

pub const DISK_MIB: u64 = 1024;
pub const SECTOR_BYTES: u64 = 512;
pub const MIB: u64 = 1024 * 1024;
pub const VIRTUAL_ID: &str = "knight-synthetic-gpt-1024";
pub const ESP_START_MIB: u64 = 1;
pub const ESP_SIZE_MIB: u64 = 128;
pub const ROOT_START_MIB: u64 = ESP_START_MIB + ESP_SIZE_MIB;
pub const ROOT_SIZE_MIB: u64 = DISK_MIB - ROOT_START_MIB - 1;
pub const TIMEZONES: [&str; 5] = [
    "UTC",
    "America/Regina",
    "America/Toronto",
    "America/Vancouver",
    "Europe/London",
];
pub const KEYMAPS: [&str; 4] = ["us", "uk", "ca", "de"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    FullDisk,
    Sibling,
}
impl Mode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::FullDisk => "Full-disk virtual fixture",
            Self::Sibling => "Sibling installation (preview only)",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub mode: Mode,
    pub destination: PathBuf,
    pub timezone: String,
    pub keymap: String,
    pub username: String,
}
impl Default for Draft {
    fn default() -> Self {
        Self {
            mode: Mode::FullDisk,
            destination: PathBuf::from("/tmp/kl-installer-preview"),
            timezone: "UTC".into(),
            keymap: "us".into(),
            username: "knight".into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Partition {
    pub name: String,
    pub start_mib: u64,
    pub size_mib: u64,
    pub filesystem: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subvolume {
    pub name: String,
    pub mount: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub version: u8,
    pub mode: Mode,
    pub target_id: String,
    pub target_size_mib: u64,
    pub destination: PathBuf,
    pub timezone: String,
    pub keymap: String,
    pub username: String,
    pub partitions: Vec<Partition>,
    pub subvolumes: Vec<Subvolume>,
    pub compression: String,
    pub preserve: Vec<String>,
    pub executable: bool,
}
pub fn valid_destination(path: &Path) -> bool {
    path.parent() == Some(Path::new("/tmp"))
        && path
            .components()
            .all(|c| matches!(c, Component::RootDir | Component::Normal(_)))
        && path.file_name().and_then(|f| f.to_str()).is_some_and(|s| {
            s.starts_with("kl-installer-")
                && s.len() > "kl-installer-".len()
                && s.len() <= 80
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })
        && path
            .as_os_str()
            .as_encoded_bytes()
            .starts_with(b"/tmp/kl-installer-")
}
fn valid_username(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && s != "root"
}
impl Plan {
    pub fn from_draft(d: &Draft) -> Result<Self, String> {
        if !valid_destination(&d.destination) {
            return Err(
                "Choose a NEW /tmp/kl-installer-NAME directory; never a device or existing file."
                    .into(),
            );
        }
        if !TIMEZONES.contains(&d.timezone.as_str()) {
            return Err("Choose one of the supported fixture time zones.".into());
        }
        if !KEYMAPS.contains(&d.keymap.as_str()) {
            return Err("Choose one of the supported fixture keymaps.".into());
        }
        if !valid_username(&d.username) {
            return Err("Username must be 1–32 lowercase ASCII characters, digits, _ or -, and cannot be root.".into());
        }
        let full = d.mode == Mode::FullDisk;
        let (partitions, subvolumes, preserve) = if full {
            (
                vec![
                    Partition {
                        name: "Knight EFI".into(),
                        start_mib: ESP_START_MIB,
                        size_mib: ESP_SIZE_MIB,
                        filesystem: "FAT32".into(),
                    },
                    Partition {
                        name: "Knight root".into(),
                        start_mib: ROOT_START_MIB,
                        size_mib: ROOT_SIZE_MIB,
                        filesystem: "Btrfs".into(),
                    },
                ],
                [
                    ("@", "/"),
                    ("@home", "/home"),
                    ("@log", "/var/log"),
                    ("@cache", "/var/cache"),
                ]
                .into_iter()
                .map(|(name, mount)| Subvolume {
                    name: name.into(),
                    mount: mount.into(),
                })
                .collect(),
                vec![],
            )
        } else {
            (
                vec![],
                [
                    ("@knight", "/"),
                    ("@knight-home", "/home"),
                    ("@knight-log", "/var/log"),
                    ("@knight-cache", "/var/cache"),
                ]
                .into_iter()
                .map(|(name, mount)| Subvolume {
                    name: name.into(),
                    mount: mount.into(),
                })
                .collect(),
                vec![
                    "Existing @ root and existing @home untouched".into(),
                    "Existing EFI partition and boot order untouched".into(),
                    "Existing partition table untouched; no resize or format".into(),
                ],
            )
        };
        Ok(Self {
            version: 1,
            mode: d.mode,
            target_id: VIRTUAL_ID.into(),
            target_size_mib: DISK_MIB,
            destination: d.destination.clone(),
            timezone: d.timezone.clone(),
            keymap: d.keymap.clone(),
            username: d.username.clone(),
            partitions,
            subvolumes,
            compression: "zstd:1".into(),
            preserve,
            executable: full,
        })
    }
    pub fn validate(&self) -> Result<(), String> {
        let canonical = Self::from_draft(&Draft {
            mode: self.mode,
            destination: self.destination.clone(),
            timezone: self.timezone.clone(),
            keymap: self.keymap.clone(),
            username: self.username.clone(),
        })?;
        if *self != canonical {
            return Err("Plan does not match canonical virtual layout; review again.".into());
        }
        Ok(())
    }
    pub fn digest(&self) -> Result<String, String> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        Ok(Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect())
    }
    pub fn confirm(&self, reviewed_digest: &str) -> Result<(), String> {
        if !self.executable || self.mode != Mode::FullDisk {
            return Err("Sibling mode is planning only until isolated VM validation.".into());
        }
        if self.digest()? != reviewed_digest {
            return Err("Plan changed since review; confirm the new digest.".into());
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_layout_and_stale_digest() {
        let plan = Plan::from_draft(&Draft::default()).unwrap();
        assert_eq!(plan.partitions[1].start_mib, 129);
        assert_eq!(plan.partitions[1].size_mib, 894);
        assert_eq!(plan.subvolumes.len(), 4);
        let digest = plan.digest().unwrap();
        assert!(plan.confirm(&digest).is_ok());
        let mut changed = plan.clone();
        changed.username = "other".into();
        assert!(changed.confirm(&digest).is_err());
        changed.partitions[0].size_mib = 512;
        assert!(changed.validate().is_err());
    }
    #[test]
    fn sibling_keeps_existing_layout_and_separate_home() {
        let p = Plan::from_draft(&Draft {
            mode: Mode::Sibling,
            ..Draft::default()
        })
        .unwrap();
        assert!(p.partitions.is_empty());
        assert!(!p.executable);
        assert_eq!(p.subvolumes[1].name, "@knight-home");
        assert!(p.confirm(&p.digest().unwrap()).is_err());
    }
    #[test]
    fn refuses_devices_and_invalid_input() {
        for p in [
            "/dev/sda",
            "/dev/loop0",
            "/tmp/../../dev/sda",
            "/tmp/kl-installer-",
            "/tmp/kl-installer-a/subdir",
            "/home/user/new",
            "relative",
        ] {
            assert!(!valid_destination(Path::new(p)), "{p}");
        }
        for username in ["root", "user;rm", "", "UPPER", "../x"] {
            assert!(
                Plan::from_draft(&Draft {
                    username: username.into(),
                    ..Draft::default()
                })
                .is_err()
            );
        }
    }
}
