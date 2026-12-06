use crate::capture::CapturedFrame;

#[derive(Debug, Clone)]
pub struct OcrLineBox {
    pub text: String,
    /// Coordinates normalized [0.0, 1.0] within the captured ROI frame
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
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
        .WriteBytes(&frame.bgra)
        .map_err(|e| format!("DataWriter::WriteBytes failed: {e}"))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("DataWriter::DetachBuffer failed: {e}"))?;

    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        frame.width as i32,
        frame.height as i32,
    )
    .map_err(|e| format!("SoftwareBitmap::CreateCopyFromBuffer failed: {e}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OcrEngine::RecognizeAsync failed: {e}"))?
        .get()
        .map_err(|e| format!("OcrEngine recognition future failed: {e}"))?;

    let lines = result.Lines().map_err(|e| format!("OCR Lines failed: {e}"))?;
    let line_count = lines.Size().unwrap_or(0);
    let fw = frame.width as f64;
    let fh = frame.height as f64;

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
