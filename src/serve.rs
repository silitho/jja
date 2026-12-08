//
// jja: swiss army knife for chess file formats
// src/serve.rs: Web application server for accessible text
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Web application server for accessible text.
//!
//! `jja serve` runs a small web application which converts PGN games into accessible text,
//! see the `access` module, for blind and visually impaired players. It is meant to be run
//! behind a reverse proxy such as nginx. The pages, the style sheet included, are embedded
//! in the binary, so no other files are needed.
//!
//! The pages are plain HTML forms which work without JavaScript, and are available in
//! English, German and Turkish. The language of the pages is chosen with the `lang` query
//! parameter, e.g. `/?lang=de`, or else with the `Accept-Language` header of the browser.
//! All links are relative, so the application may be served under a path prefix.
//!
//! The application is split into a part which is independent of the HTTP server,
//! `App::handle`, which maps an `HttpRequest` to an `HttpResponse`, and the glue to the
//! HTTP server, `App::run`. New pages are added to `Route`.

use std::{
    io::{self, Read},
    mem, str,
    sync::Arc,
    thread,
};

use pgn_reader::Reader;
use rayon::prelude::*;
use tiny_http::{Header, Method, Server};

use crate::{
    access::{Language, TextFormat, LANGUAGES, TEXT_FORMATS},
    built_info,
    pgngame::{PgnGame, PgnGameReader},
};

/// Configuration of the web application.
#[derive(Clone, Debug)]
pub struct ServeConfig {
    /// Maximum size of a request body in bytes.
    pub max_size: usize,
    /// Log each request to standard error.
    pub verbose: bool,
}

/// Method of an HTTP request, as far as the application distinguishes methods.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HttpMethod {
    /// GET.
    Get,
    /// HEAD, answered like GET, the HTTP server drops the body.
    Head,
    /// POST.
    Post,
    /// Any other method.
    Other,
}

/// An HTTP request.
#[derive(Clone, Debug)]
pub struct HttpRequest {
    /// The method.
    pub method: HttpMethod,
    /// The request target, the path with an optional query, e.g. `/?lang=de`.
    pub url: String,
    /// The header fields in order.
    pub headers: Vec<(String, String)>,
    /// The body, `None` if it is larger than `ServeConfig::max_size`.
    pub body: Option<Vec<u8>>,
}

impl HttpRequest {
    /// Returns the value of the first header field with the given name, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(field, _)| field.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Returns the path of the request target without the query.
    pub fn path(&self) -> &str {
        self.url.split(['?', '#']).next().unwrap_or_default()
    }

    /// Returns the value of the first query parameter with the given name.
    ///
    /// Values are not percent-decoded, the application only uses plain ASCII values.
    pub fn query(&self, name: &str) -> Option<&str> {
        let (_, query) = self.url.split_once('?')?;
        let query = query.split('#').next().unwrap_or_default();
        query
            .split('&')
            .filter_map(|pair| pair.split_once('=').or(Some((pair, ""))))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    }
}

/// An HTTP response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// The status code.
    pub status: u16,
    /// The header fields in order.
    pub headers: Vec<(&'static str, String)>,
    /// The body.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Creates a response with the given status, content type and body.
    fn new(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        HttpResponse {
            status,
            headers: vec![("Content-Type", content_type.to_string())],
            body,
        }
    }

    /// Creates an HTML response.
    fn html(status: u16, html: String) -> Self {
        Self::new(status, "text/html; charset=utf-8", html.into_bytes())
    }

    /// Returns the value of the first header field with the given name, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(field, _)| field.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// Header fields of every response.
///
/// The pages need nothing but the style sheet of the application, the forms are only sent
/// to the application, and the pages may not be framed.
const SECURITY_HEADERS: [(&str, &str); 4] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
];

/// A page of the application.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Route {
    /// The start page with the form, `/`.
    Index,
    /// The style sheet, `/style.css`.
    Style,
    /// The conversion of the form, `/convert`.
    Convert,
}

impl Route {
    /// Returns the page of a path.
    fn from_path(path: &str) -> Option<Self> {
        match path {
            "/" => Some(Route::Index),
            "/style.css" => Some(Route::Style),
            "/convert" => Some(Route::Convert),
            _ => None,
        }
    }

    /// Returns the methods allowed for the page, as in the `Allow` header field.
    fn allow(&self) -> &'static str {
        match self {
            Route::Index | Route::Style => "GET, HEAD",
            Route::Convert => "POST",
        }
    }

    /// Returns true if the method is allowed for the page.
    fn allows(&self, method: HttpMethod) -> bool {
        match self {
            Route::Index | Route::Style => matches!(method, HttpMethod::Get | HttpMethod::Head),
            Route::Convert => method == HttpMethod::Post,
        }
    }
}

/// The style sheet of the pages.
///
/// Sizes are relative so the pages scale with the font size of the browser, focus is
/// clearly visible, and the colours follow the colour scheme of the system with a high
/// contrast in both schemes.
const STYLE: &str = r#":root {
  color-scheme: light dark;
  --fg: #111111;
  --bg: #ffffff;
  --muted: #3d3d3d;
  --link: #0645ad;
  --focus: #b35900;
  --error: #a50000;
  --border: #555555;
}
@media (prefers-color-scheme: dark) {
  :root {
    --fg: #f2f2f2;
    --bg: #121212;
    --muted: #cccccc;
    --link: #9cc3ff;
    --focus: #ffb35c;
    --error: #ff8a8a;
    --border: #aaaaaa;
  }
}
* { box-sizing: border-box; }
body {
  margin: 0 auto;
  max-width: 48rem;
  padding: 1rem;
  font-family: system-ui, sans-serif;
  font-size: 1.125rem;
  line-height: 1.5;
  color: var(--fg);
  background: var(--bg);
}
a { color: var(--link); }
a:focus, button:focus, input:focus, textarea:focus {
  outline: 0.2rem solid var(--focus);
  outline-offset: 0.2rem;
}
nav ul { display: flex; flex-wrap: wrap; gap: 1rem; list-style: none; margin: 0; padding: 0; }
nav a[aria-current] { font-weight: bold; text-decoration: none; }
label, legend { font-weight: bold; }
.field, fieldset { margin: 0 0 1.5rem 0; }
fieldset { border: 0.0625rem solid var(--border); padding: 0.75rem 1rem; }
.hint { margin: 0.25rem 0; color: var(--muted); }
.choice { margin: 0.25rem 0; }
.choice label { font-weight: normal; }
input[type="radio"] { width: 1.25rem; height: 1.25rem; vertical-align: middle; }
input[type="file"], textarea { display: block; width: 100%; font: inherit; }
textarea { font-family: ui-monospace, monospace; color: var(--fg); background: var(--bg); }
button { font: inherit; font-weight: bold; padding: 0.5rem 1.5rem; }
.error { border: 0.2rem solid var(--error); padding: 0 1rem; margin: 1rem 0; }
.error h2 { color: var(--error); }
.text { overflow-wrap: anywhere; }
.text div { margin: 0 0 1rem 0; }
.text p { margin: 0; }
footer { margin-top: 2rem; color: var(--muted); }
"#;

/// Words of the pages in a language.
struct Strings {
    /// Name of the language in the language itself.
    name: &'static str,
    /// Title of the application.
    title: &'static str,
    /// Introduction on the start page.
    intro: &'static str,
    /// Label of the navigation between languages.
    language_nav: &'static str,
    /// Label of the file field.
    file_label: &'static str,
    /// Hint of the file field, `{}` is the maximum size.
    file_hint: &'static str,
    /// Label of the text field.
    text_label: &'static str,
    /// Hint of the text field.
    text_hint: &'static str,
    /// Legend of the output formats.
    format_legend: &'static str,
    /// Names of the output formats in the order of `TEXT_FORMATS`.
    formats: [&'static str; 4],
    /// Legend of the kinds of output.
    output_legend: &'static str,
    /// Output on the page.
    output_page: &'static str,
    /// Output as a file.
    output_download: &'static str,
    /// Label of the submit button.
    submit: &'static str,
    /// Template of the number of converted games, `{}` is the number.
    converted: &'static str,
    /// Heading of the problems of a conversion.
    problems_heading: &'static str,
    /// Explanation of the problems of a conversion.
    problems_hint: &'static str,
    /// Template of a game, `{}` is the number of the game.
    game: &'static str,
    /// Note of a skipped game.
    skipped: &'static str,
    /// Heading of the converted text.
    result_heading: &'static str,
    /// Link to convert more games.
    another: &'static str,
    /// Heading of an error.
    error_heading: &'static str,
    /// Error if neither a file nor a text is given.
    no_input: &'static str,
    /// Error if the input has no games.
    no_games: &'static str,
    /// Error if the request is too large, `{}` is the maximum size.
    too_large: &'static str,
    /// Error if the form can not be read.
    bad_request: &'static str,
    /// Error if the PGN can not be read, `{}` is the error.
    read_error: &'static str,
    /// Error if a page does not exist.
    not_found: &'static str,
    /// Error if a page does not support the method.
    method_not_allowed: &'static str,
    /// Link to the start page.
    home: &'static str,
}

const ENGLISH: Strings = Strings {
    name: "English",
    title: "Accessible chess text",
    intro: "Convert chess games in PGN format into text for screen readers, braille displays and text-to-speech.",
    language_nav: "Language",
    file_label: "PGN file",
    file_hint: "Choose a PGN file of at most {} from your device.",
    text_label: "Or paste PGN text",
    text_hint: "Only used if no file is chosen.",
    format_legend: "Output format",
    formats: [
        "English text",
        "German text",
        "Turkish text",
        "Blind Game Notation (BGN)",
    ],
    output_legend: "Result",
    output_page: "Show on this page",
    output_download: "Download as a file",
    submit: "Convert",
    converted: "Games converted: {}.",
    problems_heading: "Problems found",
    problems_hint: "Games with errors were converted up to the error, skipped games are not in the text.",
    game: "Game {}",
    skipped: "skipped",
    result_heading: "Accessible text",
    another: "Convert more games",
    error_heading: "Error",
    no_input: "Choose a PGN file or paste PGN text.",
    no_games: "No games were found in the PGN.",
    too_large: "The upload is larger than {}.",
    bad_request: "The form could not be read, please try again.",
    read_error: "The PGN could not be read: {}.",
    not_found: "This page does not exist.",
    method_not_allowed: "This page does not accept this kind of request.",
    home: "Go to the start page",
};

const GERMAN: Strings = Strings {
    name: "Deutsch",
    title: "Barrierefreier Schachtext",
    intro: "Wandeln Sie Schachpartien im PGN-Format in Text für Screenreader, Braillezeilen und Sprachausgabe um.",
    language_nav: "Sprache",
    file_label: "PGN-Datei",
    file_hint: "Wählen Sie eine PGN-Datei von höchstens {} auf Ihrem Gerät aus.",
    text_label: "Oder PGN-Text einfügen",
    text_hint: "Wird nur verwendet, wenn keine Datei gewählt ist.",
    format_legend: "Ausgabeformat",
    formats: [
        "Englischer Text",
        "Deutscher Text",
        "Türkischer Text",
        "Blind Game Notation (BGN)",
    ],
    output_legend: "Ergebnis",
    output_page: "Auf dieser Seite anzeigen",
    output_download: "Als Datei herunterladen",
    submit: "Umwandeln",
    converted: "Umgewandelte Partien: {}.",
    problems_heading: "Gefundene Probleme",
    problems_hint: "Partien mit Fehlern wurden bis zum Fehler umgewandelt, übersprungene Partien fehlen im Text.",
    game: "Partie {}",
    skipped: "übersprungen",
    result_heading: "Barrierefreier Text",
    another: "Weitere Partien umwandeln",
    error_heading: "Fehler",
    no_input: "Wählen Sie eine PGN-Datei oder fügen Sie PGN-Text ein.",
    no_games: "Im PGN wurden keine Partien gefunden.",
    too_large: "Die hochgeladenen Daten sind größer als {}.",
    bad_request: "Das Formular konnte nicht gelesen werden, bitte versuchen Sie es erneut.",
    read_error: "Das PGN konnte nicht gelesen werden: {}.",
    not_found: "Diese Seite gibt es nicht.",
    method_not_allowed: "Diese Seite unterstützt diese Art von Anfrage nicht.",
    home: "Zur Startseite",
};

const TURKISH: Strings = Strings {
    name: "Türkçe",
    title: "Erişilebilir satranç metni",
    intro: "PGN biçimindeki satranç oyunlarını ekran okuyucu, braille ekran ve sesli okuma için metne dönüştürün.",
    language_nav: "Dil",
    file_label: "PGN dosyası",
    file_hint: "Cihazınızdan en fazla {} boyutunda bir PGN dosyası seçin.",
    text_label: "Ya da PGN metnini yapıştırın",
    text_hint: "Yalnızca dosya seçilmediğinde kullanılır.",
    format_legend: "Çıktı biçimi",
    formats: [
        "İngilizce metin",
        "Almanca metin",
        "Türkçe metin",
        "Blind Game Notation (BGN)",
    ],
    output_legend: "Sonuç",
    output_page: "Bu sayfada göster",
    output_download: "Dosya olarak indir",
    submit: "Dönüştür",
    converted: "Dönüştürülen oyun sayısı: {}.",
    problems_heading: "Bulunan sorunlar",
    problems_hint: "Hatalı oyunlar hataya kadar dönüştürüldü, atlanan oyunlar metinde yer almıyor.",
    game: "Oyun {}",
    skipped: "atlandı",
    result_heading: "Erişilebilir metin",
    another: "Başka oyunları dönüştür",
    error_heading: "Hata",
    no_input: "Bir PGN dosyası seçin ya da PGN metni yapıştırın.",
    no_games: "PGN içinde oyun bulunamadı.",
    too_large: "Yüklenen veri {} boyutundan büyük.",
    bad_request: "Form okunamadı, lütfen yeniden deneyin.",
    read_error: "PGN okunamadı: {}.",
    not_found: "Bu sayfa yok.",
    method_not_allowed: "Bu sayfa bu tür bir isteği kabul etmiyor.",
    home: "Ana sayfaya dön",
};

/// Returns the words of the pages in a language.
fn strings(language: Language) -> &'static Strings {
    match language {
        Language::English => &ENGLISH,
        Language::German => &GERMAN,
        Language::Turkish => &TURKISH,
    }
}

/// Escapes text for HTML content and attribute values.
pub fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// Returns the HTML of a converted game, see `TextFormat::write`.
///
/// The first line, e.g. `Game 1.`, is a heading and each other line is a paragraph, so
/// screen readers move from line to line and from game to game. Lines separated by an
/// empty line are grouped.
pub fn game_html(text: &str) -> String {
    let (heading, text) = text.split_once('\n').unwrap_or((text, ""));
    let mut html = String::with_capacity(text.len() * 2);
    html.push_str(&format!("<h3>{}</h3>\n", escape_html(heading)));
    for block in text.split("\n\n") {
        let mut lines = block
            .lines()
            .filter(|line| !line.trim().is_empty())
            .peekable();
        if lines.peek().is_none() {
            continue;
        }
        html.push_str("<div>\n");
        for line in lines {
            html.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
        html.push_str("</div>\n");
    }
    html
}

/// Returns the preferred supported language of an `Accept-Language` header field, e.g.
/// `tr-TR,tr;q=0.9,en;q=0.8`.
///
/// Of the languages with the highest quality the first one is preferred, languages with
/// the quality zero are not acceptable.
pub fn accept_language(value: &str) -> Option<Language> {
    let mut best: Option<(Language, f32)> = None;
    for range in value.split(',') {
        let mut params = range.split(';');
        let tag = params.next().unwrap_or_default().trim();
        let quality = params
            .filter_map(|param| param.trim().strip_prefix("q="))
            .find_map(|q| q.trim().parse::<f32>().ok())
            .unwrap_or(1.0);
        let Some(language) = Language::from_locale(tag) else {
            continue;
        };
        if quality > 0.0 && best.is_none_or(|(_, best)| quality > best) {
            best = Some((language, quality));
        }
    }
    best.map(|(language, _)| language)
}

/// Splits a header field value into its value and its parameters, e.g.
/// `form-data; name="pgn"; filename="a.pgn"`.
///
/// The value is lower case, the names of the parameters are lower case and quoted values
/// are unquoted. Separators in quoted values are kept. Within quoted values only `\"` is
/// unescaped, browsers do not escape backslashes in file names.
pub fn header_params(value: &str) -> (String, Vec<(String, String)>) {
    let mut segments = Vec::new();
    let mut segment = String::new();
    let mut quoted = false;
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted && chars.peek() == Some(&'"') => {
                segment.push(c);
                segment.push(chars.next().unwrap_or('"'));
            }
            '"' => {
                quoted = !quoted;
                segment.push(c);
            }
            ';' if !quoted => segments.push(mem::take(&mut segment)),
            _ => segment.push(c),
        }
    }
    segments.push(segment);

    let mut segments = segments.into_iter();
    let value = segments
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let params = segments
        .filter_map(|segment| {
            let (name, value) = segment.split_once('=')?;
            let value = value.trim();
            let value = match value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
            {
                Some(value) => value.replace("\\\"", "\""),
                None => value.to_string(),
            };
            Some((name.trim().to_ascii_lowercase(), value))
        })
        .collect();
    (value, params)
}

/// A part of a `multipart/form-data` body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormPart<'a> {
    /// The name of the form field.
    pub name: String,
    /// The file name of a file field.
    pub filename: Option<String>,
    /// The content.
    pub data: &'a [u8],
}

/// Returns the position of the first occurrence of `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Parses a `multipart/form-data` body, see RFC 7578, with the given `Content-Type`.
///
/// Returns `None` if the content type is not `multipart/form-data` or the body is
/// malformed. Parts without a field name are dropped.
pub fn parse_multipart<'a>(content_type: &str, body: &'a [u8]) -> Option<Vec<FormPart<'a>>> {
    let (kind, params) = header_params(content_type);
    if kind != "multipart/form-data" {
        return None;
    }
    let boundary = params
        .into_iter()
        .find(|(name, _)| name == "boundary")
        .map(|(_, value)| value)
        .filter(|boundary| !boundary.is_empty() && boundary.len() <= 70)?;
    let delimiter = format!("\r\n--{}", boundary);
    let delimiter = delimiter.as_bytes();

    // The first delimiter may be at the start of the body, without the line break.
    let start = if body.starts_with(&delimiter[2..]) {
        delimiter.len() - 2
    } else {
        find(body, delimiter)? + delimiter.len()
    };
    let mut rest = &body[start..];
    let mut parts = Vec::new();
    loop {
        if rest.starts_with(b"--") {
            return Some(parts);
        }
        // Skip transport padding up to the line break.
        let line_end = find(rest, b"\r\n")?;
        if !rest[..line_end].iter().all(|b| *b == b' ' || *b == b'\t') {
            return None;
        }
        rest = &rest[line_end + 2..];
        let (headers, content) = match rest.strip_prefix(b"\r\n") {
            Some(content) => (&rest[..0], content),
            None => {
                let end = find(rest, b"\r\n\r\n")?;
                (&rest[..end], &rest[end + 4..])
            }
        };
        let end = find(content, delimiter)?;
        let data = &content[..end];
        rest = &content[end + delimiter.len()..];

        let headers = String::from_utf8_lossy(headers);
        let disposition = headers.split("\r\n").find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case("content-disposition")
                .then(|| header_params(value))
        });
        let Some((kind, params)) = disposition else {
            continue;
        };
        if kind != "form-data" {
            continue;
        }
        let param = |key: &str| {
            params
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
        };
        if let Some(name) = param("name") {
            parts.push(FormPart {
                name,
                filename: param("filename"),
                data,
            });
        }
    }
}

/// A problem of a game in a conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The number of the game in the input, starting from one.
    pub number: u64,
    /// The error.
    pub message: String,
    /// True if the game was skipped, false if it was converted up to the error.
    pub skipped: bool,
}

/// The result of a conversion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conversion {
    /// The text of the converted games, one per game.
    pub games: Vec<String>,
    /// The problems of the games, in order.
    pub problems: Vec<Problem>,
}

/// Converts the games of a PGN into the given format.
///
/// The games are converted in parallel and written in order. Like `jja edit`, games with
/// errors are kept up to the error, see `PgnGame::into_game`, and games which can not be
/// converted are skipped. Both are reported as problems.
pub fn convert_pgn(pgn: &[u8], format: TextFormat) -> io::Result<Conversion> {
    let mut reader = Reader::new(pgn);
    let mut visitor = PgnGameReader::new();
    let mut games: Vec<(u64, PgnGame)> = Vec::new();
    while let Some(game) = reader.read_game(&mut visitor)? {
        games.push((games.len() as u64 + 1, game));
    }

    let games: Vec<_> = games
        .into_par_iter()
        .map(|(number, game)| {
            let mut game = game.into_game();
            let errors = mem::take(&mut game.errors);
            (number, errors, format.write(&game, number))
        })
        .collect();

    let mut conversion = Conversion::default();
    for (number, errors, text) in games {
        match text {
            Ok(text) => {
                conversion.games.push(text);
                conversion
                    .problems
                    .extend(errors.into_iter().map(|message| Problem {
                        number,
                        message,
                        skipped: false,
                    }));
            }
            Err(err) => conversion.problems.push(Problem {
                number,
                message: err.to_string(),
                skipped: true,
            }),
        }
    }
    Ok(conversion)
}

/// Returns the file name of a download: the name of the uploaded file without its
/// directory and the extension `pgn`, reduced to safe characters, or `games`, with the
/// extension of the format, e.g. `foo.en.txt`.
pub fn download_name(filename: Option<&str>, format: TextFormat) -> String {
    let base = filename
        .unwrap_or_default()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let stem = match base.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("pgn") => stem,
        _ => base,
    };
    let stem: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim_start_matches('.');
    let stem = if stem.is_empty() { "games" } else { stem };
    format!("{}.{}", stem, format.extension())
}

/// The state of the form, kept when the form is shown again after an error.
#[derive(Clone, Debug)]
struct FormState {
    /// The output format.
    format: TextFormat,
    /// True to download the text, false to show it on the page.
    download: bool,
    /// The pasted PGN text.
    text: String,
}

impl FormState {
    /// Returns the initial state of the form in a language.
    fn new(language: Language) -> Self {
        FormState {
            format: TextFormat::Text(language),
            download: false,
            text: String::new(),
        }
    }
}

/// Appends a radio button with a label to the HTML.
fn push_radio(html: &mut String, name: &str, value: &str, label: &str, checked: bool) {
    let id = format!("{}-{}", name, value);
    html.push_str(&format!(
        "<div class=\"choice\"><input type=\"radio\" id=\"{id}\" name=\"{name}\" value=\"{value}\"{checked}> <label for=\"{id}\">{label}</label></div>\n",
        id = id,
        name = name,
        value = value,
        checked = if checked { " checked" } else { "" },
        label = escape_html(label),
    ));
}

/// The web application.
#[derive(Clone, Debug)]
pub struct App {
    /// The configuration.
    config: ServeConfig,
}

impl App {
    /// Creates the application.
    pub fn new(config: ServeConfig) -> Self {
        App { config }
    }

    /// Returns the maximum size of a request, formatted for humans.
    fn max_size(&self) -> String {
        bytefmt::format(self.config.max_size as u64)
    }

    /// Returns the language of the pages for a request: the `lang` query parameter, the
    /// `Accept-Language` header field, or English.
    fn language(request: &HttpRequest) -> Language {
        request
            .query("lang")
            .and_then(Language::from_code)
            .or_else(|| request.header("Accept-Language").and_then(accept_language))
            .unwrap_or(Language::English)
    }

    /// Answers a request.
    pub fn handle(&self, request: &HttpRequest) -> HttpResponse {
        let mut response = match Route::from_path(request.path()) {
            None => self.error_page(Self::language(request), 404, strings_not_found),
            Some(route) if !route.allows(request.method) => {
                let mut response =
                    self.error_page(Self::language(request), 405, strings_method_not_allowed);
                response.headers.push(("Allow", route.allow().to_string()));
                response
            }
            Some(Route::Index) => self.index(request),
            Some(Route::Style) => {
                let mut response =
                    HttpResponse::new(200, "text/css; charset=utf-8", STYLE.as_bytes().to_vec());
                response
                    .headers
                    .push(("Cache-Control", "public, max-age=86400".to_string()));
                response
            }
            Some(Route::Convert) => self.convert(request),
        };
        for (name, value) in SECURITY_HEADERS {
            response.headers.push((name, value.to_string()));
        }
        response
    }

    /// Returns a page with the given title and main content.
    fn page(&self, language: Language, title: &str, main: &str) -> String {
        let words = strings(language);
        let mut nav = String::new();
        for other in LANGUAGES {
            nav.push_str(&format!(
                "<li><a href=\"./?lang={code}\" lang=\"{code}\" hreflang=\"{code}\"{current}>{name}</a></li>\n",
                code = other.code(),
                current = if other == language {
                    " aria-current=\"true\""
                } else {
                    ""
                },
                name = escape_html(strings(other).name),
            ));
        }
        format!(
            "<!DOCTYPE html>
<html lang=\"{code}\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title}</title>
<link rel=\"stylesheet\" href=\"style.css\">
</head>
<body>
<header>
<nav aria-label=\"{language_nav}\">
<ul>
{nav}</ul>
</nav>
</header>
<main>
<h1>{heading}</h1>
{main}</main>
<footer>
<p><a href=\"https://git.sr.ht/~alip/jja\">jja</a> {version}</p>
</footer>
</body>
</html>
",
            code = language.code(),
            title = escape_html(title),
            language_nav = escape_html(words.language_nav),
            nav = nav,
            heading = escape_html(words.title),
            main = main,
            version = escape_html(built_info::PKG_VERSION),
        )
    }

    /// Returns the title of a page with the given subtitle.
    fn title(language: Language, subtitle: &str) -> String {
        format!("{} – {}", subtitle, strings(language).title)
    }

    /// Returns the HTML of an error message.
    fn error_html(language: Language, message: &str) -> String {
        format!(
            "<div class=\"error\" role=\"alert\">\n<h2>{}</h2>\n<p>{}</p>\n</div>\n",
            escape_html(strings(language).error_heading),
            escape_html(message)
        )
    }

    /// Returns the HTML of the form.
    fn form_html(&self, language: Language, state: &FormState) -> String {
        let words = strings(language);
        let mut html = format!(
            "<p>{intro}</p>
<form action=\"convert\" method=\"post\" enctype=\"multipart/form-data\">
<input type=\"hidden\" name=\"lang\" value=\"{code}\">
<div class=\"field\">
<label for=\"pgn\">{file_label}</label>
<p id=\"pgn-hint\" class=\"hint\">{file_hint}</p>
<input type=\"file\" id=\"pgn\" name=\"pgn\" accept=\".pgn,application/vnd.chess-pgn,application/x-chess-pgn,text/plain\" aria-describedby=\"pgn-hint\">
</div>
<div class=\"field\">
<label for=\"text\">{text_label}</label>
<p id=\"text-hint\" class=\"hint\">{text_hint}</p>
<textarea id=\"text\" name=\"text\" rows=\"10\" cols=\"60\" spellcheck=\"false\" autocomplete=\"off\" aria-describedby=\"text-hint\">\n{text}</textarea>
</div>
<fieldset>
<legend>{format_legend}</legend>
",
            intro = escape_html(words.intro),
            code = language.code(),
            file_label = escape_html(words.file_label),
            file_hint = escape_html(&words.file_hint.replace("{}", &self.max_size())),
            text_label = escape_html(words.text_label),
            text_hint = escape_html(words.text_hint),
            text = escape_html(&state.text),
            format_legend = escape_html(words.format_legend),
        );
        for (format, label) in TEXT_FORMATS.into_iter().zip(words.formats) {
            push_radio(
                &mut html,
                "format",
                format.code(),
                label,
                format == state.format,
            );
        }
        html.push_str(&format!(
            "</fieldset>\n<fieldset>\n<legend>{}</legend>\n",
            escape_html(words.output_legend)
        ));
        push_radio(
            &mut html,
            "output",
            "page",
            words.output_page,
            !state.download,
        );
        push_radio(
            &mut html,
            "output",
            "download",
            words.output_download,
            state.download,
        );
        html.push_str(&format!(
            "</fieldset>\n<button type=\"submit\">{}</button>\n</form>\n",
            escape_html(words.submit)
        ));
        html
    }

    /// Returns the start page.
    fn index(&self, request: &HttpRequest) -> HttpResponse {
        let language = Self::language(request);
        let main = self.form_html(language, &FormState::new(language));
        HttpResponse::html(200, self.page(language, strings(language).title, &main))
    }

    /// Returns the form with an error message.
    fn form_error(
        &self,
        language: Language,
        status: u16,
        message: &str,
        state: &FormState,
    ) -> HttpResponse {
        let words = strings(language);
        let main = Self::error_html(language, message) + &self.form_html(language, state);
        HttpResponse::html(
            status,
            self.page(language, &Self::title(language, words.error_heading), &main),
        )
    }

    /// Returns an error page with a link to the start page.
    fn error_page(
        &self,
        language: Language,
        status: u16,
        message: fn(&Strings) -> &'static str,
    ) -> HttpResponse {
        let words = strings(language);
        let main = format!(
            "{}<p><a href=\"./?lang={}\">{}</a></p>\n",
            Self::error_html(language, message(words)),
            language.code(),
            escape_html(words.home)
        );
        HttpResponse::html(
            status,
            self.page(language, &Self::title(language, words.error_heading), &main),
        )
    }

    /// Converts the games of the form.
    fn convert(&self, request: &HttpRequest) -> HttpResponse {
        let language = Self::language(request);
        let Some(body) = &request.body else {
            let words = strings(language);
            let message = words.too_large.replace("{}", &self.max_size());
            return self.form_error(language, 413, &message, &FormState::new(language));
        };
        let parts = request
            .header("Content-Type")
            .and_then(|content_type| parse_multipart(content_type, body));
        let Some(parts) = parts else {
            let message = strings(language).bad_request;
            return self.form_error(language, 400, message, &FormState::new(language));
        };
        let field = |name: &str| parts.iter().find(|part| part.name == name);
        let text = |name: &str| field(name).map(|part| String::from_utf8_lossy(part.data));

        let language = text("lang")
            .and_then(|code| Language::from_code(&code))
            .unwrap_or(language);
        let words = strings(language);
        let state = FormState {
            format: text("format")
                .and_then(|code| TextFormat::from_code(&code))
                .unwrap_or(TextFormat::Text(language)),
            download: text("output").is_some_and(|output| output == "download"),
            text: text("text")
                .map(|text| text.into_owned())
                .unwrap_or_default(),
        };

        let file = field("pgn").filter(|part| !part.data.is_empty());
        let pgn = match file {
            Some(file) => file.data,
            None if !state.text.trim().is_empty() => state.text.as_bytes(),
            None => return self.form_error(language, 400, words.no_input, &state),
        };
        let conversion = match convert_pgn(pgn, state.format) {
            Ok(conversion) => conversion,
            Err(err) => {
                let message = words.read_error.replace("{}", &err.to_string());
                return self.form_error(language, 400, &message, &state);
            }
        };
        if conversion.games.is_empty() && conversion.problems.is_empty() {
            return self.form_error(language, 400, words.no_games, &state);
        }

        if state.download {
            let filename =
                download_name(file.and_then(|file| file.filename.as_deref()), state.format);
            let mut response = HttpResponse::new(
                200,
                "text/plain; charset=utf-8",
                conversion.games.concat().into_bytes(),
            );
            response.headers.push((
                "Content-Disposition",
                format!("attachment; filename=\"{}\"", filename),
            ));
            response
                .headers
                .push(("Cache-Control", "no-store".to_string()));
            return response;
        }

        let mut response = HttpResponse::html(
            200,
            self.page(
                language,
                &Self::title(language, words.result_heading),
                &self.result_html(language, state.format, &conversion),
            ),
        );
        response
            .headers
            .push(("Cache-Control", "no-store".to_string()));
        response
    }

    /// Returns the HTML of the result of a conversion.
    ///
    /// The text is marked with the language of the format, so screen readers read it with
    /// the right voice, Blind Game Notation is English.
    fn result_html(
        &self,
        language: Language,
        format: TextFormat,
        conversion: &Conversion,
    ) -> String {
        let words = strings(language);
        let mut html = format!(
            "<p role=\"status\">{}</p>\n",
            escape_html(
                &words
                    .converted
                    .replace("{}", &conversion.games.len().to_string())
            )
        );
        if !conversion.problems.is_empty() {
            html.push_str(&format!(
                "<h2>{}</h2>\n<p>{}</p>\n<ul>\n",
                escape_html(words.problems_heading),
                escape_html(words.problems_hint)
            ));
            for problem in &conversion.problems {
                let game = words.game.replace("{}", &problem.number.to_string());
                let item = if problem.skipped {
                    format!("{}: {}, {}", game, words.skipped, problem.message)
                } else {
                    format!("{}: {}", game, problem.message)
                };
                html.push_str(&format!("<li>{}</li>\n", escape_html(&item)));
            }
            html.push_str("</ul>\n");
        }
        let text_language = match format {
            TextFormat::Text(language) => language,
            TextFormat::Bgn => Language::English,
        };
        html.push_str(&format!(
            "<p><a href=\"./?lang={code}\">{another}</a></p>
<h2>{heading}</h2>
<div class=\"text\" lang=\"{text_code}\">
{text}</div>
",
            code = language.code(),
            another = escape_html(words.another),
            heading = escape_html(words.result_heading),
            text_code = text_language.code(),
            text = conversion
                .games
                .iter()
                .map(|game| game_html(game))
                .collect::<String>(),
        ));
        html
    }

    /// Answers the requests of the HTTP server with `threads` threads, at least one.
    ///
    /// This function returns when all the threads exit, which happens when the server is
    /// unblocked once per thread, see `Server::unblock`.
    pub fn run(&self, server: Arc<Server>, threads: usize) {
        let workers: Vec<_> = (0..threads.max(1))
            .map(|_| {
                let app = self.clone();
                let server = Arc::clone(&server);
                thread::spawn(move || {
                    while let Ok(request) = server.recv() {
                        app.respond(request);
                    }
                })
            })
            .collect();
        for worker in workers {
            let _ = worker.join();
        }
    }

    /// Answers a request of the HTTP server.
    fn respond(&self, mut request: tiny_http::Request) {
        let method = match request.method() {
            Method::Get => HttpMethod::Get,
            Method::Head => HttpMethod::Head,
            Method::Post => HttpMethod::Post,
            _ => HttpMethod::Other,
        };
        let headers = request
            .headers()
            .iter()
            .map(|header| {
                (
                    header.field.as_str().as_str().to_string(),
                    header.value.as_str().to_string(),
                )
            })
            .collect();
        let body = self.read_body(&mut request);
        let http = HttpRequest {
            method,
            url: request.url().to_string(),
            headers,
            body,
        };
        let response = self.handle(&http);
        if self.config.verbose {
            eprintln!(
                "{} {} {} {}",
                request
                    .remote_addr()
                    .map(|addr| addr.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                request.method(),
                request.url(),
                response.status
            );
        }

        let mut reply =
            tiny_http::Response::from_data(response.body).with_status_code(response.status);
        for (name, value) in response.headers {
            if let Ok(header) = Header::from_bytes(name.as_bytes(), value.as_bytes()) {
                reply.add_header(header);
            }
        }
        // The client may have gone away, there is nobody to tell.
        let _ = request.respond(reply);
    }

    /// Reads the body of a request, `None` if it is larger than the maximum size.
    ///
    /// A body which can not be read is empty, the form is then reported as unreadable.
    fn read_body(&self, request: &mut tiny_http::Request) -> Option<Vec<u8>> {
        let max_size = self.config.max_size;
        if request
            .body_length()
            .is_some_and(|length| length > max_size)
        {
            return None;
        }
        let mut body = Vec::new();
        if request
            .as_reader()
            .take(max_size as u64 + 1)
            .read_to_end(&mut body)
            .is_err()
        {
            return Some(Vec::new());
        }
        (body.len() <= max_size).then_some(body)
    }
}

/// Returns the error of a page which does not exist.
fn strings_not_found(words: &Strings) -> &'static str {
    words.not_found
}

/// Returns the error of a page which does not support the method.
fn strings_method_not_allowed(words: &Strings) -> &'static str {
    words.method_not_allowed
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpStream,
    };

    use super::*;

    const BOUNDARY: &str = "----jjaBoundary42";

    const PGN: &str = "[Event \"Club Championship\"]\n[White \"Deniz, Ugur\"]\n\
                       [Black \"Martin, Che\"]\n[Result \"1-0\"]\n\n\
                       1. e4 e5 2. Nf3 {A <b>bold</b> move} Nc6 1-0\n\n\
                       [Event \"Broken\"]\n[Result \"*\"]\n\n1. e4 e5 2. Ke3 *\n\n";

    fn app() -> App {
        App::new(ServeConfig {
            max_size: 1 << 16,
            verbose: false,
        })
    }

    fn http_request(method: HttpMethod, url: &str, headers: &[(&str, &str)]) -> HttpRequest {
        HttpRequest {
            method,
            url: url.to_string(),
            headers: headers
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            body: Some(Vec::new()),
        }
    }

    /// Returns a `multipart/form-data` body of the fields, a field with a file name is a
    /// file.
    fn multipart(fields: &[(&str, Option<&str>, &str)]) -> Vec<u8> {
        let mut body = String::new();
        for (name, filename, value) in fields {
            body.push_str(&format!("--{}\r\n", BOUNDARY));
            match filename {
                Some(filename) => body.push_str(&format!(
                    "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n",
                    name, filename
                )),
                None => body.push_str(&format!(
                    "Content-Disposition: form-data; name=\"{}\"\r\n\r\n",
                    name
                )),
            }
            body.push_str(value);
            body.push_str("\r\n");
        }
        body.push_str(&format!("--{}--\r\n", BOUNDARY));
        body.into_bytes()
    }

    fn post(fields: &[(&str, Option<&str>, &str)]) -> HttpRequest {
        let content_type = format!("multipart/form-data; boundary={}", BOUNDARY);
        HttpRequest {
            body: Some(multipart(fields)),
            ..http_request(
                HttpMethod::Post,
                "/convert",
                &[("Content-Type", content_type.as_str())],
            )
        }
    }

    fn body(response: &HttpResponse) -> String {
        String::from_utf8(response.body.clone()).unwrap()
    }

    #[test]
    fn test_serve_escape_html() {
        assert_eq!(
            escape_html("<a href=\"x\">Tom & Jerry's</a>"),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; Jerry&#39;s&lt;/a&gt;"
        );
        assert_eq!(escape_html("Cäsar"), "Cäsar");
    }

    #[test]
    fn test_serve_game_html() {
        assert_eq!(
            game_html("Game 1.\n1: Echo 4.\n\n| <b>\n||\n\n\nEnd of game 1.\n\n"),
            "<h3>Game 1.</h3>\n<div>\n<p>1: Echo 4.</p>\n</div>\n\
             <div>\n<p>| &lt;b&gt;</p>\n<p>||</p>\n</div>\n\
             <div>\n<p>End of game 1.</p>\n</div>\n"
        );
        assert_eq!(
            game_html("Game 2.\n\nEnd of game 2.\n\n"),
            "<h3>Game 2.</h3>\n<div>\n<p>End of game 2.</p>\n</div>\n"
        );
        assert_eq!(game_html("Game 3."), "<h3>Game 3.</h3>\n");
    }

    #[test]
    fn test_serve_accept_language() {
        assert_eq!(
            accept_language("tr-TR,tr;q=0.9,en;q=0.8"),
            Some(Language::Turkish)
        );
        assert_eq!(
            accept_language("fr-FR, de;q=0.7, en;q=0.9"),
            Some(Language::English)
        );
        assert_eq!(
            accept_language("de-AT;q=0.5, en;q=0"),
            Some(Language::German)
        );
        assert_eq!(
            accept_language("en;q=0.8, de;q=0.8"),
            Some(Language::English)
        );
        assert_eq!(accept_language("fr, *"), None);
        assert_eq!(accept_language("en;q=0"), None);
        assert_eq!(accept_language(""), None);
    }

    #[test]
    fn test_serve_request_query() {
        let request = http_request(HttpMethod::Get, "/?foo&lang=de&x=1#top", &[]);
        assert_eq!(request.path(), "/");
        assert_eq!(request.query("lang"), Some("de"));
        assert_eq!(request.query("foo"), Some(""));
        assert_eq!(request.query("x"), Some("1"));
        assert_eq!(request.query("bar"), None);
        let request = HttpRequest {
            url: "/style.css".to_string(),
            ..request
        };
        assert_eq!(request.path(), "/style.css");
        assert_eq!(request.query("lang"), None);
    }

    #[test]
    fn test_serve_header_params() {
        assert_eq!(
            header_params("Form-Data; Name=\"pgn\"; filename=\"a;b \\\"c\\\".pgn\""),
            (
                "form-data".to_string(),
                vec![
                    ("name".to_string(), "pgn".to_string()),
                    ("filename".to_string(), "a;b \"c\".pgn".to_string()),
                ]
            )
        );
        assert_eq!(
            header_params("multipart/form-data; boundary=abc"),
            (
                "multipart/form-data".to_string(),
                vec![("boundary".to_string(), "abc".to_string())]
            )
        );
        assert_eq!(
            header_params("form-data; filename=\"C:\\games\\a.pgn\"").1,
            vec![("filename".to_string(), "C:\\games\\a.pgn".to_string())]
        );
        assert_eq!(
            header_params("text/plain"),
            ("text/plain".to_string(), vec![])
        );
    }

    #[test]
    fn test_serve_parse_multipart() {
        let content_type = format!("multipart/form-data; boundary=\"{}\"", BOUNDARY);
        let body = multipart(&[
            ("lang", None, "de"),
            ("pgn", Some("games.pgn"), "1. e4 {line\r\nbreak} e5\r\n"),
            ("text", None, ""),
        ]);
        let parts = parse_multipart(&content_type, &body).unwrap();
        assert_eq!(
            parts,
            vec![
                FormPart {
                    name: "lang".to_string(),
                    filename: None,
                    data: b"de",
                },
                FormPart {
                    name: "pgn".to_string(),
                    filename: Some("games.pgn".to_string()),
                    data: b"1. e4 {line\r\nbreak} e5\r\n",
                },
                FormPart {
                    name: "text".to_string(),
                    filename: None,
                    data: b"",
                },
            ]
        );

        // A preamble, transport padding and a part without a name.
        let body = format!(
            "preamble\r\n--{b}  \r\nContent-Disposition: form-data\r\n\r\nnameless\r\n\
             --{b}\r\n\r\nno headers\r\n--{b}\r\ncontent-disposition: form-data; name=x\r\n\r\n\
             1\r\n--{b}--",
            b = BOUNDARY
        );
        let parts = parse_multipart(&content_type, body.as_bytes()).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "x");
        assert_eq!(parts[0].data, b"1");

        // An empty form.
        let body = format!("--{}--\r\n", BOUNDARY);
        assert_eq!(
            parse_multipart(&content_type, body.as_bytes()),
            Some(vec![])
        );

        // Malformed bodies and content types.
        let body = multipart(&[("lang", None, "de")]);
        assert_eq!(
            parse_multipart(&content_type, &body[..body.len() - 10]),
            None
        );
        assert_eq!(parse_multipart(&content_type, b"garbage"), None);
        assert_eq!(parse_multipart("multipart/form-data", &body), None);
        assert_eq!(
            parse_multipart("multipart/form-data; boundary=", &body),
            None
        );
        assert_eq!(
            parse_multipart("application/x-www-form-urlencoded", b"lang=de"),
            None
        );
        let long = format!("multipart/form-data; boundary={}", "x".repeat(71));
        assert_eq!(parse_multipart(&long, &body), None);
    }

    #[test]
    fn test_serve_convert_pgn() {
        let conversion = convert_pgn(PGN.as_bytes(), TextFormat::Text(Language::English)).unwrap();
        assert_eq!(conversion.games.len(), 2);
        assert!(
            conversion.games[0].starts_with("Game 1.\n"),
            "{}",
            conversion.games[0]
        );
        assert!(conversion.games[0].contains("2: Knight Foxtrot 3.\nComment:\n"));
        assert!(conversion.games[1].ends_with("End of game 2.\n\n"));
        assert_eq!(conversion.problems.len(), 1);
        assert_eq!(conversion.problems[0].number, 2);
        assert!(!conversion.problems[0].skipped);
        assert!(conversion.problems[0].message.contains("Ke3"));

        let conversion = convert_pgn(PGN.as_bytes(), TextFormat::Bgn).unwrap();
        assert!(
            conversion.games[0].contains("2. Nf3"),
            "{}",
            conversion.games[0]
        );

        let conversion = convert_pgn(b"", TextFormat::Bgn).unwrap();
        assert_eq!(conversion, Conversion::default());
    }

    #[test]
    fn test_serve_download_name() {
        let en = TextFormat::Text(Language::English);
        assert_eq!(download_name(Some("games.pgn"), en), "games.en.txt");
        assert_eq!(
            download_name(Some("Games.PGN"), TextFormat::Bgn),
            "Games.bgn"
        );
        assert_eq!(download_name(Some("C:\\x\\a b.pgn"), en), "a_b.en.txt");
        assert_eq!(download_name(Some("../../etc/passwd"), en), "passwd.en.txt");
        assert_eq!(
            download_name(Some("şah \"mat\".pgn"), en),
            "_ah__mat_.en.txt"
        );
        assert_eq!(download_name(Some("..pgn"), en), "games.en.txt");
        assert_eq!(download_name(Some("a.pgn.zst"), en), "a.pgn.zst.en.txt");
        assert_eq!(download_name(None, en), "games.en.txt");
    }

    #[test]
    fn test_serve_index() {
        let app = app();
        let response = app.handle(&http_request(HttpMethod::Get, "/", &[]));
        assert_eq!(response.status, 200);
        assert_eq!(
            response.header("Content-Type"),
            Some("text/html; charset=utf-8")
        );
        let html = body(&response);
        assert!(html.contains("<html lang=\"en\">"), "{}", html);
        assert!(html.contains("<title>Accessible chess text</title>"));
        assert!(html.contains("<label for=\"pgn\">PGN file</label>"));
        assert!(html.contains("at most 65.54 KB"));
        assert!(html.contains("aria-describedby=\"pgn-hint\""));
        assert!(html.contains("<legend>Output format</legend>"));
        assert!(html.contains("id=\"format-en\" name=\"format\" value=\"en\" checked>"));
        assert!(html.contains("id=\"output-page\" name=\"output\" value=\"page\" checked>"));
        assert!(html.contains("<input type=\"hidden\" name=\"lang\" value=\"en\">"));
        assert!(html.contains(
            "<a href=\"./?lang=en\" lang=\"en\" hreflang=\"en\" aria-current=\"true\">English</a>"
        ));
        assert!(html.contains("<a href=\"./?lang=tr\" lang=\"tr\" hreflang=\"tr\">Türkçe</a>"));

        // The language is taken from the query, then from the browser.
        let response = app.handle(&http_request(
            HttpMethod::Get,
            "/",
            &[("accept-language", "tr-TR,tr;q=0.9")],
        ));
        let html = body(&response);
        assert!(html.contains("<html lang=\"tr\">"));
        assert!(html.contains("<title>Erişilebilir satranç metni</title>"));
        assert!(html.contains("id=\"format-tr\" name=\"format\" value=\"tr\" checked>"));
        let response = app.handle(&http_request(
            HttpMethod::Head,
            "/?lang=de",
            &[("Accept-Language", "tr")],
        ));
        assert_eq!(response.status, 200);
        let html = body(&response);
        assert!(html.contains("<html lang=\"de\">"));
        assert!(html.contains("<button type=\"submit\">Umwandeln</button>"));
        assert!(html.contains("<nav aria-label=\"Sprache\">"));
    }

    #[test]
    fn test_serve_strings() {
        // Every language names every format, and the templates have their placeholder.
        for language in LANGUAGES {
            let words = strings(language);
            for template in [
                words.file_hint,
                words.converted,
                words.game,
                words.too_large,
                words.read_error,
            ] {
                assert_eq!(template.matches("{}").count(), 1, "{}", template);
            }
            assert!(words.formats.iter().all(|format| !format.is_empty()));
        }
    }

    #[test]
    fn test_serve_style_and_errors() {
        let app = app();
        let response = app.handle(&http_request(HttpMethod::Get, "/style.css", &[]));
        assert_eq!(response.status, 200);
        assert_eq!(
            response.header("Content-Type"),
            Some("text/css; charset=utf-8")
        );
        assert!(body(&response).contains("prefers-color-scheme: dark"));

        let response = app.handle(&http_request(HttpMethod::Get, "/nope?lang=tr", &[]));
        assert_eq!(response.status, 404);
        let html = body(&response);
        assert!(html.contains("<title>Hata – Erişilebilir satranç metni</title>"));
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("<a href=\"./?lang=tr\">Ana sayfaya dön</a>"));

        let response = app.handle(&http_request(HttpMethod::Get, "/convert", &[]));
        assert_eq!(response.status, 405);
        assert_eq!(response.header("Allow"), Some("POST"));
        let response = app.handle(&http_request(HttpMethod::Post, "/", &[]));
        assert_eq!(response.status, 405);
        assert_eq!(response.header("Allow"), Some("GET, HEAD"));
        let response = app.handle(&http_request(HttpMethod::Other, "/style.css", &[]));
        assert_eq!(response.status, 405);

        // Every response has the security headers.
        for response in [
            app.handle(&http_request(HttpMethod::Get, "/", &[])),
            app.handle(&http_request(HttpMethod::Get, "/nope", &[])),
            app.handle(&post(&[("text", None, PGN)])),
        ] {
            for (name, value) in SECURITY_HEADERS {
                assert_eq!(response.header(name), Some(value));
            }
        }
    }

    #[test]
    fn test_serve_convert_page() {
        let response = app().handle(&post(&[
            ("lang", None, "de"),
            ("pgn", Some("games.pgn"), PGN),
            ("text", None, "ignored"),
            ("format", None, "tr"),
            ("output", None, "page"),
        ]));
        assert_eq!(response.status, 200);
        assert_eq!(response.header("Cache-Control"), Some("no-store"));
        let html = body(&response);
        assert!(html.contains("<html lang=\"de\">"), "{}", html);
        assert!(html.contains("<title>Barrierefreier Text – Barrierefreier Schachtext</title>"));
        assert!(html.contains("<p role=\"status\">Umgewandelte Partien: 2.</p>"));
        assert!(html.contains("<h2>Gefundene Probleme</h2>"));
        assert!(html.contains("<li>Partie 2: "));
        assert!(html.contains("<div class=\"text\" lang=\"tr\">\n<h3>Oyun 1.</h3>\n"));
        assert!(html.contains("<h3>Oyun 2.</h3>"));
        // Comments are escaped.
        assert!(html.contains("A &lt;b&gt;bold&lt;/b&gt; move"));
        assert!(!html.contains("<b>bold</b>"));

        // Blind Game Notation is English, the pasted text is used without a file.
        let response = app().handle(&post(&[
            ("lang", None, "tr"),
            ("pgn", Some(""), ""),
            ("text", None, PGN),
            ("format", None, "bgn"),
        ]));
        assert_eq!(response.status, 200);
        let html = body(&response);
        assert!(html.contains("<div class=\"text\" lang=\"en\">"));
        assert!(html.contains("<p>2. Nf3"));
        assert!(html.contains("Dönüştürülen oyun sayısı: 2."));
    }

    #[test]
    fn test_serve_convert_download() {
        let response = app().handle(&post(&[
            ("pgn", Some("C:\\Users\\me\\My Games.pgn"), PGN),
            ("format", None, "de"),
            ("output", None, "download"),
        ]));
        assert_eq!(response.status, 200);
        assert_eq!(
            response.header("Content-Type"),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(
            response.header("Content-Disposition"),
            Some("attachment; filename=\"My_Games.de.txt\"")
        );
        let text = body(&response);
        assert!(text.starts_with("Partie 1.\n"), "{}", text);
        assert_eq!(
            text,
            convert_pgn(PGN.as_bytes(), TextFormat::Text(Language::German))
                .unwrap()
                .games
                .concat()
        );

        let response = app().handle(&post(&[
            ("text", None, PGN),
            ("format", None, "bgn"),
            ("output", None, "download"),
        ]));
        assert_eq!(
            response.header("Content-Disposition"),
            Some("attachment; filename=\"games.bgn\"")
        );
    }

    #[test]
    fn test_serve_convert_errors() {
        let app = app();

        // Nothing to convert, the choices and the text are kept.
        let response = app.handle(&post(&[
            ("lang", None, "en"),
            ("text", None, "  \r\n "),
            ("format", None, "bgn"),
            ("output", None, "download"),
        ]));
        assert_eq!(response.status, 400);
        let html = body(&response);
        assert!(html.contains("<title>Error – Accessible chess text</title>"));
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("<p>Choose a PGN file or paste PGN text.</p>"));
        assert!(html.contains("value=\"bgn\" checked>"));
        assert!(html.contains("value=\"download\" checked>"));
        assert!(html.contains("<form action=\"convert\""));

        // No games, the pasted text is kept and escaped.
        let response = app.handle(&post(&[
            ("lang", None, "de"),
            ("text", None, "% <no games>\n"),
        ]));
        assert_eq!(response.status, 400);
        let html = body(&response);
        assert!(html.contains("Im PGN wurden keine Partien gefunden."));
        assert!(html.contains("aria-describedby=\"text-hint\">\n% &lt;no games&gt;\n</textarea>"));

        // An unknown format falls back to the language of the page.
        let response = app.handle(&post(&[
            ("lang", None, "tr"),
            ("text", None, PGN),
            ("format", None, "xx"),
        ]));
        assert!(body(&response).contains("<div class=\"text\" lang=\"tr\">"));

        // Too large.
        let request = HttpRequest {
            body: None,
            ..http_request(HttpMethod::Post, "/convert", &[("Accept-Language", "de")])
        };
        let response = app.handle(&request);
        assert_eq!(response.status, 413);
        assert!(body(&response).contains("Die hochgeladenen Daten sind größer als 65.54 KB."));

        // Not a form.
        let request = HttpRequest {
            body: Some(b"lang=de".to_vec()),
            ..http_request(
                HttpMethod::Post,
                "/convert?lang=tr",
                &[("Content-Type", "application/x-www-form-urlencoded")],
            )
        };
        let response = app.handle(&request);
        assert_eq!(response.status, 400);
        assert!(body(&response).contains("Form okunamadı"));
    }

    /// Sends a raw HTTP request and returns the status code, the header and the body.
    fn send(addr: &str, request: &[u8]) -> (u16, String, String) {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.write_all(request).unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        let response = String::from_utf8(response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, head.to_string(), body.to_string())
    }

    #[test]
    fn test_serve_http() {
        let server = Arc::new(Server::http("127.0.0.1:0").unwrap());
        let addr = server.server_addr().to_ip().unwrap().to_string();
        let app = App::new(ServeConfig {
            max_size: 4096,
            verbose: false,
        });
        let runner = {
            let server = Arc::clone(&server);
            thread::spawn(move || app.run(server, 2))
        };

        let (status, head, body) = send(
            &addr,
            b"GET /?lang=de HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(status, 200);
        assert!(
            head.contains("Content-Security-Policy: default-src 'none'"),
            "{}",
            head
        );
        assert!(body.contains("<html lang=\"de\">"));

        let form = multipart(&[
            ("pgn", Some("a.pgn"), PGN),
            ("format", None, "en"),
            ("output", None, "download"),
        ]);
        let mut request = format!(
            "POST /convert HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\
             Content-Type: multipart/form-data; boundary={}\r\nContent-Length: {}\r\n\r\n",
            BOUNDARY,
            form.len()
        )
        .into_bytes();
        request.extend_from_slice(&form);
        let (status, head, body) = send(&addr, &request);
        assert_eq!(status, 200);
        assert!(head.contains("filename=\"a.en.txt\""), "{}", head);
        assert!(body.starts_with("Game 1.\n"), "{}", body);

        // The body is not read if it is too large.
        let (status, _, body) = send(
            &addr,
            b"POST /convert HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\
              Content-Type: multipart/form-data; boundary=x\r\nContent-Length: 5000\r\n\r\n",
        );
        assert_eq!(status, 413);
        assert!(body.contains("4.1 KB"), "{}", body);

        server.unblock();
        server.unblock();
        runner.join().unwrap();
    }
}
