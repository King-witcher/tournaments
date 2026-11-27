//! O cursor das páginas: o último evento da página (data e id, a ordem da
//! lista) como `<microssegundos desde 1970>-<id>`, opaco para o front. O
//! Postgres guarda microssegundos, então a data volta exata.

use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub at: DateTime<Utc>,
    pub id: i64,
}

impl Cursor {
    pub fn encode(self) -> String {
        format!("{}-{}", self.at.timestamp_micros(), self.id)
    }

    /// `None` para o que não saiu de `encode`.
    pub fn decode(text: &str) -> Option<Self> {
        let (micros, id) = text.split_once('-')?;
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(micros) || !digits(id) {
            return None;
        }
        Some(Self {
            at: DateTime::from_timestamp_micros(micros.parse().ok()?)?,
            id: id.parse().ok()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let at = DateTime::parse_from_rfc3339("2026-11-27T12:34:56.789012Z")
            .unwrap()
            .to_utc();
        let cursor = Cursor { at, id: 42 };
        assert_eq!(cursor.encode(), "1795782896789012-42");
        assert_eq!(Cursor::decode(&cursor.encode()), Some(cursor));
    }

    #[test]
    fn rejects_anything_else() {
        for text in [
            "",
            "1-",
            "-1",
            "a-1",
            "1-b",
            "1-2-3",
            "+1-2",
            "1-+2",
            "99999999999999999999-1",
        ] {
            assert_eq!(Cursor::decode(text), None, "{text}");
        }
    }
}
