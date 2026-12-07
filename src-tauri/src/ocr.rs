use crate::capture::{upscale_bgra_2x, CapturedFrame};

#[derive(Debug, Clone)]
pub struct OcrLineBox {
    pub text: String,
    /// Coordinates normalized [0.0, 1.0] within the captured ROI frame
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Cleans OCR wrapping, stray spaces around punctuation, and hyphenations before translating.
pub fn clean_ocr_text(raw: &str) -> String {
    let mut out = raw
        .replace("- ", "")
        .replace("-\n", "")
        .replace('\n', " ")
        .replace("  ", " ");
    for pat in [" ,", " .", " ?", " !", " :", " ;"] {
        let fixed = pat.trim_start();
        out = out.replace(pat, fixed);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn contains_cyrillic(s: &str) -> bool {
    s.chars()
        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

fn contains_cjk_or_hangul(s: &str) -> bool {
    s.chars().any(|c| {
        ('\u{3040}'..='\u{30FF}').contains(&c) // Hiragana + Katakana
            || ('\u{4E00}'..='\u{9FFF}').contains(&c) // CJK Unified Ideographs
            || ('\u{AC00}'..='\u{D7AF}').contains(&c) // Hangul
    })
}

fn is_ascii_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Detects corrupted OCR artifacts where Cyrillic or UI icons were misread by an English OCR model
/// (e.g. "6b1CTPb1i", "Tpee", "OHa", "BCé", "cepÆæ", "Uoey'MeHT", "cnmn").
fn looks_like_ocr_gibberish(s: &str) -> bool {
    // English game text does not contain non-ASCII Latin ligatures/diacritics like æ, Æ, é, œ
    if s.chars().any(|c| c.is_alphabetic() && !c.is_ascii_alphabetic()) {
        return true;
    }

    let words: Vec<&str> = s.split_whitespace().collect();
    if words.is_empty() {
        return true;
    }

    let mut suspicious_words = 0usize;
    let mut alpha_words = 0usize;

    for w in &words {
        let trimmed = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        if trimmed.chars().count() < 2 {
            continue;
        }
        let has_alpha = trimmed.chars().any(|c| c.is_ascii_alphabetic());
        if !has_alpha {
            continue;
        }
        alpha_words += 1;

        let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
        let lower_count = trimmed.chars().filter(|c| c.is_ascii_lowercase()).count();
        let upper_count = trimmed.chars().filter(|c| c.is_ascii_uppercase()).count();
        let upper_inside = trimmed
            .chars()
            .skip(1)
            .filter(|c| c.is_ascii_uppercase())
            .count();

        // Digits embedded inside letters (e.g. "6b1CTPb1i", "MecT0", "eu.4")
        if has_digit && lower_count > 0 {
            suspicious_words += 1;
            continue;
        }

        // Mixed internal capitals typical of Cyrillic-as-Latin OCR ("OHa", "BCé", "nonHOM", "Uoey'MeHT")
        if upper_inside > 0 && lower_count > 0 && (upper_count >= 2 || trimmed.contains('\'')) {
            suspicious_words += 1;
            continue;
        }

        // Consonant-only 4+ letter tokens like "cnmn", "ecnvl", "strng" (unless all-caps acronym)
        let letters_only: String = trimmed.chars().filter(|c| c.is_ascii_alphabetic()).collect();
        if letters_only.len() >= 4 && lower_count > 0 && !letters_only.chars().any(is_ascii_vowel) {
            suspicious_words += 1;
            continue;
        }
    }

    if alpha_words == 0 {
        return true;
    }

    // Reject if >= 35% of alphabetic words look like OCR noise
    suspicious_words * 3 >= alpha_words && suspicious_words >= 1
}

/// Filters out OS numbers, already-translated Russian UI, and OCR noise.
pub fn is_meaningful_game_text(text: &str, source_lang: &str, target_lang: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.chars().count() < 4 {
        return false;
    }

    // Never re-translate text that is already in Cyrillic when target is Russian/Ukrainian
    if (target_lang.starts_with("ru") || target_lang.starts_with("uk")) && contains_cyrillic(trimmed)
    {
        return false;
    }

    let sl = source_lang.to_lowercase();
    if sl.starts_with("ja") || sl.starts_with("zh") || sl.starts_with("ko") {
        return contains_cjk_or_hangul(trimmed);
    }

    let ascii_letters = trimmed.chars().filter(|c| c.is_ascii_alphabetic()).count();
    let total_non_ws = trimmed.chars().filter(|c| !c.is_whitespace()).count();
    if total_non_ws == 0 || ascii_letters < 3 {
        return false;
    }
    if (ascii_letters as f64 / total_non_ws as f64) < 0.50 {
        return false;
    }

    if sl.starts_with("en") && looks_like_ocr_gibberish(trimmed) {
        return false;
    }

    true
}

/// Merges vertically adjacent OCR lines that belong to the same paragraph/tooltip
/// so AR mode renders clean unified blocks instead of overlapping per-line pills.
pub fn merge_ar_lines(mut lines: Vec<OcrLineBox>) -> Vec<OcrLineBox> {
    if lines.len() <= 1 {
        return lines;
    }
    lines.sort_by(|a, b| {
        a.y.partial_cmp(&b.y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut merged: Vec<OcrLineBox> = Vec::with_capacity(lines.len());
    for line in lines {
        if let Some(prev) = merged.last_mut() {
            let prev_bottom = prev.y + prev.height;
            let gap_y = line.y - prev_bottom;
            let avg_h = (prev.height + line.height) * 0.5;

            let horiz_overlap = line.x < (prev.x + prev.width + 0.06)
                && (line.x + line.width) > (prev.x - 0.06);
            let close_left = (line.x - prev.x).abs() < 0.08;

            if gap_y >= -avg_h * 0.35 && gap_y <= avg_h * 0.95 && (horiz_overlap || close_left) {
                let new_x = prev.x.min(line.x);
                let new_y = prev.y.min(line.y);
                let new_right = (prev.x + prev.width).max(line.x + line.width);
                let new_bottom = prev_bottom.max(line.y + line.height);

                prev.text.push(' ');
                prev.text.push_str(&line.text);
                prev.text = clean_ocr_text(&prev.text);
                prev.x = new_x;
                prev.y = new_y;
                prev.width = (new_right - new_x).clamp(0.02, 1.0);
                prev.height = (new_bottom - new_y).clamp(0.02, 1.0);
                continue;
            }
        }
        merged.push(line);
    }
    merged
}

#[cfg(windows)]
pub fn recognize_frame(frame: &CapturedFrame, lang_tag: &str) -> Result<Vec<OcrLineBox>, String> {
    use windows::core::HSTRING;
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;

    if frame.width == 0 || frame.height == 0 || frame.bgra.is_empty() {
        return Ok(vec![]);
    }

    // Upscale 2x so small or stylized game fonts are recognized cleanly by WinRT OCR
    let upscaled = upscale_bgra_2x(frame);
    let target_frame = &upscaled;

    let engine = if lang_tag.is_empty() || lang_tag.eq_ignore_ascii_case("auto") {
        OcrEngine::TryCreateFromUserProfileLanguages()
            .map_err(|e| format!("Failed to initialize WinRT OCR from user profile: {e}"))?
    } else {
        let lang = Language::CreateLanguage(&HSTRING::from(lang_tag))
            .map_err(|e| format!("Invalid OCR language '{lang_tag}': {e}"))?;
        if OcrEngine::IsLanguageSupported(&lang).unwrap_or(false) {
            OcrEngine::TryCreateFromLanguage(&lang)
                .map_err(|e| format!("Failed to create OCR engine for '{lang_tag}': {e}"))?
        } else {
            OcrEngine::TryCreateFromUserProfileLanguages().map_err(|e| {
                format!(
                    "OCR language '{lang_tag}' is not installed in Windows Language Pack, and fallback failed: {e}"
                )
            })?
        }
    };

    let writer = DataWriter::new().map_err(|e| format!("DataWriter::new failed: {e}"))?;
    writer
        .WriteBytes(&target_frame.bgra)
        .map_err(|e| format!("DataWriter::WriteBytes failed: {e}"))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("DataWriter::DetachBuffer failed: {e}"))?;

    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        target_frame.width as i32,
        target_frame.height as i32,
    )
    .map_err(|e| format!("SoftwareBitmap::CreateCopyFromBuffer failed: {e}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OcrEngine::RecognizeAsync failed: {e}"))?
        .get()
        .map_err(|e| format!("OcrEngine recognition future failed: {e}"))?;

    let lines = result.Lines().map_err(|e| format!("OCR Lines failed: {e}"))?;
    let line_count = lines.Size().unwrap_or(0);
    let fw = target_frame.width as f64;
    let fh = target_frame.height as f64;

    let mut out = Vec::with_capacity(line_count as usize);
    for idx in 0..line_count {
        let Ok(line) = lines.GetAt(idx) else {
            continue;
        };
        let text = line
            .Text()
            .map(|s| s.to_string())
            .unwrap_or_default()
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }

        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = 0.0_f64;
        let mut max_y = 0.0_f64;

        if let Ok(words) = line.Words() {
            let word_count = words.Size().unwrap_or(0);
            for w_idx in 0..word_count {
                if let Ok(word) = words.GetAt(w_idx) {
                    if let Ok(rect) = word.BoundingRect() {
                        min_x = min_x.min(rect.X as f64);
                        min_y = min_y.min(rect.Y as f64);
                        max_x = max_x.max((rect.X + rect.Width) as f64);
                        max_y = max_y.max((rect.Y + rect.Height) as f64);
                    }
                }
            }
        }

        if min_x == f64::MAX || max_x <= min_x || max_y <= min_y {
            min_x = 0.0;
            min_y = 0.0;
            max_x = fw;
            max_y = fh * 0.2;
        }

        out.push(OcrLineBox {
            text,
            x: (min_x / fw).clamp(0.0, 1.0),
            y: (min_y / fh).clamp(0.0, 1.0),
            width: ((max_x - min_x) / fw).clamp(0.02, 1.0),
            height: ((max_y - min_y) / fh).clamp(0.02, 1.0),
        });
    }

    Ok(out)
}

#[cfg(not(windows))]
pub fn recognize_frame(_frame: &CapturedFrame, _lang_tag: &str) -> Result<Vec<OcrLineBox>, String> {
    Err("WinRT OCR is only available on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_cyrillic_and_ocr_gibberish() {
        assert!(!is_meaningful_game_text("Привет мир", "en-US", "ru"));
        assert!(!is_meaningful_game_text("6b1CTPb1i CTaoT", "en-US", "ru"));
        assert!(!is_meaningful_game_text("Veyra B Tpee, ecnvl OHa eu.4é", "en-US", "ru"));
        assert!(!is_meaningful_game_text("nonHOM cepÆæ cnmN BCé", "en-US", "ru"));
        assert!(!is_meaningful_game_text("Bapanmp Uoey'MeHT MicrosoftTM", "en-US", "ru"));
        assert!(!is_meaningful_game_text("604 КБ", "en-US", "ru"));
        assert!(is_meaningful_game_text("Press [E] to open chest", "en-US", "ru"));
        assert!(is_meaningful_game_text("Preview is not available for this file", "en-US", "ru"));
        assert!(is_meaningful_game_text("エル・プサイ・コングルゥ", "ja", "ru"));
    }

    #[test]
    fn merges_adjacent_ar_lines() {
        let lines = vec![
            OcrLineBox {
                text: "Ancient Sword".into(),
                x: 0.1,
                y: 0.2,
                width: 0.2,
                height: 0.04,
            },
            OcrLineBox {
                text: "Deals +15 fire damage".into(),
                x: 0.1,
                y: 0.25,
                width: 0.28,
                height: 0.04,
            },
        ];
        let merged = merge_ar_lines(lines);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].text, "Ancient Sword Deals +15 fire damage");
    }
}
