//! Explicit development-only executor. All disk tools receive /proc/PID/fd/FD
//! for newly allocated regular files; no device paths, mounting or bootloader.
use crate::plan::{
    DISK_MIB, ESP_SIZE_MIB, ESP_START_MIB, MIB, Plan, ROOT_SIZE_MIB, ROOT_START_MIB, SECTOR_BYTES,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    os::{
        fd::AsRawFd,
        unix::fs::{DirBuilderExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::{NamedTempFile, TempDir};

type Result<T> = std::result::Result<T, String>;
const CHUNK: usize = 1024 * 1024;
const NOTICE: &str = "VESPER LINUX DEVELOPMENT FIXTURE ONLY\nNOT BOOTABLE. NO OPERATING SYSTEM, LOGIN OR BOOTLOADER INCLUDED.\n";
const TOOLS: [&str; 7] = [
    "/usr/bin/sgdisk",
    "/usr/bin/mkfs.fat",
    "/usr/bin/mmd",
    "/usr/bin/mcopy",
    "/usr/bin/mtype",
    "/usr/bin/mkfs.btrfs",
    "/usr/bin/btrfs",
];

#[derive(Debug, Serialize)]
pub struct Receipt {
    pub plan: Plan,
    pub digest: String,
    pub image: PathBuf,
    pub image_bytes: u64,
    pub sha256: String,
    pub esp_sha256: String,
    pub btrfs_sha256: String,
    pub verified: Vec<String>,
    pub bootable: bool,
}
fn regular(file: &File, expected: u64) -> Result<()> {
    let m = file.metadata().map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() != expected {
        return Err("Private file is not the expected regular image.".into());
    }
    Ok(())
}
fn image_file(dir: &Path, mib: u64) -> Result<NamedTempFile> {
    let f = NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    f.as_file().set_len(mib * MIB).map_err(|e| e.to_string())?;
    regular(f.as_file(), mib * MIB)?;
    Ok(f)
}
fn fd(file: &File, len: u64) -> Result<String> {
    regular(file, len)?;
    Ok(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        file.as_raw_fd()
    ))
}
fn tool(stage: &Path, program: &str, args: &[&str]) -> Result<Output> {
    if !TOOLS.contains(&program) {
        return Err("Unrecognized fixture tool.".into());
    }
    let out = Command::new("/usr/bin/timeout")
        .args(["-k", "2s", "60s", program])
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", stage)
        .env("LC_ALL", "C")
        .current_dir(stage)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(1000)
                .collect::<String>()
        ));
    }
    Ok(out)
}
fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}
fn make_seed(stage: &Path, plan: &Plan) -> Result<PathBuf> {
    let seed = stage.join("root-tree");
    for path in [
        "@/etc",
        "@/usr/share/vesper-fixture",
        "@home",
        "@log",
        "@cache",
    ] {
        fs::create_dir_all(seed.join(path)).map_err(|e| e.to_string())?;
    }
    let write =
        |name: &str, bytes: &[u8]| fs::write(seed.join(name), bytes).map_err(|e| e.to_string());
    write(
        "@/etc/os-release",
        b"NAME=\"Vesper Linux development fixture\"\nID=vesper-fixture\nVERSION_ID=0.5-dev\n",
    )?;
    write(
        "@/etc/vesper-installer-plan.json",
        &serde_json::to_vec_pretty(plan).map_err(|e| e.to_string())?,
    )?;
    write(
        "@/etc/vconsole.conf",
        format!("KEYMAP={}\n", plan.keymap).as_bytes(),
    )?;
    write("@/etc/fstab",b"# Development fixture only; not installed or bootable.\nLABEL=VESPER_FIXTURE / btrfs subvol=@,compress=zstd:1 0 0\nLABEL=VESPER_FIXTURE /home btrfs subvol=@home,compress=zstd:1 0 0\nLABEL=VESPER_FIXTURE /var/log btrfs subvol=@log,compress=zstd:1 0 0\nLABEL=VESPER_FIXTURE /var/cache btrfs subvol=@cache,compress=zstd:1 0 0\nLABEL=VESPER_EFI /efi vfat defaults 0 2\n")?;
    // Deterministic synthetic data large enough to exercise zstd compression.
    write(
        "@/usr/share/vesper-fixture/README.txt",
        NOTICE.repeat(4096).as_bytes(),
    )?;
    Ok(seed)
}
fn sparse_copy(mut src: &File, mut dst: &File, offset: u64, len: u64) -> Result<()> {
    src.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut chunk = vec![0; CHUNK];
    let zero = vec![0; CHUNK];
    let mut at = 0;
    while at < len {
        let count = (len - at).min(CHUNK as u64) as usize;
        src.read_exact(&mut chunk[..count])
            .map_err(|e| e.to_string())?;
        if chunk[..count] != zero[..count] {
            dst.seek(SeekFrom::Start(offset + at))
                .and_then(|_| dst.write_all(&chunk[..count]))
                .map_err(|e| e.to_string())?;
        }
        at += count as u64;
    }
    Ok(())
}
fn hash_region(mut file: &File, start: u64, len: u64) -> Result<String> {
    file.seek(SeekFrom::Start(start))
        .map_err(|e| e.to_string())?;
    let mut sha = Sha256::new();
    let mut left = len;
    let mut chunk = vec![0; CHUNK];
    while left > 0 {
        let count = left.min(CHUNK as u64) as usize;
        file.read_exact(&mut chunk[..count])
            .map_err(|e| e.to_string())?;
        sha.update(&chunk[..count]);
        left -= count as u64;
    }
    Ok(sha.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
fn gpt_info(stage: &Path, disk: &str, index: u8, start: u64, end: u64, kind: &str) -> Result<()> {
    let option = format!("--info={index}");
    let output = text(&tool(stage, "/usr/bin/sgdisk", &[&option, disk])?);
    let first = format!("First sector: {start} ");
    let last = format!("Last sector: {end} ");
    if !output.contains(&first) || !output.contains(&last) || !output.contains(kind) {
        return Err(format!(
            "Partition {index} geometry or type did not match the reviewed plan."
        ));
    }
    Ok(())
}
fn sector(mib: u64) -> u64 {
    mib * MIB / SECTOR_BYTES
}

/// Construct the exact reviewed virtual disk into a new private /tmp directory.
/// Refuses sibling, tampered/stale digest, existing path, symlinks/device targets.
/// No real OS payload, credentials or bootloader is ever installed.
pub fn apply(plan: &Plan, confirmed_digest: &str) -> Result<Receipt> {
    plan.confirm(confirmed_digest)?;
    for program in TOOLS {
        if !Path::new(program).is_file() {
            return Err(format!(
                "Missing development fixture tool {program}; no image written."
            ));
        }
    }
    // Never create parent directories or reuse a path. Directory is private to
    // this process/user; tools get pinned regular-file descriptors.
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&plan.destination)
        .map_err(|e| format!("New fixture directory required: {e}"))?;
    let stage = TempDir::new_in(&plan.destination).map_err(|e| e.to_string())?;
    let dir = stage.path();
    let disk = image_file(dir, DISK_MIB)?;
    let esp = image_file(dir, ESP_SIZE_MIB)?;
    let root = image_file(dir, ROOT_SIZE_MIB)?;
    let disk_fd = fd(disk.as_file(), DISK_MIB * MIB)?;
    let esp_fd = fd(esp.as_file(), ESP_SIZE_MIB * MIB)?;
    let root_fd = fd(root.as_file(), ROOT_SIZE_MIB * MIB)?;
    let esp_geometry = format!(
        "--new=1:{}:{}",
        sector(ESP_START_MIB),
        sector(ROOT_START_MIB) - 1
    );
    let root_geometry = format!(
        "--new=2:{}:{}",
        sector(ROOT_START_MIB),
        sector(DISK_MIB - 1) - 1
    );
    let _ = tool(
        dir,
        "/usr/bin/sgdisk",
        &[
            "--clear",
            &esp_geometry,
            "--typecode=1:ef00",
            "--change-name=1:Vesper EFI",
            &root_geometry,
            "--typecode=2:8300",
            "--change-name=2:Vesper root",
            &disk_fd,
        ],
    )?;
    let _ = tool(
        dir,
        "/usr/bin/mkfs.fat",
        &["-F", "32", "-n", "VESPER_EFI", &esp_fd],
    )?;
    let _ = tool(
        dir,
        "/usr/bin/mmd",
        &["-i", &esp_fd, "::/EFI", "::/EFI/vesper-fixture"],
    )?;
    let notice = dir.join("NOTICE.TXT");
    fs::write(&notice, NOTICE).map_err(|e| e.to_string())?;
    let _ = tool(
        dir,
        "/usr/bin/mcopy",
        &[
            "-i",
            &esp_fd,
            notice.to_str().ok_or("Invalid fixture path")?,
            "::/EFI/vesper-fixture/README.TXT",
        ],
    )?;
    let notice_read = text(&tool(
        dir,
        "/usr/bin/mtype",
        &["-i", &esp_fd, "::/EFI/vesper-fixture/README.TXT"],
    )?);
    if notice_read != NOTICE {
        return Err("FAT32 marker verification failed.".into());
    }
    let seed = make_seed(dir, plan)?;
    let args = [
        "-q",
        "-L",
        "VESPER_FIXTURE",
        "--rootdir",
        seed.to_str().ok_or("Invalid seed path")?,
        "--subvol",
        "rw:@",
        "--subvol",
        "rw:@home",
        "--subvol",
        "rw:@log",
        "--subvol",
        "rw:@cache",
        "--compress",
        "zstd:1",
        "-K",
        &root_fd,
    ];
    let _ = tool(dir, "/usr/bin/mkfs.btrfs", &args)?;
    let checked = text(&tool(
        dir,
        "/usr/bin/btrfs",
        &["check", "--readonly", &root_fd],
    )?);
    if !checked.contains("no error found") {
        return Err("Btrfs check did not report a clean filesystem.".into());
    }
    let tree = text(&tool(
        dir,
        "/usr/bin/btrfs",
        &["inspect-internal", "dump-tree", "-t", "root", &root_fd],
    )?);
    for subvol in &plan.subvolumes {
        let expected = format!("name {}", subvol.name);
        if !tree
            .lines()
            .any(|line| line.trim_end().ends_with(&expected) && line.contains("root ref key"))
        {
            return Err(format!("Missing verified subvolume {}", subvol.name));
        }
    }
    // Parse the @ root reference ID from the preceding root item to verify an
    // actual compressed file extent. The plan's zstd level is passed to mkfs.
    let mut root_id = None;
    let mut previous = "";
    for line in tree.lines() {
        if line.trim_end().ends_with("name @") && line.contains("root ref key") {
            root_id = previous
                .split("ROOT_REF ")
                .nth(1)
                .and_then(|s| s.split(')').next())
                .and_then(|s| s.parse::<u64>().ok());
            break;
        }
        previous = line;
    }
    let root_id = root_id.ok_or("Cannot identify @ subvolume")?.to_string();
    let files = text(&tool(
        dir,
        "/usr/bin/btrfs",
        &["inspect-internal", "dump-tree", "-t", &root_id, &root_fd],
    )?);
    if !files.lines().any(|l| l.contains("compression 3")) {
        return Err("No zstd-compressed fixture extent found.".into());
    }
    regular(esp.as_file(), ESP_SIZE_MIB * MIB)?;
    regular(root.as_file(), ROOT_SIZE_MIB * MIB)?;
    let esp_sha256 = hash_region(esp.as_file(), 0, ESP_SIZE_MIB * MIB)?;
    let btrfs_sha256 = hash_region(root.as_file(), 0, ROOT_SIZE_MIB * MIB)?;
    sparse_copy(
        esp.as_file(),
        disk.as_file(),
        ESP_START_MIB * MIB,
        ESP_SIZE_MIB * MIB,
    )?;
    sparse_copy(
        root.as_file(),
        disk.as_file(),
        ROOT_START_MIB * MIB,
        ROOT_SIZE_MIB * MIB,
    )?;
    disk.as_file().sync_all().map_err(|e| e.to_string())?;
    regular(disk.as_file(), DISK_MIB * MIB)?;
    let gpt = text(&tool(dir, "/usr/bin/sgdisk", &["--verify", &disk_fd])?);
    if !gpt.contains("No problems found") {
        return Err("GPT verification did not establish a clean table.".into());
    }
    gpt_info(
        dir,
        &disk_fd,
        1,
        sector(ESP_START_MIB),
        sector(ROOT_START_MIB) - 1,
        "C12A7328",
    )?;
    gpt_info(
        dir,
        &disk_fd,
        2,
        sector(ROOT_START_MIB),
        sector(DISK_MIB - 1) - 1,
        "0FC63DAF",
    )?;
    if hash_region(disk.as_file(), ESP_START_MIB * MIB, ESP_SIZE_MIB * MIB)? != esp_sha256
        || hash_region(disk.as_file(), ROOT_START_MIB * MIB, ROOT_SIZE_MIB * MIB)? != btrfs_sha256
    {
        return Err("Copied partition hash does not match verified source file.".into());
    }
    let sha256 = hash_region(disk.as_file(), 0, DISK_MIB * MIB)?;
    let output = plan.destination.join("vesper-fixture.img");
    let file = disk
        .persist_noclobber(&output)
        .map_err(|e| e.error.to_string())?;
    regular(&file, DISK_MIB * MIB)?;
    let receipt = Receipt {
        plan: plan.clone(),
        digest: confirmed_digest.into(),
        image: output,
        image_bytes: DISK_MIB * MIB,
        sha256,
        esp_sha256,
        btrfs_sha256,
        verified: vec![
            "GPT geometry and type codes".into(),
            "FAT32 fixture-only marker".into(),
            "Btrfs read-only check and four named subvolumes".into(),
            "Zstd-compressed synthetic extent".into(),
            "Partition byte hashes after assembly".into(),
        ],
        bootable: false,
    };
    let mut permit = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(plan.destination.join("receipt.json"))
        .map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut permit, &receipt).map_err(|e| e.to_string())?;
    permit.sync_all().map_err(|e| e.to_string())?;
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Draft, Mode};
    #[test]
    fn rejects_before_any_image_writes() {
        let t = tempfile::Builder::new()
            .prefix("vesper-installer-test-")
            .tempdir_in("/tmp")
            .unwrap();
        let mut d = Draft {
            destination: t.path().to_owned(),
            ..Draft::default()
        };
        let p = Plan::from_draft(&d).unwrap();
        assert!(apply(&p, "wrong").is_err());
        assert!(apply(&p, &p.digest().unwrap()).is_err());
        d.mode = Mode::Sibling;
        let p = Plan::from_draft(&d).unwrap();
        assert!(apply(&p, &p.digest().unwrap()).is_err());
        assert_eq!(fs::read_dir(t.path()).unwrap().count(), 0);
    }
}
