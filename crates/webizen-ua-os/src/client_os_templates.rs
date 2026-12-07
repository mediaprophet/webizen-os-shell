// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Cross-platform Client-OS Guest installer templates (Windows NSIS, Linux XDG/systemd-user,
//! and macOS `.app` / LaunchAgent) honoring Ring A/B/C licence boundaries.

/// Render `README-CLIENT-OS.txt` describing Client-OS Guest install layout, Synth, and `:4242`.
pub fn render_client_os_readme(version: &str, bundled_binaries: &[String]) -> String {
    let binaries = if bundled_binaries.is_empty() {
        "webizen-os-shell, webizen-hostd".to_string()
    } else {
        bundled_binaries.join(", ")
    };
    format!(
        "Webizen OS-Shell {version} — Client-OS Guest Installable\n\
         Copyright (c) 2026 Timothy Charles Holborn (CC BY-NC-ND 4.0)\n\
         ======================================================================\n\n\
         SKU A (Client-OS Guest) installs strictly in user space without altering\n\
         your host operating system.\n\n\
         Included Binaries (this bundle):\n\
           {binaries}\n\n\
         Runtime Architecture:\n\
         - UI Shell       : webizen-os-shell (Aether Native + Etalon Vulkan/DX12/Metal)\n\
         - Sidecar Daemon : qualia-cli loopback 127.0.0.1:4242 (42 MiB SlgArena Sentinel)\n\
         - Production     : synth / synth-mcp (1,186-morphism .hmc / .10d v2 HOLO / .q42)\n\
         - Host Control   : webizen-hostd\n\
         - Optional Ring C: www-engine-worker (MPL-2.0 sibling process over IPC)\n\n\
         User Sanctuary Storage Locations (preserved on uninstall):\n\
         - Windows : %LOCALAPPDATA%\\Webizen\\storage\n\
         - Linux   : ~/.local/share/webizen/storage\n\
         - macOS   : ~/Library/Application Support/Webizen/storage\n\n\
         Silent Windows Install / Uninstall:\n\
           Webizen-OS-Shell-Setup-{version}-x86_64.exe /S\n\
           Webizen-OS-Shell-Setup-{version}-x86_64.exe /S /D=C:\\Custom\\Path\n\
           Uninstall-Webizen-OS-Shell.exe /S\n\n\
         See LICENSE-BOUNDARY.md for Three-Ring Ring A / Ring B / Ring C isolation terms.\n"
    )
}

/// Render the production NSIS (`MUI2.nsh`) script for `Webizen-OS-Shell-Setup-<ver>-x86_64.exe`.
pub fn render_windows_nsis_script(version: &str) -> String {
    let vi_version = to_four_part_vi_version(version);
    format!(
        r#"; Webizen OS-Shell Client-OS Guest Installer (SKU A)
; Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0 (Ring B)

Unicode True

!ifndef PRODUCT_VERSION
  !define PRODUCT_VERSION "{version}"
!endif
!ifndef VI_VERSION
  !define VI_VERSION "{vi_version}"
!endif
!ifndef STAGING_DIR
  !define STAGING_DIR "..\..\staging\windows"
!endif
!ifndef OUT_EXE
  !define OUT_EXE "..\..\Webizen-OS-Shell-Setup-{version}-x86_64.exe"
!endif

!include "MUI2.nsh"
!include "FileFunc.nsh"

Name "Webizen OS-Shell ${{PRODUCT_VERSION}}"
OutFile "${{OUT_EXE}}"
InstallDir "$LOCALAPPDATA\Programs\Webizen OS-Shell"
InstallDirRegKey HKCU "Software\Webizen\OS-Shell" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "${{VI_VERSION}}"
VIAddVersionKey /LANG=1033 "ProductName" "Webizen OS-Shell"
VIAddVersionKey /LANG=1033 "CompanyName" "Timothy Charles Holborn / Webizen"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0 (Ring B) / MPL-2.0 sibling worker (Ring C)"
VIAddVersionKey /LANG=1033 "FileDescription" "Webizen OS-Shell Client-OS Guest Installer (Aether Native + Etalon GPU + Synth)"
VIAddVersionKey /LANG=1033 "FileVersion" "${{PRODUCT_VERSION}}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${{PRODUCT_VERSION}}"

!define MUI_ABORTWARNING
!define MUI_ICON "${{STAGING_DIR}}\assets\webizen-os-shell.ico"
!define MUI_UNICON "${{STAGING_DIR}}\assets\webizen-os-shell.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\webizen-os-shell.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Webizen OS-Shell"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README-CLIENT-OS.txt"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Open Client-OS Quick Start (README-CLIENT-OS.txt)"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${{STAGING_DIR}}\LICENSE-BOUNDARY.md"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

Section "Webizen OS-Shell" SecMain
  IfFileExists "$INSTDIR\qualia-cli.exe" 0 +2
    nsExec::ExecToLog '"$INSTDIR\qualia-cli.exe" daemon stop'

  SetOutPath "$INSTDIR"
  File "${{STAGING_DIR}}\webizen-os-shell.exe"
  File "${{STAGING_DIR}}\webizen-hostd.exe"
  File /nonfatal "${{STAGING_DIR}}\synth.exe"
  File /nonfatal "${{STAGING_DIR}}\synth-mcp.exe"
  File /nonfatal "${{STAGING_DIR}}\qualia-cli.exe"
  File "${{STAGING_DIR}}\LICENSE-BOUNDARY.md"
  File "${{STAGING_DIR}}\README-CLIENT-OS.txt"
  File "${{STAGING_DIR}}\guest-bundle-manifest.json"

  SetOutPath "$INSTDIR\assets"
  File /r "${{STAGING_DIR}}\assets\*.*"

  CreateDirectory "$LOCALAPPDATA\Webizen\storage\Qapps"
  CreateDirectory "$LOCALAPPDATA\Webizen\storage\trust"

  SetOutPath "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\Webizen OS-Shell"
  CreateShortcut "$SMPROGRAMS\Webizen OS-Shell\Webizen OS-Shell.lnk" "$INSTDIR\webizen-os-shell.exe" "" "$INSTDIR\assets\webizen-os-shell.ico" 0
  IfFileExists "$INSTDIR\synth.exe" 0 +2
    CreateShortcut "$SMPROGRAMS\Webizen OS-Shell\Webizen AI Synth Studio.lnk" "$INSTDIR\synth.exe" "serve --open" "$INSTDIR\assets\webizen-os-shell.ico" 0
  CreateShortcut "$SMPROGRAMS\Webizen OS-Shell\Uninstall Webizen OS-Shell.lnk" "$INSTDIR\Uninstall-Webizen-OS-Shell.exe" "" "$INSTDIR\assets\webizen-os-shell.ico" 0
  CreateShortcut "$DESKTOP\Webizen OS-Shell.lnk" "$INSTDIR\webizen-os-shell.exe" "" "$INSTDIR\assets\webizen-os-shell.ico" 0

  WriteUninstaller "$INSTDIR\Uninstall-Webizen-OS-Shell.exe"

  WriteRegStr HKCU "Software\Webizen\OS-Shell" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "DisplayName" "Webizen OS-Shell"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "DisplayVersion" "${{PRODUCT_VERSION}}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "Publisher" "Timothy Charles Holborn / Webizen"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "DisplayIcon" "$INSTDIR\assets\webizen-os-shell.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "UninstallString" '"$INSTDIR\Uninstall-Webizen-OS-Shell.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "QuietUninstallString" '"$INSTDIR\Uninstall-Webizen-OS-Shell.exe" /S'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "NoRepair" 1
  ${{GetSize}} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell" "EstimatedSize" "$0"
SectionEnd

Section "Uninstall"
  IfFileExists "$INSTDIR\qualia-cli.exe" 0 +2
    nsExec::ExecToLog '"$INSTDIR\qualia-cli.exe" daemon stop'

  Delete "$INSTDIR\webizen-os-shell.exe"
  Delete "$INSTDIR\webizen-os-shell.exe.new"
  Delete "$INSTDIR\webizen-os-shell.exe.prev"
  Delete "$INSTDIR\webizen-hostd.exe"
  Delete "$INSTDIR\synth.exe"
  Delete "$INSTDIR\synth-mcp.exe"
  Delete "$INSTDIR\qualia-cli.exe"
  Delete "$INSTDIR\LICENSE-BOUNDARY.md"
  Delete "$INSTDIR\README-CLIENT-OS.txt"
  Delete "$INSTDIR\guest-bundle-manifest.json"
  Delete "$INSTDIR\Uninstall-Webizen-OS-Shell.exe"
  RMDir /r "$INSTDIR\assets"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\Webizen OS-Shell\Webizen OS-Shell.lnk"
  Delete "$SMPROGRAMS\Webizen OS-Shell\Webizen AI Synth Studio.lnk"
  Delete "$SMPROGRAMS\Webizen OS-Shell\Uninstall Webizen OS-Shell.lnk"
  RMDir "$SMPROGRAMS\Webizen OS-Shell"
  Delete "$DESKTOP\Webizen OS-Shell.lnk"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WebizenOSShell"
  DeleteRegKey HKCU "Software\Webizen\OS-Shell"
  ; Note: User Sanctuary storage in $LOCALAPPDATA\Webizen\storage is preserved on uninstall.
SectionEnd
"#
    )
}

fn to_four_part_vi_version(version: &str) -> String {
    let mut parts = [0u16; 4];
    for (idx, seg) in version.split(['.', '-', '~']).take(4).enumerate() {
        let digits: String = seg.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<u16>() {
            parts[idx] = n;
        }
    }
    format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3])
}

pub fn render_linux_desktop_entry(version: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name=Webizen OS-Shell\n\
         GenericName=Human-Centric Spatial Shell & Synth Workbench\n\
         Comment=Webizen OS-Shell {version} (Aether Native + Etalon GPU + QualiaDB)\n\
         Exec=webizen-os-shell\n\
         Icon=webizen-os-shell\n\
         Terminal=false\n\
         Categories=Network;Graphics;Development;Office;\n\
         StartupNotify=true\n"
    )
}

pub fn render_linux_systemd_user_service() -> &'static str {
    "[Unit]\n\
     Description=QualiaDB Client-OS Guest Loopback Sidecar (:4242)\n\
     After=default.target\n\n\
     [Service]\n\
     Type=simple\n\
     Environment=QUALIA_STORAGE_PATH=%h/.local/share/webizen/storage\n\
     Environment=QUALIA_DATA_DIR=%h/.local/share/webizen/storage\n\
     ExecStart=%h/.local/opt/webizen-os-shell/bin/qualia-cli daemon --dev --port 4242\n\
     Restart=on-failure\n\
     RestartSec=3\n\n\
     [Install]\n\
     WantedBy=default.target\n"
}

pub fn render_linux_install_script(version: &str) -> String {
    format!(
        r#"#!/usr/bin/env bash
set -euo pipefail

SRC_DIR="$(cd "$(dirname "$0")" && pwd)"
PREFIX="${{HOME}}/.local/opt/webizen-os-shell"
STORAGE="${{XDG_DATA_HOME:-$HOME/.local/share}}/webizen/storage"

mkdir -p "$PREFIX/bin" "$PREFIX/share/webizen-os-shell/assets" \
  "$HOME/.local/bin" "$HOME/.local/share/applications" \
  "$HOME/.local/share/icons/hicolor/256x256/apps" \
  "$HOME/.config/systemd/user" "$STORAGE/Qapps" "$STORAGE/trust"

for b in webizen-os-shell webizen-hostd qualia-cli synth synth-mcp; do
  if [ -f "$SRC_DIR/bin/$b" ]; then
    install -m 0755 "$SRC_DIR/bin/$b" "$PREFIX/bin/$b"
  fi
done
cp -r "$SRC_DIR/share/webizen-os-shell/assets/." "$PREFIX/share/webizen-os-shell/assets/"
install -m 0644 "$SRC_DIR/LICENSE-BOUNDARY.md" "$PREFIX/LICENSE-BOUNDARY.md"
install -m 0644 "$SRC_DIR/README-CLIENT-OS.txt" "$PREFIX/README-CLIENT-OS.txt"
install -m 0644 "$SRC_DIR/guest-bundle-manifest.json" "$PREFIX/guest-bundle-manifest.json"
install -m 0755 "$SRC_DIR/uninstall-guest-linux.sh" "$PREFIX/uninstall-guest-linux.sh"

install -m 0644 "$SRC_DIR/share/icons/hicolor/256x256/apps/webizen-os-shell.png" \
  "$HOME/.local/share/icons/hicolor/256x256/apps/webizen-os-shell.png"
sed "s|^Exec=webizen-os-shell$|Exec=$PREFIX/bin/webizen-os-shell|" \
  "$SRC_DIR/share/applications/org.webizen.os-shell.desktop" \
  > "$HOME/.local/share/applications/org.webizen.os-shell.desktop"
install -m 0644 "$SRC_DIR/systemd-user/qualiadb-guest.service" \
  "$HOME/.config/systemd/user/qualiadb-guest.service"

if [ -x "$PREFIX/bin/webizen-os-shell" ]; then
  ln -sf "$PREFIX/bin/webizen-os-shell" "$HOME/.local/bin/webizen-os-shell"
fi
if command -v systemctl >/dev/null 2>&1; then
  systemctl --user daemon-reload || true
fi
echo "Installed Webizen OS-Shell {version} (Client-OS Guest) into $PREFIX"
echo "Sanctuary storage initialized at $STORAGE"
"#
    )
}

pub fn render_linux_uninstall_script() -> &'static str {
    r#"#!/usr/bin/env bash
set -euo pipefail

PREFIX="${HOME}/.local/opt/webizen-os-shell"
if command -v systemctl >/dev/null 2>&1; then
  systemctl --user disable --now qualiadb-guest.service >/dev/null 2>&1 || true
fi
if [ -x "$PREFIX/bin/qualia-cli" ]; then
  "$PREFIX/bin/qualia-cli" daemon stop >/dev/null 2>&1 || true
fi
rm -rf "$PREFIX"
rm -f "$HOME/.local/bin/webizen-os-shell" \
  "$HOME/.local/share/applications/org.webizen.os-shell.desktop" \
  "$HOME/.local/share/icons/hicolor/256x256/apps/webizen-os-shell.png" \
  "$HOME/.config/systemd/user/qualiadb-guest.service"
echo "Removed Webizen OS-Shell Client-OS Guest. Sanctuary storage preserved."
"#
}

pub fn render_linux_self_extracting_header(version: &str) -> String {
    format!(
        "#!/usr/bin/env bash\n\
         # Webizen OS-Shell {version} Linux Client-OS Guest Self-Extracting Installer\n\
         set -euo pipefail\n\
         ARCHIVE_LINE=$(awk '/^__ARCHIVE_BELOW__$/ {{print NR + 1; exit 0}}' \"$0\")\n\
         TMP_DIR=\"$(mktemp -d)\"\n\
         trap 'rm -rf \"$TMP_DIR\"' EXIT\n\
         tail -n +\"$ARCHIVE_LINE\" \"$0\" | tar -xzf - -C \"$TMP_DIR\"\n\
         exec bash \"$TMP_DIR/install-guest-linux.sh\" \"$@\"\n\
         exit 0\n\
         __ARCHIVE_BELOW__\n"
    )
}

pub fn render_macos_info_plist(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>webizen-os-shell-launcher</string>
  <key>CFBundleIdentifier</key>
  <string>org.webizen.os-shell</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Webizen OS-Shell</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>{version}</string>
  <key>CFBundleVersion</key>
  <string>{version}</string>
  <key>CFBundleIconFile</key>
  <string>webizen-os-shell.png</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
"#
    )
}

pub fn render_macos_launcher() -> &'static str {
    r#"#!/usr/bin/env bash
set -euo pipefail
MACOS_DIR="$(cd "$(dirname "$0")" && pwd)"
export WEBIZEN_SKU="guest"
export WEBIZEN_INSTALL_ROOT="$MACOS_DIR"
export WEBIZEN_ASSETS_DIR="$MACOS_DIR/../Resources/assets"
exec "$MACOS_DIR/webizen-os-shell" "$@"
"#
}

pub fn render_macos_launchd_plist() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>org.webizen.qualiadb-guest</string>
  <key>ProgramArguments</key>
  <array>
    <string>__APP_MACOS__/qualia-cli</string>
    <string>daemon</string>
    <string>--dev</string>
    <string>--port</string>
    <string>4242</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>QUALIA_STORAGE_PATH</key>
    <string>__STORAGE__</string>
    <key>QUALIA_DATA_DIR</key>
    <string>__STORAGE__</string>
  </dict>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
</dict>
</plist>
"#
}

pub fn render_macos_install_command(version: &str) -> String {
    format!(
        r#"#!/usr/bin/env bash
set -euo pipefail
SRC_DIR="$(cd "$(dirname "$0")" && pwd)"
APP_DEST="$HOME/Applications/Webizen OS-Shell.app"
STORAGE="$HOME/Library/Application Support/Webizen/storage"
LAUNCH_AGENTS="$HOME/Library/LaunchAgents"

mkdir -p "$HOME/Applications" "$LAUNCH_AGENTS" "$STORAGE/Qapps" "$STORAGE/trust"
rm -rf "$APP_DEST"
cp -R "$SRC_DIR/Webizen OS-Shell.app" "$APP_DEST"
sed -e "s|__APP_MACOS__|$APP_DEST/Contents/MacOS|g" \
    -e "s|__STORAGE__|$STORAGE|g" \
    "$SRC_DIR/org.webizen.qualiadb-guest.plist" \
    > "$LAUNCH_AGENTS/org.webizen.qualiadb-guest.plist"
echo "Installed Webizen OS-Shell {version} to $APP_DEST"
echo "Sanctuary storage initialized at $STORAGE"
"#
    )
}

pub fn render_macos_uninstall_command() -> &'static str {
    r#"#!/usr/bin/env bash
set -euo pipefail
PLIST="$HOME/Library/LaunchAgents/org.webizen.qualiadb-guest.plist"
APP_DEST="$HOME/Applications/Webizen OS-Shell.app"
if [ -f "$PLIST" ]; then
  launchctl unload "$PLIST" >/dev/null 2>&1 || true
  rm -f "$PLIST"
fi
if [ -x "$APP_DEST/Contents/MacOS/qualia-cli" ]; then
  "$APP_DEST/Contents/MacOS/qualia-cli" daemon stop >/dev/null 2>&1 || true
fi
rm -rf "$APP_DEST"
echo "Removed Webizen OS-Shell.app. Sanctuary storage preserved."
"#
}
