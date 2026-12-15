//! A note as a PDF on A4 pages (Export › PDF, and Print through Android's print service): Plenty Core's formatted
//! view's blocks written by `plenty-pdf`, its photos in place (made JPEG, at most 1600 px a side), web pictures as
//! their words only (never fetched).

/// The longest side of a photo in the PDF.
pub const PDF_SIDE: u32 = 1600;

/// The PDF of a note: its title, its text (opened, if locked) and a way to read one of its photos or files by its
/// link (`.attachments/p.jpg`).
pub fn pdf(
    title: &str,
    text: &str,
    file: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    let blocks = plenty_ui::markdown::blocks(text);
    let picture = |src: &str| {
        let name = src.rsplit('/').next().unwrap_or(src);
        let bytes = file(name)?;
        let p = plenty_ui::picture::decode(
            &bytes,
            &plenty_ui::picture::Read {
                max_side: PDF_SIDE,
                upright: true,
            },
        )
        .ok()?;
        let jpeg = p.to_jpeg(85).ok()?;
        Some((jpeg, p.width, p.height))
    };
    let doc = plenty_pdf::document::Doc {
        title: title.to_string(),
        blocks: plenty_ui::markdown::pdf_blocks(&blocks, &picture),
    };
    plenty_pdf::document::write(&doc).map_err(|e| e.words().to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_note_on_paper() {
        let pdf = super::pdf(
            "Weekend",
            "# Weekend\n\n- [x] Book the car\n\n![p](.attachments/none.jpg)",
            &|_| None,
        )
        .unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }
}
