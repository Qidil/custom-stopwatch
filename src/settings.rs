//! Model **Settings** murni: label, aset, warna, dan layout tersimpan.

use std::path::Path;

use crate::layout::{Element, Layout, Rect};

pub const SCHEMA_VERSION: u32 = 2;
pub const DEFAULT_LABEL: &str = "Stopwatch";

const DEFAULT_TEXT: u32 = 0xf2f4f8;
const DEFAULT_START: u32 = 0x15803d;
const DEFAULT_PAUSE: u32 = 0xb45309;
const DEFAULT_RESET: u32 = 0xb91c1c;
const DEFAULT_SPLIT: u32 = 0x0369a1;

/// Isi `settings.json` pada **Portable Data Folder**.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub schema_version: u32,
    label: String,
    /// Path **Custom Font** relatif terhadap folder `data\`, atau `None` untuk font bawaan.
    font: Option<String>,
    /// Path **Background** relatif terhadap folder `data\`, atau `None` untuk canvas fallback.
    background: Option<String>,
    colors: [u32; 6],
    layout: Layout,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            label: DEFAULT_LABEL.to_string(),
            font: None,
            background: None,
            colors: [
                DEFAULT_TEXT,
                DEFAULT_TEXT,
                DEFAULT_START,
                DEFAULT_PAUSE,
                DEFAULT_RESET,
                DEFAULT_SPLIT,
            ],
            layout: Layout::default(),
        }
    }
}

impl Settings {
    /// Baca JSON. Berkas korup atau field tidak valid menghasilkan default, bukan error.
    pub fn from_json(text: &str) -> Self {
        let Some(JsonValue::Object(fields)) = JsonParser::new(text).parse() else {
            return Self::default();
        };
        let Some(JsonValue::Number(version)) = field(&fields, "schema_version") else {
            return Self::default();
        };
        let Some(label) = string_field(&fields, "label") else {
            return Self::default();
        };
        let font = optional_path(&fields, "font", is_font_relative_path);
        let Some(font) = font else {
            return Self::default();
        };

        if *version == 1.0 {
            return Self {
                label: single_line(label),
                font,
                ..Self::default()
            };
        }
        if *version != f64::from(SCHEMA_VERSION) {
            return Self::default();
        }

        let Some(background) = optional_path(&fields, "background", is_background_relative_path)
        else {
            return Self::default();
        };
        let Some(JsonValue::Object(colors)) = field(&fields, "colors") else {
            return Self::default();
        };
        let Some(colors) = Element::ALL
            .iter()
            .map(|element| string_field(colors, element.key()).and_then(parse_hex))
            .collect::<Option<Vec<_>>>()
        else {
            return Self::default();
        };
        let Some(JsonValue::Object(layout)) = field(&fields, "layout") else {
            return Self::default();
        };
        let Some(layout) = Element::ALL
            .iter()
            .map(|element| rect_field(layout, element.key()))
            .collect::<Option<Vec<_>>>()
        else {
            return Self::default();
        };

        let mut settings = Self {
            schema_version: SCHEMA_VERSION,
            label: single_line(label),
            font,
            background,
            colors: colors.try_into().expect("enam warna"),
            layout: Layout::default(),
        };
        for (element, rect) in Element::ALL.into_iter().zip(layout) {
            *settings.layout.rect_mut(element) = rect;
        }
        settings
    }

    pub fn to_json(&self) -> String {
        let colors = Element::ALL
            .iter()
            .map(|element| {
                format!(
                    "{}:{}",
                    json_string(element.key()),
                    json_string(&format!("#{:06X}", self.color(*element)))
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let layout = Element::ALL
            .iter()
            .map(|element| {
                let rect = self.layout.rect(*element);
                format!(
                    "{}:{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
                    json_string(element.key()),
                    rect.x,
                    rect.y,
                    rect.width,
                    rect.height
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"schema_version\":{},\"label\":{},\"font\":{},\"background\":{},\"colors\":{{{colors}}},\"layout\":{{{layout}}}}}\n",
            self.schema_version,
            json_string(&self.label),
            optional_json(self.font.as_deref()),
            optional_json(self.background.as_deref()),
        )
    }

    /// **Label** selalu satu baris; newline dari paste dibuang.
    pub fn set_label(&mut self, label: &str) {
        self.label = single_line(label);
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn font(&self) -> Option<&str> {
        self.font.as_deref()
    }

    /// Path di luar `fonts\` ditolak tanpa mengubah pilihan aktif.
    pub fn set_font(&mut self, relative: Option<&str>) -> Result<(), &'static str> {
        if relative.is_some_and(|path| !is_font_relative_path(path)) {
            return Err("path font harus menunjuk berkas TTF/OTF di folder fonts");
        }
        self.font = relative.map(str::to_string);
        Ok(())
    }

    pub fn background(&self) -> Option<&str> {
        self.background.as_deref()
    }

    pub fn set_background(&mut self, relative: Option<&str>) -> Result<(), &'static str> {
        if relative.is_some_and(|path| !is_background_relative_path(path)) {
            return Err("path background harus menunjuk berkas PNG/JPG/JPEG di folder backgrounds");
        }
        self.background = relative.map(str::to_string);
        Ok(())
    }

    pub fn color(&self, element: Element) -> u32 {
        self.colors[element.index()]
    }

    pub fn set_color(&mut self, element: Element, hex: &str) -> Result<(), &'static str> {
        let color = parse_hex(hex).ok_or("warna harus berformat #RRGGBB")?;
        self.colors[element.index()] = color;
        Ok(())
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn layout_mut(&mut self) -> &mut Layout {
        &mut self.layout
    }

    pub fn reset_layout(&mut self) {
        self.layout = Layout::default();
    }
}

fn single_line(text: &str) -> String {
    text.replace(['\n', '\r'], "")
}

/// Ekstensi font yang didukung.
pub fn is_font_file_name(name: &str) -> bool {
    has_extension(name, &["ttf", "otf"])
}

/// Ekstensi gambar yang didukung.
pub fn is_background_file_name(name: &str) -> bool {
    has_extension(name, &["png", "jpg", "jpeg"])
}

fn has_extension(name: &str, supported: &[&str]) -> bool {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            supported
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
        })
}

fn is_direct_relative_path(path: &str, directory: &str, supported: fn(&str) -> bool) -> bool {
    path.strip_prefix(directory)
        .and_then(|file| file.strip_prefix('/'))
        .is_some_and(|file| {
            !file.is_empty()
                && !file.contains(['/', '\\'])
                && !matches!(file, "." | "..")
                && supported(file)
        })
}

/// Path font harus menunjuk langsung ke berkas TTF/OTF di `fonts\`.
pub fn is_font_relative_path(path: &str) -> bool {
    is_direct_relative_path(path, "fonts", is_font_file_name)
}

/// Path background harus menunjuk langsung ke berkas PNG/JPG/JPEG di `backgrounds\`.
pub fn is_background_relative_path(path: &str) -> bool {
    is_direct_relative_path(path, "backgrounds", is_background_file_name)
}

/// Validasi warna heksadesimal ketat `#RRGGBB`.
pub fn parse_hex(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(digits, 16).ok())
        .flatten()
}

fn field<'a>(fields: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    fields
        .iter()
        .find_map(|(name, value)| (name == key).then_some(value))
}

fn string_field<'a>(fields: &'a [(String, JsonValue)], key: &str) -> Option<&'a str> {
    match field(fields, key)? {
        JsonValue::String(value) => Some(value),
        _ => None,
    }
}

fn optional_path(
    fields: &[(String, JsonValue)],
    key: &str,
    valid: fn(&str) -> bool,
) -> Option<Option<String>> {
    match field(fields, key) {
        None | Some(JsonValue::Null) => Some(None),
        Some(JsonValue::String(path)) if valid(path) => Some(Some(path.clone())),
        _ => None,
    }
}

fn number_field(fields: &[(String, JsonValue)], key: &str) -> Option<f32> {
    match field(fields, key)? {
        JsonValue::Number(value) if value.is_finite() && *value >= 0.0 => Some(*value as f32),
        _ => None,
    }
}

fn rect_field(fields: &[(String, JsonValue)], key: &str) -> Option<Rect> {
    let JsonValue::Object(rect) = field(fields, key)? else {
        return None;
    };
    Some(Rect {
        x: number_field(rect, "x")?,
        y: number_field(rect, "y")?,
        width: number_field(rect, "width")?,
        height: number_field(rect, "height")?,
    })
}

fn optional_json(value: Option<&str>) -> String {
    value.map_or("null".to_string(), json_string)
}

fn json_string(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len() + 2);
    escaped.push('"');
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", u32::from(character)));
            }
            character => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

#[derive(Debug, PartialEq)]
enum JsonValue {
    Null,
    Number(f64),
    String(String),
    /// Nilai JSON valid yang tidak dipakai schema; field schema tetap menolaknya.
    Other,
    Object(Vec<(String, JsonValue)>),
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> JsonParser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            position: 0,
        }
    }

    fn parse(mut self) -> Option<JsonValue> {
        let value = self.value()?;
        self.whitespace();
        (self.position == self.bytes.len()).then_some(value)
    }

    fn value(&mut self) -> Option<JsonValue> {
        self.whitespace();
        match self.bytes.get(self.position)? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(JsonValue::String),
            b'n' => self.literal(b"null", JsonValue::Null),
            b't' => self.literal(b"true", JsonValue::Other),
            b'f' => self.literal(b"false", JsonValue::Other),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn object(&mut self) -> Option<JsonValue> {
        self.position += 1;
        let mut fields = Vec::new();
        self.whitespace();
        if self.bytes.get(self.position) == Some(&b'}') {
            self.position += 1;
            return Some(JsonValue::Object(fields));
        }
        loop {
            let key = self.string()?;
            if fields.iter().any(|(existing, _)| existing == &key) {
                return None;
            }
            self.whitespace();
            if self.bytes.get(self.position) != Some(&b':') {
                return None;
            }
            self.position += 1;
            fields.push((key, self.value()?));
            self.whitespace();
            match self.bytes.get(self.position)? {
                b',' => {
                    self.position += 1;
                    self.whitespace();
                    if self.bytes.get(self.position) == Some(&b'}') {
                        return None;
                    }
                }
                b'}' => {
                    self.position += 1;
                    return Some(JsonValue::Object(fields));
                }
                _ => return None,
            }
        }
    }

    fn array(&mut self) -> Option<JsonValue> {
        self.position += 1;
        loop {
            self.whitespace();
            if self.bytes.get(self.position) == Some(&b']') {
                self.position += 1;
                return Some(JsonValue::Other);
            }
            self.value()?;
            self.whitespace();
            match self.bytes.get(self.position)? {
                b',' => self.position += 1,
                b']' => {}
                _ => return None,
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.bytes.get(self.position) != Some(&b'"') {
            return None;
        }
        self.position += 1;
        let mut text = String::new();
        loop {
            let byte = *self.bytes.get(self.position)?;
            self.position += 1;
            match byte {
                b'"' => return Some(text),
                b'\\' => text.push_str(&self.escape()?),
                byte if byte < 0x20 => return None,
                byte => {
                    let width = match byte {
                        0x00..=0x7f => 1,
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        0xf0..=0xf7 => 4,
                        _ => return None,
                    };
                    let start = self.position - 1;
                    self.position = start + width;
                    text.push_str(std::str::from_utf8(self.bytes.get(start..self.position)?).ok()?);
                }
            }
        }
    }

    fn escape(&mut self) -> Option<String> {
        let escaped = *self.bytes.get(self.position)?;
        self.position += 1;
        let character = match escaped {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.unicode_escape(),
            _ => return None,
        };
        Some(character.to_string())
    }

    fn unicode_escape(&mut self) -> Option<String> {
        let first = self.hex_u16()?;
        if !(0xd800..0xdc00).contains(&first) {
            return char::from_u32(u32::from(first)).map(|character| character.to_string());
        }
        if self.bytes.get(self.position..self.position + 2) != Some(b"\\u") {
            return None;
        }
        self.position += 2;
        let second = self.hex_u16()?;
        if !(0xdc00..0xe000).contains(&second) {
            return None;
        }
        let scalar = 0x10000 + ((u32::from(first) - 0xd800) << 10) + u32::from(second) - 0xdc00;
        char::from_u32(scalar).map(|character| character.to_string())
    }

    fn hex_u16(&mut self) -> Option<u16> {
        let digits = std::str::from_utf8(self.bytes.get(self.position..self.position + 4)?).ok()?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        self.position += 4;
        u16::from_str_radix(digits, 16).ok()
    }

    fn number(&mut self) -> Option<JsonValue> {
        let start = self.position;
        if self.bytes.get(self.position) == Some(&b'-') {
            self.position += 1;
        }
        let digits = self.position;
        while self
            .bytes
            .get(self.position)
            .is_some_and(u8::is_ascii_digit)
        {
            self.position += 1;
        }
        if self.position == digits {
            return None;
        }
        if self.bytes.get(self.position) == Some(&b'.') {
            self.position += 1;
            let fraction = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == fraction {
                return None;
            }
        }
        if matches!(self.bytes.get(self.position), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.bytes.get(self.position), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let exponent = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == exponent {
                return None;
            }
        }
        std::str::from_utf8(self.bytes.get(start..self.position)?)
            .ok()?
            .parse()
            .ok()
            .map(JsonValue::Number)
    }

    fn literal(&mut self, literal: &[u8], value: JsonValue) -> Option<JsonValue> {
        self.bytes
            .get(self.position..self.position + literal.len())
            .filter(|candidate| *candidate == literal)?;
        self.position += literal.len();
        Some(value)
    }

    fn whitespace(&mut self) {
        while self
            .bytes
            .get(self.position)
            .is_some_and(|byte| matches!(byte, b' ' | b'\n' | b'\r' | b'\t'))
        {
            self.position += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_match_the_product_defaults() {
        let settings = Settings::default();
        assert_eq!(settings.schema_version, SCHEMA_VERSION);
        assert_eq!(settings.label(), "Stopwatch");
        assert_eq!(settings.font(), None);
        assert_eq!(settings.background(), None);
        assert_eq!(settings.color(Element::Start), DEFAULT_START);
        assert_eq!(settings.layout(), &Layout::default());
    }

    #[test]
    fn json_round_trip_keeps_every_setting() {
        let mut settings = Settings::default();
        settings.set_label("Sesi \"latihan\"\\");
        settings.set_font(Some("fonts/Latin Modern.otf")).unwrap();
        settings
            .set_background(Some("backgrounds/latihan.png"))
            .unwrap();
        settings.set_color(Element::Timer, "#abcdef").unwrap();
        settings.layout_mut().timer.x = 12.5;

        assert_eq!(Settings::from_json(&settings.to_json()), settings);
    }

    #[test]
    fn schema_one_keeps_label_and_font() {
        let settings =
            Settings::from_json(r#"{"schema_version":1,"label":"Sesi","font":"fonts/a.ttf"}"#);

        assert_eq!(settings.label(), "Sesi");
        assert_eq!(settings.font(), Some("fonts/a.ttf"));
        assert_eq!(settings.layout(), &Layout::default());
    }

    #[test]
    fn corrupt_or_invalid_settings_fall_back_to_defaults() {
        for text in [
            "{bukan json",
            "[]",
            "",
            "{}",
            "null",
            r#"{"schema_version":2,"label":"x"}"#,
            r#"{"schema_version":2,"label":"x","font":null,"background":null,"colors":{},"layout":{}}"#,
            r#"{"schema_version":2,"label":"x","font":null,"background":"../a.png","colors":{},"layout":{}}"#,
        ] {
            assert_eq!(Settings::from_json(text), Settings::default(), "{text}");
        }
    }

    #[test]
    fn strict_hex_and_asset_boundaries_are_enforced() {
        assert_eq!(parse_hex("#0F1115"), Some(0x0f1115));
        for invalid in ["0f1115", "#fff", "#ggg", "#0f11155"] {
            assert_eq!(parse_hex(invalid), None, "{invalid}");
        }
        assert!(is_font_relative_path("fonts/a.TTF"));
        assert!(!is_font_relative_path("fonts/sub/a.ttf"));
        assert!(is_background_relative_path("backgrounds/a.jpeg"));
        assert!(!is_background_relative_path("backgrounds/a.gif"));
    }

    #[test]
    fn label_newlines_are_dropped() {
        let mut settings = Settings::default();
        settings.set_label("satu\ndua");
        assert_eq!(settings.label(), "satudua");
    }
}
