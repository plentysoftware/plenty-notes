//! A note's own Export (⋮ › Export): Markdown (the note as it is; with photos or files, a .zip of the note and its
//! files laid out so the links still work), plain text (just the words), or PDF (formatted, with its photos, on A4
//! pages: Plenty Core's `plenty-pdf`). A locked note leaves unsealed only from here, after the warning. File names
//! come from the title.
//!
//! ```
//! use notes::export::{make, Format};
//! let out = make(Format::Text, "Shopping", "- [ ] **milk**", &|_| None).unwrap();
//! assert_eq!((out.name.as_str(), out.mime), ("Shopping.txt", "text/plain"));
//! assert_eq!(out.bytes, "Shopping\n\n☐ milk".as_bytes());
//! ```

use std::io::{self, Cursor, Write};

use crate::names::file_name;
use crate::text::{linked, plain, ATTACHMENTS};
use crate::words::w;

/// What to export as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Markdown (.md), or a .zip with its files.
    Markdown,
    /// Plain text (.txt).
    Text,
    /// PDF.
    Pdf,
}

impl Format {
    /// Its words and line in the Export picker (the handover's §5.7).
    pub fn words(self) -> (String, String) {
        match self {
            Format::Markdown => (
                "Markdown (.md)".into(),
                "The note as it is. With photos or files, a .zip of the note and its files.".into(),
            ),
            Format::Pdf => (
                "PDF".into(),
                "Formatted, with its photos, on A4 pages.".into(),
            ),
            Format::Text => (
                "Plain text (.txt)".into(),
                "Just the words, the Markdown marks taken out.".into(),
            ),
        }
    }
}

/// An exported file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Out {
    /// Its name.
    pub name: String,
    /// Its kind.
    pub mime: &'static str,
    /// What's in it.
    pub bytes: Vec<u8>,
}

/// A file name from a note's title with this ending.
pub fn out_name(title: &str, ext: &str) -> String {
    let base = file_name(title);
    format!("{}.{ext}", base.strip_suffix(".md").unwrap_or(&base))
}

/// The words before a locked note leaves the app, and its button.
pub fn locked_warning() -> (String, String) {
    (
        "This note is locked, but what leaves the app isn't: anyone with the copy can read it."
            .into(),
        "Send it anyway".into(),
    )
}

/// The note as a file. `text` is its text (opened, if locked); `file` reads one of its photos or files (opened
/// too). PDF is made by the app with Plenty Core's writer ([`Format::Pdf`] here is an error).
pub fn make(
    format: Format,
    title: &str,
    text: &str,
    file: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> io::Result<Out> {
    match format {
        Format::Markdown => {
            let names = linked(text);
            if names.is_empty() {
                return Ok(Out {
                    name: out_name(title, "md"),
                    mime: "text/markdown",
                    bytes: text.as_bytes().to_vec(),
                });
            }
            let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            let err = |e: zip::result::ZipError| io::Error::other(e.to_string());
            z.start_file(out_name(title, "md"), opts).map_err(err)?;
            z.write_all(text.as_bytes())?;
            for n in names {
                if let Some(b) = file(&n) {
                    z.start_file(format!("{ATTACHMENTS}/{n}"), opts)
                        .map_err(err)?;
                    z.write_all(&b)?;
                }
            }
            Ok(Out {
                name: out_name(title, "zip"),
                mime: "application/zip",
                bytes: z.finish().map_err(err)?.into_inner(),
            })
        }
        Format::Text => Ok(Out {
            name: out_name(title, "txt"),
            mime: "text/plain",
            bytes: format!("{title}\n\n{}", plain(text)).into_bytes(),
        }),
        Format::Pdf => Err(io::Error::other(w("notes_cant_save"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_alone_or_with_its_files() {
        let md = make(Format::Markdown, "Trip: Bali", "plain", &|_| None).unwrap();
        assert_eq!(
            (md.name.as_str(), md.bytes.as_slice()),
            ("Trip  Bali.md", b"plain".as_slice())
        );
        let text = "![m](.attachments/map.png) [📎 gone.pdf](.attachments/gone.pdf)";
        let z = make(Format::Markdown, "Trip", text, &|n| {
            (n == "map.png").then(|| b"MAP".to_vec())
        })
        .unwrap();
        assert_eq!((z.name.as_str(), z.mime), ("Trip.zip", "application/zip"));
        let mut a = zip::ZipArchive::new(Cursor::new(z.bytes)).unwrap();
        let names: Vec<String> = (0..a.len())
            .map(|i| a.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        assert_eq!(names, ["Trip.md", ".attachments/map.png"]);
        assert!(make(Format::Pdf, "x", "y", &|_| None).is_err());
        assert_eq!(Format::Pdf.words().0, "PDF");
        assert!(locked_warning().0.starts_with("This note is locked"));
    }
}
