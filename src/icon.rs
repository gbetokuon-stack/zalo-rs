/// Generates a crisp 64x64 RGBA icon for the window & system tray.
/// When `unread` is true, renders a coral-red notification dot in the top-right corner.
pub fn generate_rgba_icon(size: u32, unread: bool) -> Vec<u8> {
    let mut data = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32 + 0.5) / s;
            let fy = (y as f32 + 0.5) / s;

            // Squircle signed distance around center (0.5, 0.5)
            let dx = (fx - 0.5).abs() * 2.15;
            let dy = (fy - 0.5).abs() * 2.15;
            let sq = dx.powi(4) + dy.powi(4);

            let mut r = 0.0f32;
            let mut g = 0.0f32;
            let mut b = 0.0f32;
            let mut a = 0.0f32;

            if sq <= 1.0 {
                // Smooth edge antialiasing
                let edge = ((1.0 - sq) * 14.0).clamp(0.0, 1.0);
                // Gradient from Discord Blurple (#5865F2) to Zalo Blue (#0068FF)
                let t = (fx * 0.55 + fy * 0.45).clamp(0.0, 1.0);
                r = 88.0 * (1.0 - t) + 0.0 * t;
                g = 101.0 * (1.0 - t) + 128.0 * t;
                b = 242.0 * (1.0 - t) + 255.0 * t;
                a = edge;

                // Stylized white "Z" glyph inside [0.27..0.73]
                let in_top = fy >= 0.27 && fy <= 0.37 && fx >= 0.28 && fx <= 0.72;
                let in_bot = fy >= 0.63 && fy <= 0.73 && fx >= 0.28 && fx <= 0.72;
                let diag_x = 0.72 - (fy - 0.27) / (0.73 - 0.27) * (0.72 - 0.28);
                let in_diag = fy >= 0.28 && fy <= 0.72 && (fx - diag_x).abs() <= 0.065;

                if in_top || in_bot || in_diag {
                    r = 255.0;
                    g = 255.0;
                    b = 255.0;
                }
            }

            // Unread notification badge in top-right
            if unread {
                let bx = fx - 0.80;
                let by = fy - 0.20;
                let dist = (bx * bx + by * by).sqrt();
                if dist <= 0.16 {
                    let badge_alpha = ((0.16 - dist) * 40.0).clamp(0.0, 1.0);
                    r = r * (1.0 - badge_alpha) + 242.0 * badge_alpha;
                    g = g * (1.0 - badge_alpha) + 63.0 * badge_alpha;
                    b = b * (1.0 - badge_alpha) + 67.0 * badge_alpha;
                    a = a.max(badge_alpha);
                }
            }

            let idx = ((y * size + x) * 4) as usize;
            data[idx] = r.round().clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            data[idx + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    data
}

/// Generates an ARGB32 icon (network byte order) used by Linux StatusNotifierItem (ksni).
#[cfg(target_os = "linux")]
pub fn generate_argb_icon(size: u32, unread: bool) -> Vec<u8> {
    let rgba = generate_rgba_icon(size, unread);
    let mut argb = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        argb.push(px[3]); // A
        argb.push(px[0]); // R
        argb.push(px[1]); // G
        argb.push(px[2]); // B
    }
    argb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_dimensions_match() {
        let rgba = generate_rgba_icon(32, false);
        assert_eq!(rgba.len(), 32 * 32 * 4);
        let unread_rgba = generate_rgba_icon(32, true);
        assert_ne!(rgba, unread_rgba);
    }
}
