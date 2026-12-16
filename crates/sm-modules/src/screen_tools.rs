use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
    pub relative_luminance: f64,
    pub contrast_on_white: f64,
    pub contrast_on_black: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContrastReport {
    pub fg_hex: String,
    pub bg_hex: String,
    pub ratio: f64,
    pub aa_normal: bool,
    pub aa_large: bool,
    pub aaa_normal: bool,
    pub aaa_large: bool,
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn parse_hex_color(input: &str) -> Result<ParsedColor> {
    let cleaned = input.trim().trim_start_matches('#');
    let expanded = if cleaned.len() == 3 {
        cleaned
            .chars()
            .flat_map(|c| [c, c])
            .collect::<String>()
    } else {
        cleaned.to_string()
    };
    if expanded.len() != 6 {
        return Err(anyhow!("Expected #RRGGBB or #RGB hex color, got '{}'", input));
    }
    let r = u8::from_str_radix(&expanded[0..2], 16)?;
    let g = u8::from_str_radix(&expanded[2..4], 16)?;
    let b = u8::from_str_radix(&expanded[4..6], 16)?;

    let rf = r as f64 / 255.0;
    let gf = g as f64 / 255.0;
    let bf = b as f64 / 255.0;

    // HSL
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;
    let d = max - min;
    let (h, s) = if d.abs() < 1e-9 {
        (0.0, 0.0)
    } else {
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - rf).abs() < 1e-9 {
            (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
        } else if (max - gf).abs() < 1e-9 {
            (bf - rf) / d + 2.0
        } else {
            (rf - gf) / d + 4.0
        };
        h *= 60.0;
        (h, s)
    };

    // Linear RGB -> OKLab -> OKLCH (Björn Ottosson exact matrices)
    let rl = srgb_to_linear(rf);
    let gl = srgb_to_linear(gf);
    let bl = srgb_to_linear(bf);

    let l_ = (0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl).cbrt();
    let m_ = (0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl).cbrt();
    let s_ = (0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl).cbrt();

    let ok_l = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_;
    let ok_a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
    let ok_b = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;

    let ok_c = (ok_a * ok_a + ok_b * ok_b).sqrt();
    let mut ok_h = ok_b.atan2(ok_a).to_degrees();
    if ok_h < 0.0 {
        ok_h += 360.0;
    }

    let lum = 0.2126 * rl + 0.7152 * gl + 0.0722 * bl;
    let contrast_white = ((1.05 / (lum + 0.05)) * 100.0).round() / 100.0;
    let contrast_black = (((lum + 0.05) / 0.05) * 100.0).round() / 100.0;

    Ok(ParsedColor {
        r,
        g,
        b,
        hex: format!("#{:02X}{:02X}{:02X}", r, g, b),
        rgb: format!("rgb({}, {}, {})", r, g, b),
        hsl: format!(
            "hsl({:.0}, {:.0}%, {:.0}%)",
            h.round(),
            (s * 100.0).round(),
            (l * 100.0).round()
        ),
        oklch: format!("oklch({:.3} {:.3} {:.1})", ok_l, ok_c, ok_h),
        relative_luminance: (lum * 10000.0).round() / 10000.0,
        contrast_on_white: contrast_white,
        contrast_on_black: contrast_black,
    })
}

pub fn wcag_contrast(fg_hex: &str, bg_hex: &str) -> Result<ContrastReport> {
    let fg = parse_hex_color(fg_hex)?;
    let bg = parse_hex_color(bg_hex)?;
    let l1 = fg.relative_luminance.max(bg.relative_luminance);
    let l2 = fg.relative_luminance.min(bg.relative_luminance);
    let ratio = (((l1 + 0.05) / (l2 + 0.05)) * 100.0).round() / 100.0;

    Ok(ContrastReport {
        fg_hex: fg.hex,
        bg_hex: bg.hex,
        ratio,
        aa_normal: ratio >= 4.5,
        aa_large: ratio >= 3.0,
        aaa_normal: ratio >= 7.0,
        aaa_large: ratio >= 4.5,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_conversion_and_wcag_ratio() {
        let report = wcag_contrast("#000000", "#FFFFFF").unwrap();
        assert!((report.ratio - 21.0).abs() < 0.05);
        assert!(report.aaa_normal);

        let blue = parse_hex_color("#007AFF").unwrap();
        assert_eq!(blue.hex, "#007AFF");
        assert!(blue.oklch.starts_with("oklch("));
    }
}
