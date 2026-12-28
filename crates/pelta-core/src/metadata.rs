//! Optional `ComicInfo.xml` metadata embedded in comic archives.

use quick_xml::events::Event;
use quick_xml::reader::Reader;

/// Bibliographic fields parsed from a `ComicInfo.xml` document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComicMetadata {
    /// Issue title.
    pub title: Option<String>,
    /// Series name.
    pub series: Option<String>,
    /// Issue number as stored in the XML (`Number`).
    pub issue_number: Option<String>,
    /// Volume identifier.
    pub volume: Option<String>,
    /// Writer credit.
    pub writer: Option<String>,
    /// Penciller credit.
    pub penciller: Option<String>,
    /// Publication year.
    pub year: Option<i32>,
}

impl ComicMetadata {
    fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.series.is_none()
            && self.issue_number.is_none()
            && self.volume.is_none()
            && self.writer.is_none()
            && self.penciller.is_none()
            && self.year.is_none()
    }
}

/// Parse `ComicInfo.xml` bytes.
///
/// Tag names are matched case-insensitively. Text is trimmed. Unknown tags
/// are ignored. Returns `None` when `xml` is empty, malformed, or contains
/// none of the recognized fields.
#[must_use]
pub fn parse_comic_info_xml(xml: &[u8]) -> Option<ComicMetadata> {
    if xml.iter().all(u8::is_ascii_whitespace) {
        return None;
    }

    let mut reader = Reader::from_reader(xml);
    reader.config_mut().trim_text(true);

    let mut meta = ComicMetadata::default();
    let mut current: Option<String> = None;
    let mut saw_element = false;
    let mut depth = 0_i32;

    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => {
                saw_element = true;
                depth = depth.saturating_add(1);
                current = local_tag_name(tag.local_name().as_ref());
            }
            Ok(Event::Empty(_)) => {
                saw_element = true;
                current = None;
            }
            Ok(Event::Text(text)) => {
                if let Some(tag) = current.as_deref() {
                    if let Ok(decoded) = text.decode() {
                        assign_field(&mut meta, tag, decoded.trim());
                    }
                }
            }
            Ok(Event::CData(text)) => {
                if let Some(tag) = current.as_deref() {
                    if let Ok(decoded) = text.decode() {
                        assign_field(&mut meta, tag, decoded.trim());
                    }
                }
            }
            Ok(Event::End(_)) => {
                depth = depth.saturating_sub(1);
                current = None;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return None,
        }
    }

    if depth != 0 || !saw_element || meta.is_empty() {
        None
    } else {
        Some(meta)
    }
}

fn local_tag_name(raw: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(raw).ok()?;
    Some(name.to_ascii_lowercase())
}

fn assign_field(meta: &mut ComicMetadata, tag: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    match tag {
        "title" => meta.title = Some(value.to_owned()),
        "series" => meta.series = Some(value.to_owned()),
        "number" => meta.issue_number = Some(value.to_owned()),
        "volume" => meta.volume = Some(value.to_owned()),
        "writer" => meta.writer = Some(value.to_owned()),
        "penciller" => meta.penciller = Some(value.to_owned()),
        "year" => {
            if let Ok(year) = value.parse::<i32>() {
                meta.year = Some(year);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_comic_info() {
        let xml = r#"<?xml version="1.0"?>
<ComicInfo>
  <Title>  Os Náufragos do Espaço </Title>
  <Series>Colonização</Series>
  <Number>1</Number>
  <Volume>1</Volume>
  <Writer>Someone</Writer>
  <Penciller>Artist</Penciller>
  <Year>2018</Year>
  <Unknown>ignored</Unknown>
</ComicInfo>"#;
        let meta = parse_comic_info_xml(xml.as_bytes()).expect("valid xml");
        assert_eq!(meta.title.as_deref(), Some("Os Náufragos do Espaço"));
        assert_eq!(meta.series.as_deref(), Some("Colonização"));
        assert_eq!(meta.issue_number.as_deref(), Some("1"));
        assert_eq!(meta.volume.as_deref(), Some("1"));
        assert_eq!(meta.writer.as_deref(), Some("Someone"));
        assert_eq!(meta.penciller.as_deref(), Some("Artist"));
        assert_eq!(meta.year, Some(2018));
    }

    #[test]
    fn parses_partial_and_case_insensitive_tags() {
        let xml = br"<ComicInfo><SERIES>Saga</SERIES><writer>Brian</writer></ComicInfo>";
        let meta = parse_comic_info_xml(xml).expect("partial xml");
        assert_eq!(meta.series.as_deref(), Some("Saga"));
        assert_eq!(meta.writer.as_deref(), Some("Brian"));
        assert_eq!(meta.title, None);
        assert_eq!(meta.year, None);
    }

    #[test]
    fn malformed_or_empty_xml_returns_none() {
        assert_eq!(parse_comic_info_xml(b""), None);
        assert_eq!(parse_comic_info_xml(b"   \n"), None);
        assert_eq!(parse_comic_info_xml(b"<ComicInfo><Title>Broken"), None);
        assert_eq!(
            parse_comic_info_xml(b"<ComicInfo><Unknown>x</Unknown></ComicInfo>"),
            None
        );
    }
}
