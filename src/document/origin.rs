//! Keep the action that created a mark separate from the reader that supplied
//! its text. A category, a later edit or a model settings change is neither.
use super::*;
use crate::ai::Profile;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    Automatic,
    Selection,
    Box,
    BoxOcr,
    Search,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reader {
    Plain,
    Pdf,
    Tesseract,
    Ink {
        profile: Option<Profile>,
        trocr: bool,
        glm: bool,
    },
}

impl Reader {
    pub fn ink(self) -> bool {
        matches!(self, Self::Ink { .. })
    }

    pub fn description(self) -> String {
        match self {
            Self::Plain => tr("Platte tekst", "Plain text").into(),
            Self::Pdf => tr("PDF-tekstlaag", "PDF text layer").into(),
            Self::Tesseract => "Tesseract OCR".into(),
            Self::Ink {
                profile,
                trocr,
                glm,
            } => {
                let mut name = match profile {
                    Some(Profile::Fast) => "PP-OCRv6 Small",
                    Some(_) => "PP-OCRv6 Medium",
                    None if trocr => "TrOCR",
                    None => tr("Handschrift", "Handwriting"),
                }
                .to_owned();
                if trocr && profile.is_some() {
                    name.push_str(" + TrOCR");
                }
                if glm {
                    name.push_str(tr(
                        " · gecontroleerd met GLM-OCR",
                        " · checked with GLM-OCR",
                    ));
                }
                name
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Origin {
    pub method: Method,
    pub reader: Reader,
}

impl Origin {
    pub fn is_box(self) -> bool {
        matches!(self.method, Method::Box | Method::BoxOcr)
    }
    pub fn ink(self) -> bool {
        !self.is_box() && self.reader.ink()
    }
    pub fn description(self) -> String {
        let action = match self.method {
            Method::Automatic if self.ink() => tr(
                "Automatisch herkend handschrift",
                "Automatically recognized handwriting",
            ),
            Method::Automatic => tr(
                "Automatisch gedetecteerde tekst",
                "Automatically detected text",
            ),
            Method::Selection if self.ink() => tr(
                "Handmatig geselecteerd handschrift",
                "Manually selected handwriting",
            ),
            Method::Selection => tr("Handmatig geselecteerde tekst", "Manually selected text"),
            Method::Box => return tr("Handmatig getekend vlak", "Manually drawn box").into(),
            Method::BoxOcr => tr(
                "Handmatig getekend vlak met OCR",
                "Manually drawn box with OCR",
            ),
            Method::Search if self.ink() => {
                tr("Handschrift via zoekfunctie", "Handwriting added by search")
            }
            Method::Search => tr("Tekst via zoekfunctie", "Text added by search"),
        };
        format!("{action} · {}", self.reader.description())
    }

    pub fn heading(self, adding: bool) -> &'static str {
        match self.method {
            Method::BoxOcr => tr("OCR-tekst bewerken", "Edit OCR text"),
            Method::Box => tr("Tekenvlak bewerken", "Edit drawn box"),
            _ if adding && self.ink() => tr("Handschrift toevoegen", "Add handwriting"),
            _ if adding => tr("Tekst toevoegen", "Add text"),
            Method::Automatic if self.ink() => tr(
                "Herkend handschrift bewerken",
                "Edit recognized handwriting",
            ),
            Method::Automatic => tr("Gedetecteerde tekst bewerken", "Edit detected text"),
            _ if self.ink() => tr("Handschriftselectie bewerken", "Edit handwriting selection"),
            _ => tr("Tekstselectie bewerken", "Edit text selection"),
        }
    }
}

impl Page {
    pub(super) fn reader(&self, offset: usize) -> Reader {
        if let Some((_, reader)) = self
            .ink_readers
            .iter()
            .find(|(range, _)| range.contains(&offset))
        {
            return *reader;
        }
        if self.handwriting || self.handwriting_start.is_some_and(|start| offset >= start) {
            Reader::Ink {
                profile: None,
                trocr: false,
                glm: false,
            }
        } else if self.tesseract_start.is_some_and(|start| offset >= start) {
            Reader::Tesseract
        } else if self.glyphs.is_empty() {
            Reader::Plain
        } else {
            Reader::Pdf
        }
    }

    pub(super) fn corrected(value: String, area: Rect, reader: Reader) -> Self {
        let mut p = Self::handwritten(value, area);
        p.ink_readers.push((0..p.text.len(), reader));
        p
    }
}
