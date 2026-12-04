// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Binary resolution, reproducible `.tar.gz` archiving, SHA3-256 digests, and tool invocation
//! helpers for Client-OS Guest packaging.

use crate::client_os_installer::{repo_root_dir, ClientOsArtifactEntry};
use crate::session::LoopbackHost;
use flate2::{write::GzEncoder, Compression};
use sha3::{Digest, Sha3_256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn github_root() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .map(Path::to_path_buf)
}

pub(crate) fn set_exec_if_unix(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(path).map_err(|e| e.to_string())?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

pub(crate) fn stage_windows_binaries(
    host: &LoopbackHost,
    target_bin_dir: Option<&Path>,
    win_stage: &Path,
    notes: &mut Vec<String>,
) -> Result<Vec<String>, String> {
    let mut bundled = Vec::new();
    let shell_opt = resolve_shell_bin(host, target_bin_dir, "webizen-os-shell.exe");
    let hostd_opt = resolve_shell_bin(host, target_bin_dir, "webizen-hostd.exe");
    let (shell_src, hostd_src) = match (shell_opt, hostd_opt) {
        (Some(s), Some(h)) => (s, h),
        _ if !cfg!(target_os = "windows") => {
            notes.push(
                "No Windows PE binaries supplied on non-Windows host; staged Unix Client-OS guest bundle"
                    .into(),
            );
            return Ok(bundled);
        }
        (None, _) => return Err("Cannot locate webizen-os-shell.exe for packaging".into()),
        (_, None) => return Err("Cannot locate webizen-hostd.exe for packaging".into()),
    };
    for (name, src) in [("webizen-os-shell.exe", shell_src), ("webizen-hostd.exe", hostd_src)] {
        fs::copy(&src, win_stage.join(name)).map_err(|e| format!("copy {name}: {e}"))?;
        bundled.push(name.to_string());
    }
    for (env_key, name) in [
        ("WEBIZEN_SYNTH_BIN", "synth.exe"),
        ("WEBIZEN_SYNTH_MCP_BIN", "synth-mcp.exe"),
    ] {
        if let Some(src) = resolve_synth_sidecar(host, env_key, name) {
            fs::copy(&src, win_stage.join(name)).map_err(|e| format!("copy {name}: {e}"))?;
            bundled.push(name.to_string());
        } else {
            notes.push(format!("Optional Synth binary {name} was not present at package time"));
        }
    }
    if let Some(qualia_src) = resolve_qualia_sidecar(host, "qualia-cli.exe") {
        fs::copy(&qualia_src, win_stage.join("qualia-cli.exe"))
            .map_err(|e| format!("copy qualia-cli.exe: {e}"))?;
        bundled.push("qualia-cli.exe".to_string());
    } else {
        notes.push("Optional qualia-cli.exe sidecar not found in target-sidecar or WEBIZEN_QUALIA_CLI; omitted from bundle".into());
    }
    Ok(bundled)
}

pub(crate) fn stage_unix_binaries(
    host: &LoopbackHost,
    target_bin_dir: Option<&Path>,
    bin_dir: &Path,
    platform: &str,
    notes: &mut Vec<String>,
) -> Result<Vec<String>, String> {
    fs::create_dir_all(bin_dir).map_err(|e| e.to_string())?;
    let mut bundled = Vec::new();
    let (dir_env, synth_env) = if platform == "linux" {
        ("WEBIZEN_LINUX_BIN_DIR", "WEBIZEN_LINUX_SYNTH_BIN")
    } else {
        ("WEBIZEN_MACOS_BIN_DIR", "WEBIZEN_MACOS_SYNTH_BIN")
    };
    let same_host = (platform == "linux" && cfg!(target_os = "linux"))
        || (platform == "macos" && cfg!(target_os = "macos"));
    let custom_dir = std::env::var_os(dir_env)
        .map(PathBuf::from)
        .or_else(|| same_host.then(|| target_bin_dir.map(Path::to_path_buf)).flatten());

    for name in ["webizen-os-shell", "webizen-hostd", "qualia-cli", "synth", "synth-mcp"] {
        let mut src = custom_dir.as_ref().map(|d| d.join(name)).filter(|p| p.is_file());
        if src.is_none() && name == "synth" {
            src = std::env::var_os(synth_env)
                .map(PathBuf::from)
                .filter(|p| p.is_file())
                .or_else(|| {
                    (platform == "linux")
                        .then(|| github_root().map(|g| g.join("synth/production/colab-cache-bin/synth")))
                        .flatten()
                        .filter(|p| p.is_file())
                });
        }
        if src.is_none() && same_host {
            src = match name {
                "webizen-os-shell" | "webizen-hostd" => resolve_shell_bin(host, target_bin_dir, name),
                "qualia-cli" => resolve_qualia_sidecar(host, name),
                "synth" | "synth-mcp" => resolve_synth_sidecar(host, "WEBIZEN_SYNTH_BIN", name),
                _ => None,
            };
        }
        if let Some(p) = src {
            let dst = bin_dir.join(name);
            fs::copy(&p, &dst).map_err(|e| format!("copy {platform}/{name}: {e}"))?;
            set_exec_if_unix(&dst)?;
            bundled.push(name.to_string());
        }
    }
    if bundled.is_empty() {
        notes.push(format!(
            "No native {platform} ELF/Mach-O binaries supplied via {dir_env}; staged scripts and assets"
        ));
    }
    Ok(bundled)
}

fn resolve_shell_bin(host: &LoopbackHost, override_dir: Option<&Path>, name: &str) -> Option<PathBuf> {
    if let Some(dir) = override_dir {
        let p = dir.join(name);
        if p.is_file() { return Some(p); }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(name);
            if p.is_file() { return Some(p); }
        }
    }
    let install_cand = host.install_root.join(name);
    if install_cand.is_file() { return Some(install_cand); }
    if let Some(root) = repo_root_dir() {
        for sub in ["target-installer/release", "target-installer/debug", "target/release", "target/debug"] {
            let p = root.join(sub).join(name);
            if p.is_file() { return Some(p); }
        }
    }
    None
}

fn resolve_synth_sidecar(host: &LoopbackHost, env_var: &str, name: &str) -> Option<PathBuf> {
    if let Ok(v) = std::env::var(env_var) {
        let p = PathBuf::from(v.trim());
        if p.is_file() { return Some(p); }
    }
    for cand in [host.install_root.join(name), host.install_root.join("bin").join(name)] {
        if cand.is_file() { return Some(cand); }
    }
    github_root().and_then(|g| {
        ["synth/target-prod/release", "synth/target-prod/debug", "synth/target/release"]
            .into_iter()
            .map(|rel| g.join(rel).join(name))
            .find(|p| p.is_file())
    })
}

fn resolve_qualia_sidecar(host: &LoopbackHost, name: &str) -> Option<PathBuf> {
    if let Ok(v) = std::env::var("WEBIZEN_QUALIA_CLI") {
        let p = PathBuf::from(v.trim());
        if p.is_file() { return Some(p); }
    }
    for cand in [
        host.install_root.join(name),
        host.install_root.join("bin").join(name),
        host.storage.join("bin").join(name),
    ] {
        if cand.is_file() { return Some(cand); }
    }
    github_root().and_then(|g| {
        [
            "qualiaDB/target-sidecar/release",
            "qualiaDB/target-sidecar/debug",
            "qualiaDB/target/release",
            "qualiaDB/target/debug",
        ]
        .into_iter()
        .map(|rel| g.join(rel).join(name))
        .find(|p| p.is_file())
    })
}

pub(crate) fn find_makensis_executable() -> Option<PathBuf> {
    if let Ok(v) = std::env::var("WEBIZEN_MAKENSIS_BIN") {
        let p = PathBuf::from(v.trim());
        if p.is_file() { return Some(p); }
    }
    let default = PathBuf::from(r"C:\Program Files (x86)\NSIS\makensis.exe");
    if default.is_file() { return Some(default); }
    find_on_path(if cfg!(windows) { "makensis.exe" } else { "makensis" })
}

pub(crate) fn find_tar_executable() -> Option<PathBuf> {
    let win_tar = PathBuf::from(r"C:\windows\system32\tar.exe");
    if win_tar.is_file() { return Some(win_tar); }
    find_on_path(if cfg!(windows) { "tar.exe" } else { "tar" })
}

fn find_on_path(exe: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).map(|d| d.join(exe)).find(|p| p.is_file())
}

pub(crate) fn run_tool(bin: &Path, args: &[&str], label: &str) -> Result<(), String> {
    let out = Command::new(bin)
        .args(args)
        .output()
        .map_err(|e| format!("{label} spawn {}: {e}", bin.display()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!("{label} exited {}: {stderr}\n{stdout}", out.status));
    }
    Ok(())
}

pub(crate) fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.is_dir() { return Ok(()); }
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else {
            fs::copy(&p, &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(crate) fn record_artifact(kind: &str, path: &Path) -> Result<ClientOsArtifactEntry, String> {
    let bytes = fs::metadata(path)
        .map_err(|e| format!("stat {}: {e}", path.display()))?
        .len();
    Ok(ClientOsArtifactEntry {
        kind: kind.to_string(),
        path: path.to_path_buf(),
        bytes,
        sha3_256_hex: sha3_256_file(path)?,
    })
}

pub(crate) fn sha3_256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha3_256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub(crate) fn write_reproducible_tar_gz(
    root: &Path,
    out_path: &Path,
    exec_markers: &[&str],
) -> Result<(), String> {
    let mut rel_entries = Vec::new();
    collect_tar_entries(root, root, &mut rel_entries)?;
    rel_entries.sort();
    let file = File::create(out_path).map_err(|e| format!("create {}: {e}", out_path.display()))?;
    let mut gz = GzEncoder::new(file, Compression::default());
    for (rel, is_dir, full) in rel_entries {
        let mode = if is_dir || exec_markers.iter().any(|m| rel.contains(m)) {
            0o755
        } else {
            0o644
        };
        let data = if is_dir { Vec::new() } else { fs::read(&full).map_err(|e| e.to_string())? };
        write_ustar_entry(&mut gz, &rel, is_dir, mode, &data)?;
    }
    gz.write_all(&[0u8; 1024]).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn collect_tar_entries(
    base: &Path,
    cur: &Path,
    out: &mut Vec<(String, bool, PathBuf)>,
) -> Result<(), String> {
    for entry in fs::read_dir(cur).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let rel = path
            .strip_prefix(base)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            out.push((format!("{rel}/"), true, path.clone()));
            collect_tar_entries(base, &path, out)?;
        } else {
            out.push((rel, false, path));
        }
    }
    Ok(())
}

fn write_ustar_entry(
    w: &mut impl Write,
    name: &str,
    is_dir: bool,
    mode: u32,
    data: &[u8],
) -> Result<(), String> {
    let mut hdr = [0u8; 512];
    let (prefix, short_name) = split_ustar_name(name)?;
    hdr[..short_name.len()].copy_from_slice(short_name.as_bytes());
    write_octal(&mut hdr[100..108], u64::from(mode));
    write_octal(&mut hdr[108..116], 0);
    write_octal(&mut hdr[116..124], 0);
    write_octal(&mut hdr[124..136], data.len() as u64);
    write_octal(&mut hdr[136..148], 1_767_225_600);
    hdr[148..156].fill(b' ');
    hdr[156] = if is_dir { b'5' } else { b'0' };
    hdr[257..263].copy_from_slice(b"ustar\0");
    hdr[263..265].copy_from_slice(b"00");
    hdr[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    let cksum: u32 = hdr.iter().map(|&b| u32::from(b)).sum();
    let ck_str = format!("{cksum:06o}\0 ");
    hdr[148..156].copy_from_slice(ck_str.as_bytes());
    w.write_all(&hdr).map_err(|e| e.to_string())?;
    if !data.is_empty() {
        w.write_all(data).map_err(|e| e.to_string())?;
        let pad = (512 - (data.len() % 512)) % 512;
        if pad > 0 {
            w.write_all(&[0u8; 512][..pad]).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn split_ustar_name(name: &str) -> Result<(&str, &str), String> {
    if name.len() <= 100 {
        return Ok(("", name));
    }
    for (idx, ch) in name.char_indices() {
        let rest_len = name.len() - idx - 1;
        if ch == '/' && idx > 0 && idx <= 155 && rest_len > 0 && rest_len <= 100 {
            return Ok((&name[..idx], &name[idx + 1..]));
        }
    }
    Err(format!("tar path exceeds ustar limits: {name}"))
}

fn write_octal(dst: &mut [u8], val: u64) {
    let w = dst.len() - 1;
    let s = format!("{val:0w$o}");
    let bytes = s.as_bytes();
    let copy_len = bytes.len().min(w);
    dst[..copy_len].copy_from_slice(&bytes[bytes.len() - copy_len..]);
}
