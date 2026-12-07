// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Client-OS Guest (SKU A) Installable Packaging Engine for Windows (`NSIS` `.exe` + `.zip`),
//! Linux desktop (`.tar.gz` + self-extracting `.sh`), and macOS (`.app.tar.gz`).

use crate::client_os_archive::{
    copy_dir_recursive, find_makensis_executable, find_tar_executable, record_artifact, run_tool,
    set_exec_if_unix, sha3_256_file, stage_unix_binaries, stage_windows_binaries,
    write_reproducible_tar_gz,
};
use crate::client_os_icon::{generate_command_orb_ico_bytes, generate_command_orb_png_256};
use crate::client_os_templates::{
    render_client_os_readme, render_linux_desktop_entry, render_linux_install_script,
    render_linux_self_extracting_header, render_linux_systemd_user_service,
    render_linux_uninstall_script, render_macos_info_plist, render_macos_install_command,
    render_macos_launchd_plist, render_macos_launcher, render_macos_uninstall_command,
    render_windows_nsis_script,
};
use crate::host_stewardship::validate_human_centric_host_nomenclature;
use crate::native_gpu::NativeEtalonStatus;
use crate::session::LoopbackHost;
use crate::updater::render_three_ring_license_boundary;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientOsPackagingConfig {
    pub output_dir: PathBuf,
    pub compile_archives_and_setup: bool,
    pub target_bin_dir: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientOsArtifactEntry {
    pub kind: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub sha3_256_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientOsPackagingReceipt {
    pub version: String,
    pub output_dir: PathBuf,
    pub icon_path: PathBuf,
    pub nsis_script_path: PathBuf,
    pub guest_manifest_path: PathBuf,
    pub windows_setup_exe: Option<PathBuf>,
    pub windows_portable_zip: Option<PathBuf>,
    pub linux_guest_tar_gz: Option<PathBuf>,
    pub linux_guest_run_sh: Option<PathBuf>,
    pub macos_guest_app_tar_gz: Option<PathBuf>,
    pub bundled_windows_binaries: Vec<String>,
    pub bundled_linux_binaries: Vec<String>,
    pub bundled_macos_binaries: Vec<String>,
    pub artifacts: Vec<ClientOsArtifactEntry>,
    pub notes: Vec<String>,
}

pub(crate) fn repo_root_dir() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .filter(|root| root.join("Cargo.toml").is_file() && root.join("assets").is_dir())
        .map(Path::to_path_buf)
}

pub fn default_client_os_dist_dir(host: &LoopbackHost) -> PathBuf {
    if let Some(root) = repo_root_dir() {
        root.join("dist").join("client-os")
    } else {
        host.storage.join("delivery").join("client-os")
    }
}

pub fn generate_application_ico(dest: &Path) -> Result<PathBuf, String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create icon dir: {e}"))?;
    }
    let bytes = generate_command_orb_ico_bytes()?;
    fs::write(dest, &bytes).map_err(|e| format!("write {}: {e}", dest.display()))?;
    Ok(dest.to_path_buf())
}

pub fn emit_client_os_recipes(
    host: &LoopbackHost,
    gpu: &NativeEtalonStatus,
    output_dir: &Path,
) -> Result<ClientOsPackagingReceipt, String> {
    package_client_os_guest_installers(
        host,
        gpu,
        &ClientOsPackagingConfig {
            output_dir: output_dir.to_path_buf(),
            compile_archives_and_setup: false,
            target_bin_dir: None,
        },
    )
}

pub fn package_client_os_guest_installers(
    host: &LoopbackHost,
    gpu: &NativeEtalonStatus,
    config: &ClientOsPackagingConfig,
) -> Result<ClientOsPackagingReceipt, String> {
    let version = env!("CARGO_PKG_VERSION");
    let out_dir = &config.output_dir;
    fs::create_dir_all(out_dir).map_err(|e| format!("create {}: {e}", out_dir.display()))?;

    let ico_bytes = generate_command_orb_ico_bytes()?;
    let png256_bytes = generate_command_orb_png_256()?;
    if config.compile_archives_and_setup {
        if let Some(repo_root) = repo_root_dir() {
            let repo_ico = repo_root.join("assets").join("webizen-os-shell.ico");
            fs::write(&repo_ico, &ico_bytes).map_err(|e| format!("write repo icon: {e}"))?;
        }
    }

    let license_boundary = render_three_ring_license_boundary();
    let license_path = out_dir.join("LICENSE-BOUNDARY.md");
    fs::write(&license_path, &license_boundary).map_err(|e| e.to_string())?;
    let ico_path = out_dir.join("webizen-os-shell.ico");
    fs::write(&ico_path, &ico_bytes).map_err(|e| e.to_string())?;

    let win_folder_name = format!("Webizen-OS-Shell-{version}-windows-x86_64-portable");
    let win_stage = out_dir.join("staging").join("windows").join(&win_folder_name);
    let linux_stage = out_dir.join("staging").join("linux");
    let macos_stage = out_dir.join("staging").join("macos");
    let nsi_dir = out_dir.join("installer").join("windows");
    for d in [&win_stage, &linux_stage, &macos_stage, &nsi_dir] {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }

    let mut notes = Vec::new();
    let bundled_win = if config.compile_archives_and_setup {
        stage_windows_binaries(host, config.target_bin_dir.as_deref(), &win_stage, &mut notes)?
    } else {
        Vec::new()
    };
    let bundled_linux = if config.compile_archives_and_setup {
        stage_unix_binaries(
            host,
            config.target_bin_dir.as_deref(),
            &linux_stage.join("bin"),
            "linux",
            &mut notes,
        )?
    } else {
        Vec::new()
    };
    let bundled_macos = if config.compile_archives_and_setup {
        stage_unix_binaries(
            host,
            config.target_bin_dir.as_deref(),
            &macos_stage.join("Webizen OS-Shell.app/Contents/MacOS"),
            "macos",
            &mut notes,
        )?
    } else {
        Vec::new()
    };

    let readme_bins: &[String] = if !bundled_win.is_empty() {
        &bundled_win
    } else if !bundled_linux.is_empty() {
        &bundled_linux
    } else {
        &bundled_macos
    };
    let readme = render_client_os_readme(version, readme_bins);
    validate_human_centric_host_nomenclature(&readme)?;
    let nsi_text = render_windows_nsis_script(version);
    validate_human_centric_host_nomenclature(&nsi_text)?;
    let nsis_script_path = nsi_dir.join("webizen-os-shell.nsi");
    fs::write(&nsis_script_path, &nsi_text).map_err(|e| e.to_string())?;

    let guest_manifest = build_guest_manifest_json(
        version,
        gpu,
        &bundled_win,
        &win_stage,
        &bundled_linux,
        &linux_stage.join("bin"),
        &bundled_macos,
        &macos_stage.join("Webizen OS-Shell.app/Contents/MacOS"),
    )?;
    let manifest_bytes = serde_json::to_vec_pretty(&guest_manifest).map_err(|e| e.to_string())?;
    let guest_manifest_path = out_dir.join("guest-bundle-manifest.json");
    fs::write(&guest_manifest_path, &manifest_bytes).map_err(|e| e.to_string())?;

    stage_common_assets(&win_stage.join("assets"), &ico_bytes, &png256_bytes)?;
    fs::write(win_stage.join("LICENSE-BOUNDARY.md"), &license_boundary).map_err(|e| e.to_string())?;
    fs::write(win_stage.join("README-CLIENT-OS.txt"), &readme).map_err(|e| e.to_string())?;
    fs::write(win_stage.join("guest-bundle-manifest.json"), &manifest_bytes)
        .map_err(|e| e.to_string())?;

    stage_linux_tree(version, &linux_stage, &ico_bytes, &png256_bytes, &license_boundary, &readme, &manifest_bytes)?;
    stage_macos_tree(version, &macos_stage, &ico_bytes, &png256_bytes, &license_boundary, &readme, &manifest_bytes)?;

    let mut windows_setup_exe = None;
    let mut windows_portable_zip = None;
    let mut linux_guest_tar_gz = None;
    let mut linux_guest_run_sh = None;
    let mut macos_guest_app_tar_gz = None;
    let mut artifacts = vec![
        record_artifact("application-icon", &ico_path)?,
        record_artifact("windows-nsis-script", &nsis_script_path)?,
        record_artifact("guest-bundle-manifest", &guest_manifest_path)?,
        record_artifact("license-boundary", &license_path)?,
    ];

    if config.compile_archives_and_setup {
        let linux_tgz = out_dir.join(format!("Webizen-OS-Shell-{version}-linux-x86_64-guest.tar.gz"));
        write_reproducible_tar_gz(&linux_stage, &linux_tgz, &["bin/", ".sh"])?;
        artifacts.push(record_artifact("linux-guest-tar-gz", &linux_tgz)?);

        let linux_run = out_dir.join(format!("Webizen-OS-Shell-{version}-linux-x86_64-guest-installer.sh"));
        let header = render_linux_self_extracting_header(version);
        let tgz_bytes = fs::read(&linux_tgz).map_err(|e| e.to_string())?;
        let mut run_file = File::create(&linux_run).map_err(|e| e.to_string())?;
        run_file.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
        run_file.write_all(&tgz_bytes).map_err(|e| e.to_string())?;
        drop(run_file);
        artifacts.push(record_artifact("linux-guest-self-extracting", &linux_run)?);
        linux_guest_tar_gz = Some(linux_tgz);
        linux_guest_run_sh = Some(linux_run);

        let macos_tgz = out_dir.join(format!("Webizen-OS-Shell-{version}-macos-guest.app.tar.gz"));
        write_reproducible_tar_gz(&macos_stage, &macos_tgz, &["Contents/MacOS/", ".command"])?;
        artifacts.push(record_artifact("macos-guest-app-tar-gz", &macos_tgz)?);
        macos_guest_app_tar_gz = Some(macos_tgz);

        if !bundled_win.is_empty() {
            let portable_zip = out_dir.join(format!("{win_folder_name}.zip"));
            if let Some(tar_bin) = find_tar_executable() {
                let parent = win_stage.parent().ok_or("missing windows staging parent")?;
                run_tool(
                    &tar_bin,
                    &[
                        "-a",
                        "-c",
                        "-f",
                        &portable_zip.to_string_lossy(),
                        "-C",
                        &parent.to_string_lossy(),
                        &win_folder_name,
                    ],
                    "portable zip packaging",
                )?;
                artifacts.push(record_artifact("windows-portable-zip", &portable_zip)?);
                windows_portable_zip = Some(portable_zip);
            } else {
                notes.push("tar executable not found; skipped Windows portable .zip".into());
            }

            let setup_exe = out_dir.join(format!("Webizen-OS-Shell-Setup-{version}-x86_64.exe"));
            if let Some(makensis) = find_makensis_executable() {
                let vi_ver = format!(
                    "{}.0",
                    version.split(['.', '-', '~']).take(3).collect::<Vec<_>>().join(".")
                );
                run_tool(
                    &makensis,
                    &[
                        &format!("/DPRODUCT_VERSION={version}"),
                        &format!("/DVI_VERSION={vi_ver}"),
                        &format!("/DSTAGING_DIR={}", win_stage.display()),
                        &format!("/DOUT_EXE={}", setup_exe.display()),
                        &nsis_script_path.to_string_lossy(),
                    ],
                    "NSIS Windows Setup compilation",
                )?;
                artifacts.push(record_artifact("windows-nsis-setup", &setup_exe)?);
                windows_setup_exe = Some(setup_exe);
            } else {
                notes.push("makensis not found; generated .nsi script without compiling .exe".into());
            }
        }
    }

    let receipt = ClientOsPackagingReceipt {
        version: version.to_string(),
        output_dir: out_dir.to_path_buf(),
        icon_path: ico_path,
        nsis_script_path,
        guest_manifest_path,
        windows_setup_exe,
        windows_portable_zip,
        linux_guest_tar_gz,
        linux_guest_run_sh,
        macos_guest_app_tar_gz,
        bundled_windows_binaries: bundled_win,
        bundled_linux_binaries: bundled_linux,
        bundled_macos_binaries: bundled_macos,
        artifacts,
        notes,
    };
    fs::write(
        out_dir.join("client-os-packaging-receipt.json"),
        serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(receipt)
}

fn stage_common_assets(dest_assets: &Path, ico_bytes: &[u8], png256_bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(dest_assets).map_err(|e| e.to_string())?;
    if let Some(root) = repo_root_dir() {
        copy_dir_recursive(&root.join("assets"), dest_assets)?;
    }
    fs::write(dest_assets.join("webizen-os-shell.ico"), ico_bytes).map_err(|e| e.to_string())?;
    fs::write(dest_assets.join("webizen-os-shell.png"), png256_bytes).map_err(|e| e.to_string())?;
    Ok(())
}

fn stage_linux_tree(
    version: &str,
    linux_stage: &Path,
    ico_bytes: &[u8],
    png256_bytes: &[u8],
    license: &str,
    readme: &str,
    manifest: &[u8],
) -> Result<(), String> {
    stage_common_assets(&linux_stage.join("share/webizen-os-shell/assets"), ico_bytes, png256_bytes)?;
    fs::create_dir_all(linux_stage.join("share/applications")).map_err(|e| e.to_string())?;
    fs::create_dir_all(linux_stage.join("share/icons/hicolor/256x256/apps")).map_err(|e| e.to_string())?;
    fs::create_dir_all(linux_stage.join("systemd-user")).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("share/applications/org.webizen.os-shell.desktop"), render_linux_desktop_entry(version)).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("share/icons/hicolor/256x256/apps/webizen-os-shell.png"), png256_bytes).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("systemd-user/qualiadb-guest.service"), render_linux_systemd_user_service()).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("install-guest-linux.sh"), render_linux_install_script(version)).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("uninstall-guest-linux.sh"), render_linux_uninstall_script()).map_err(|e| e.to_string())?;
    set_exec_if_unix(&linux_stage.join("install-guest-linux.sh"))?;
    set_exec_if_unix(&linux_stage.join("uninstall-guest-linux.sh"))?;
    fs::write(linux_stage.join("LICENSE-BOUNDARY.md"), license).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("README-CLIENT-OS.txt"), readme).map_err(|e| e.to_string())?;
    fs::write(linux_stage.join("guest-bundle-manifest.json"), manifest).map_err(|e| e.to_string())?;
    Ok(())
}

fn stage_macos_tree(
    version: &str,
    macos_stage: &Path,
    ico_bytes: &[u8],
    png256_bytes: &[u8],
    license: &str,
    readme: &str,
    manifest: &[u8],
) -> Result<(), String> {
    let contents = macos_stage.join("Webizen OS-Shell.app/Contents");
    fs::create_dir_all(contents.join("MacOS")).map_err(|e| e.to_string())?;
    fs::create_dir_all(contents.join("Resources")).map_err(|e| e.to_string())?;
    stage_common_assets(&contents.join("Resources/assets"), ico_bytes, png256_bytes)?;
    fs::write(contents.join("Info.plist"), render_macos_info_plist(version)).map_err(|e| e.to_string())?;
    fs::write(contents.join("PkgInfo"), "APPLWBZN").map_err(|e| e.to_string())?;
    fs::write(contents.join("MacOS/webizen-os-shell-launcher"), render_macos_launcher()).map_err(|e| e.to_string())?;
    set_exec_if_unix(&contents.join("MacOS/webizen-os-shell-launcher"))?;
    fs::write(contents.join("Resources/webizen-os-shell.png"), png256_bytes).map_err(|e| e.to_string())?;
    fs::write(contents.join("Resources/LICENSE-BOUNDARY.md"), license).map_err(|e| e.to_string())?;
    fs::write(macos_stage.join("org.webizen.qualiadb-guest.plist"), render_macos_launchd_plist()).map_err(|e| e.to_string())?;
    fs::write(macos_stage.join("install-macos-guest.command"), render_macos_install_command(version)).map_err(|e| e.to_string())?;
    fs::write(macos_stage.join("uninstall-macos-guest.command"), render_macos_uninstall_command()).map_err(|e| e.to_string())?;
    set_exec_if_unix(&macos_stage.join("install-macos-guest.command"))?;
    set_exec_if_unix(&macos_stage.join("uninstall-macos-guest.command"))?;
    fs::write(macos_stage.join("LICENSE-BOUNDARY.md"), license).map_err(|e| e.to_string())?;
    fs::write(macos_stage.join("README-CLIENT-OS.txt"), readme).map_err(|e| e.to_string())?;
    fs::write(macos_stage.join("guest-bundle-manifest.json"), manifest).map_err(|e| e.to_string())?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn build_guest_manifest_json(
    version: &str,
    gpu: &NativeEtalonStatus,
    bundled_win: &[String],
    win_stage: &Path,
    bundled_linux: &[String],
    linux_bin_stage: &Path,
    bundled_macos: &[String],
    macos_bin_stage: &Path,
) -> Result<serde_json::Value, String> {
    let mut win_digests = serde_json::Map::new();
    for name in bundled_win {
        let p = win_stage.join(name);
        if p.is_file() {
            win_digests.insert(name.clone(), serde_json::Value::String(sha3_256_file(&p)?));
        }
    }
    let mut linux_digests = serde_json::Map::new();
    for name in bundled_linux {
        let p = linux_bin_stage.join(name);
        if p.is_file() {
            linux_digests.insert(name.clone(), serde_json::Value::String(sha3_256_file(&p)?));
        }
    }
    let mut macos_digests = serde_json::Map::new();
    for name in bundled_macos {
        let p = macos_bin_stage.join(name);
        if p.is_file() {
            macos_digests.insert(name.clone(), serde_json::Value::String(sha3_256_file(&p)?));
        }
    }
    let vault_claim = if gpu.may_advertise_hardware_attested_vault {
        "hardware-attested vault"
    } else {
        "OS-user vault isolation (Anvil NP64 hardware-attestation gate closed on this host)"
    };
    Ok(serde_json::json!({
        "schema": "webizen.guest-installer-bundle/v2",
        "sku": "guest",
        "version": version,
        "license_ring_b": "CC BY-NC-ND 4.0",
        "license_ring_c_worker": "MPL-2.0 (sibling process only; never linked into Ring B)",
        "targets": ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin"],
        "binaries": [
            { "name": "webizen-os-shell", "license": "CC BY-NC-ND 4.0", "role": "Aether-native Etalon GPU spatial shell + integrated Poet & Hypermedia workbench" },
            { "name": "webizen-hostd", "license": "CC BY-NC-ND 4.0", "role": "User-space / host steward daemon" },
            { "name": "qualia-cli", "license": "CC BY-NC-ND 4.0", "role": "QualiaDB loopback sidecar daemon (127.0.0.1:4242) owning .q42 volumes and 42 MiB SlgArena Sentinel" },
            { "name": "synth", "license": "CC BY-NC-ND 4.0", "role": "Webizen AI Synth 1,186-morphism .hmc / .10d v2 HOLO / Q42EMF64 production engine" },
            { "name": "synth-mcp", "license": "CC BY-NC-ND 4.0", "role": "Local Synth MCP stdio server" },
            { "name": "www-engine-worker", "license": "MPL-2.0", "role": "Optional Ring C old-web engine sibling worker (copied RGBA frames over IPC)" }
        ],
        "bundled_windows_sha3_256": win_digests,
        "bundled_linux_sha3_256": linux_digests,
        "bundled_macos_sha3_256": macos_digests,
        "updater_vendor_trust_key_file_env": "WEBIZEN_VENDOR_UPDATE_PUBKEY_FILE",
        "vault_isolation": vault_claim,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_gpu::probe_native_etalon;
    use crate::qap_host::TrustRoots;

    #[test]
    fn emits_client_os_recipes_with_valid_icon_nsi_linux_and_macos_layouts() {
        let tmp = std::env::temp_dir().join(format!("wz-client-os-recipes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let host = LoopbackHost {
            daemon_base: "http://127.0.0.1:4242".into(),
            port: 4242,
            storage: tmp.join("storage"),
            install_root: tmp.join("install"),
            trust: TrustRoots::for_storage(&tmp),
        };
        let gpu = probe_native_etalon(&tmp);
        let receipt = emit_client_os_recipes(&host, &gpu, &tmp.join("out")).expect("recipes");
        assert!(receipt.icon_path.is_file());
        assert!(receipt.nsis_script_path.is_file());
        assert!(receipt.guest_manifest_path.is_file());
        let nsi = fs::read_to_string(&receipt.nsis_script_path).unwrap();
        assert!(nsi.contains("RequestExecutionLevel user"));
        assert!(nsi.contains(r#"HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell""#));
        assert!(nsi.contains("synth.exe"));
        let _ = fs::remove_dir_all(&tmp);
    }
}
