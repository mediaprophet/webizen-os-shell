// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Deterministic multi-size Webizen teal/obsidian Command-Orb `.ico` and `.png` icon generator.

use flate2::{write::ZlibEncoder, Compression};
use std::io::Write;

const ICON_SIZES: [u32; 4] = [16, 32, 48, 256];
const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Generate deterministic multi-size (`16x16`, `32x32`, `48x48`, `256x256` PNG-in-ICO) bytes
/// for the Webizen teal/obsidian 8-Sector Command-Orb application icon.
pub fn generate_command_orb_ico_bytes() -> Result<Vec<u8>, String> {
    generate_tinted_app_ico_bytes((47, 214, 186))
}

/// Generate a distinct luminous multi-size `.ico` icon tinted with an app's accent color.
pub fn generate_tinted_app_ico_bytes(accent_rgb: (u8, u8, u8)) -> Result<Vec<u8>, String> {
    let mut png_entries = Vec::with_capacity(ICON_SIZES.len());
    for size in ICON_SIZES {
        let mut rgba = render_command_orb_rgba(size);
        let (ar, ag, ab) = (
            accent_rgb.0 as f32 / 255.0,
            accent_rgb.1 as f32 / 255.0,
            accent_rgb.2 as f32 / 255.0,
        );
        for px in rgba.chunks_exact_mut(4) {
            if px[3] > 0 {
                // Preserve dark obsidian base; retint luminous teal ring & core toward app accent.
                let lum = (px[0] as f32 * 0.25 + px[1] as f32 * 0.55 + px[2] as f32 * 0.20) / 255.0;
                if lum > 0.22 {
                    let boost = (lum * 1.15).clamp(0.0, 1.0);
                    px[0] = (ar * boost * 255.0).round().clamp(0.0, 255.0) as u8;
                    px[1] = (ag * boost * 255.0).round().clamp(0.0, 255.0) as u8;
                    px[2] = (ab * boost * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        let png = encode_rgba_png(size, size, &rgba)?;
        png_entries.push((size, png));
    }

    let count = png_entries.len();
    let header_bytes = 6usize;
    let dir_entry_bytes = 16usize;
    let mut offset = header_bytes + count * dir_entry_bytes;
    let total_len: usize = offset + png_entries.iter().map(|(_, p)| p.len()).sum::<usize>();

    let mut ico = Vec::with_capacity(total_len);
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(count as u16).to_le_bytes());

    for (size, png) in &png_entries {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0u8); // color palette count
        ico.push(0u8); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // color planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += png.len();
    }

    for (_, png) in &png_entries {
        ico.extend_from_slice(png);
    }

    Ok(ico)
}

/// Generate a standalone `256x256` RGBA PNG icon for Linux (`hicolor`) and macOS bundles.
pub fn generate_command_orb_png_256() -> Result<Vec<u8>, String> {
    let rgba = render_command_orb_rgba(256);
    encode_rgba_png(256, 256, &rgba)
}

fn render_command_orb_rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let inv = 2.0 / (size as f64);
    const SUB: usize = 4;
    const INV_SUB: f64 = 1.0 / (SUB as f64);
    const WEIGHT: f64 = 1.0 / ((SUB * SUB) as f64);

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f64; 4];
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let px = (x as f64 + (sx as f64 + 0.5) * INV_SUB) * inv - 1.0;
                    let py = (y as f64 + (sy as f64 + 0.5) * INV_SUB) * inv - 1.0;
                    let sample = sample_command_orb(px, py);
                    acc[0] += sample[0] * WEIGHT;
                    acc[1] += sample[1] * WEIGHT;
                    acc[2] += sample[2] * WEIGHT;
                    acc[3] += sample[3] * WEIGHT;
                }
            }
            let idx = ((y * size + x) * 4) as usize;
            let a = acc[3].clamp(0.0, 1.0);
            if a > 1e-6 {
                out[idx] = ((acc[0] / a) * 255.0).round().clamp(0.0, 255.0) as u8;
                out[idx + 1] = ((acc[1] / a) * 255.0).round().clamp(0.0, 255.0) as u8;
                out[idx + 2] = ((acc[2] / a) * 255.0).round().clamp(0.0, 255.0) as u8;
                out[idx + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Premultiplied `[r, g, b, a]` sample in `[0, 1]` at normalized `[-1, 1]` coordinates.
fn sample_command_orb(nx: f64, ny: f64) -> [f64; 4] {
    let r = (nx * nx + ny * ny).sqrt();
    if r > 0.94 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let theta = ny.atan2(nx);
    let sector_pulse = (theta * 8.0).cos();

    // Base obsidian disc (#0b1118 -> #162634).
    let radial_mix = (1.0 - r / 0.94).clamp(0.0, 1.0);
    let mut rgb = [
        0.043 + 0.043 * radial_mix,
        0.067 + 0.082 * radial_mix,
        0.094 + 0.110 * radial_mix,
    ];

    // Subtle 8-sector spoke filaments between core and ring.
    if (0.45..0.72).contains(&r) && sector_pulse > 0.965 {
        rgb = [0.16, 0.56, 0.54];
    }

    // Outer teal 8-sector Command-Orb ring (#2fe0c8 with brighter sector nodes).
    if (0.71..=0.86).contains(&r) {
        let sector_notch = sector_pulse > 0.88;
        if sector_notch {
            rgb = [0.46, 0.96, 0.89];
        } else if (theta * 8.0 + std::f64::consts::FRAC_PI_8).cos() < -0.92 {
            rgb = [0.08, 0.24, 0.28];
        } else {
            rgb = [0.184, 0.878, 0.784];
        }
    }

    // Inner obsidian halo separation ring around core.
    if (0.43..0.52).contains(&r) {
        rgb = [0.035, 0.055, 0.082];
    }

    // Inner Command-Orb core (#2fe0c8 -> #52b2fa with soft specular highlight).
    if r < 0.43 {
        let core_t = (r / 0.43).clamp(0.0, 1.0);
        let dx = nx + 0.13;
        let dy = ny + 0.13;
        let spec = (1.0 - ((dx * dx + dy * dy).sqrt() / 0.34).clamp(0.0, 1.0)).powf(2.0);
        rgb = [
            0.184 * (1.0 - core_t) + 0.14 * core_t + 0.58 * spec,
            0.878 * (1.0 - core_t) + 0.58 * core_t + 0.12 * spec,
            0.784 * (1.0 - core_t) + 0.88 * core_t + 0.16 * spec,
        ];
    }

    [rgb[0].clamp(0.0, 1.0), rgb[1].clamp(0.0, 1.0), rgb[2].clamp(0.0, 1.0), 1.0]
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let expected = (width as usize) * (height as usize) * 4;
    if rgba.len() != expected {
        return Err("RGBA buffer length does not match PNG dimensions".into());
    }

    let mut raw = Vec::with_capacity((height as usize) * ((width as usize) * 4 + 1));
    let row_bytes = (width as usize) * 4;
    for y in 0..(height as usize) {
        raw.push(0u8); // filter type 0 (None)
        let start = y * row_bytes;
        raw.extend_from_slice(&rgba[start..start + row_bytes]);
    }

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(&raw)
        .map_err(|e| format!("PNG zlib write failed: {e}"))?;
    let idat = encoder
        .finish()
        .map_err(|e| format!("PNG zlib finish failed: {e}"))?;

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // color type RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace

    let mut out = Vec::with_capacity(8 + 25 + idat.len() + 12 + 12);
    out.extend_from_slice(&PNG_MAGIC);
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &idat);
    write_png_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32_ieee(kind, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32_ieee(kind: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data.iter()) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_deterministic_multi_size_png_in_ico() {
        let a = generate_command_orb_ico_bytes().expect("ico bytes");
        let b = generate_command_orb_ico_bytes().expect("ico bytes");
        assert_eq!(a, b);
        assert_eq!(&a[0..6], &[0, 0, 1, 0, 4, 0]);

        let expected_dims = [16u8, 32u8, 48u8, 0u8];
        for (idx, expected_dim) in expected_dims.iter().enumerate() {
            let entry = &a[6 + idx * 16..6 + (idx + 1) * 16];
            assert_eq!(entry[0], *expected_dim);
            assert_eq!(entry[1], *expected_dim);
            let len = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let off = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
            let payload = &a[off..off + len];
            assert_eq!(&payload[..8], &PNG_MAGIC);
            assert_eq!(&payload[payload.len() - 8..], b"IEND\xaeB`\x82");
        }

        let png256 = generate_command_orb_png_256().expect("256px png");
        assert_eq!(&png256[..8], &PNG_MAGIC);
    }
}
