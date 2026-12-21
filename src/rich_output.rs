use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use eframe::egui;
use egui::TextureHandle;
use serde_json::Value;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Render the output formats currently supported by NotebookX.
/// Pandas/Jupyter HTML tables are rendered as native egui tables; other
/// outputs fall back to the notebook's text/plain representation.
pub fn render_output(
    ui: &mut egui::Ui,
    output: &Value,
    image_cache: &mut HashMap<String, TextureHandle>,
) {
    let output_type = output
        .get("output_type")
        .and_then(Value::as_str)
        .unwrap_or_default();

    if output_type == "error" {
        let name = output
            .get("ename")
            .and_then(Value::as_str)
            .unwrap_or("Error");
        let value = output.get("evalue").and_then(Value::as_str).unwrap_or("");
        ui.colored_label(ui.visuals().error_fg_color, format!("{name}: {value}"));
        if let Some(traceback) = output.get("traceback").and_then(Value::as_array) {
            for line in traceback.iter().filter_map(Value::as_str) {
                ui.label(egui::RichText::new(strip_ansi(line)).monospace().small());
            }
        }
        return;
    }

    if matches!(output_type, "execute_result" | "display_data") {
        if let Some((mime, encoded)) = image_data(output) {
            if render_image(ui, mime, encoded, image_cache) {
                return;
            }
        }

        if let Some(html) = output
            .get("data")
            .and_then(|data| data.get("text/html"))
            .and_then(Value::as_str)
        {
            let rows = parse_html_table(html);
            if !rows.is_empty() {
                render_table(ui, &rows);
                return;
            }
        }
    }

    if let Some(text) = crate::kernel::output_text(output) {
        let color = if output_type == "stream" {
            ui.visuals().text_color()
        } else {
            ui.visuals().text_color()
        };
        ui.add(egui::Label::new(egui::RichText::new(text).monospace().color(color)).wrap());
    }
}

/// Find a supported raster image representation in a Jupyter MIME bundle.
/// PNG is preferred because it is Matplotlib's default output format.
fn image_data(output: &Value) -> Option<(&'static str, &str)> {
    let data = output.get("data")?;
    for mime in ["image/png", "image/jpeg", "image/jpg"] {
        if let Some(encoded) = data.get(mime).and_then(Value::as_str) {
            return Some((mime, encoded));
        }
    }
    None
}

fn render_image(
    ui: &mut egui::Ui,
    mime: &str,
    encoded: &str,
    image_cache: &mut HashMap<String, TextureHandle>,
) -> bool {
    let Ok(bytes) = STANDARD.decode(encoded) else {
        return false;
    };

    // Avoid unexpectedly decoding enormous images from notebook files.
    let Ok(decoded) = image::load_from_memory(&bytes) else {
        return false;
    };
    let width = decoded.width();
    let height = decoded.height();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 16_777_216 {
        return false;
    }

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    mime.hash(&mut hasher);
    bytes.hash(&mut hasher);
    let key = format!("notebookx-image-{:016x}", hasher.finish());

    if !image_cache.contains_key(&key) {
        if image_cache.len() >= 64 {
            image_cache.clear();
        }
        let rgba = decoded.to_rgba8();
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [width as usize, height as usize],
            rgba.as_raw(),
        );
        let texture = ui
            .ctx()
            .load_texture(key.clone(), color_image, egui::TextureOptions::LINEAR);
        image_cache.insert(key.clone(), texture);
    }

    if let Some(texture) = image_cache.get(&key) {
        let available_width = ui.available_width().max(1.0);
        let max_height = 600.0;
        let scale = (available_width / width as f32)
            .min(max_height / height as f32)
            .min(1.0);
        let size = egui::vec2(width as f32 * scale, height as f32 * scale);
        ui.add(egui::Image::new((texture.id(), size)).maintain_aspect_ratio(true));
        true
    } else {
        false
    }
}

fn render_table(ui: &mut egui::Ui, rows: &[Vec<String>]) {
    egui::ScrollArea::horizontal().show(ui, |ui| {
        egui::Grid::new(ui.next_auto_id())
            .striped(true)
            .min_col_width(64.0)
            .show(ui, |ui| {
                for (row_index, row) in rows.iter().enumerate() {
                    for cell in row {
                        let text = egui::RichText::new(cell).monospace();
                        if row_index == 0 {
                            ui.label(text.strong());
                        } else {
                            ui.label(text);
                        }
                    }
                    ui.end_row();
                }
            });
    });
}

/// Extract simple HTML table rows/cells. This intentionally targets the
/// table markup emitted by pandas and avoids embedding a browser engine.
fn parse_html_table(html: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut row_start = 0;

    while let Some(relative_start) = lower[row_start..].find("<tr") {
        let start = row_start + relative_start;
        let Some(open_end_relative) = lower[start..].find('>') else {
            break;
        };
        let content_start = start + open_end_relative + 1;
        let Some(close_relative) = lower[content_start..].find("</tr>") else {
            break;
        };
        let content_end = content_start + close_relative;
        let row_html = &html[content_start..content_end];
        let row_lower = &lower[content_start..content_end];
        let mut cells = Vec::new();
        let mut cursor = 0;

        while cursor < row_html.len() {
            let th = row_lower[cursor..].find("<th").map(|p| (p, "th"));
            let td = row_lower[cursor..].find("<td").map(|p| (p, "td"));
            let next = match (th, td) {
                (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };
            let Some((relative, tag)) = next else { break };
            let cell_start = cursor + relative;
            let Some(open_end_relative) = row_lower[cell_start..].find('>') else {
                break;
            };
            let content_start = cell_start + open_end_relative + 1;
            let close_tag = if tag == "th" { "</th>" } else { "</td>" };
            let Some(close_relative) = row_lower[content_start..].find(close_tag) else {
                break;
            };
            let content_end = content_start + close_relative;
            cells.push(clean_cell(&row_html[content_start..content_end]));
            cursor = content_end + close_tag.len();
        }

        if !cells.is_empty() {
            rows.push(cells);
        }
        row_start = content_end + "</tr>".len();
    }

    rows
}

fn clean_cell(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut inside_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => inside_tag = true,
            '>' => inside_tag = false,
            _ if !inside_tag => text.push(ch),
            _ => {}
        }
    }
    decode_entities(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn decode_entities(text: &str) -> String {
    text.replace("&nbsp;", " ")
        .replace("&#160;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn strip_ansi(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for code in chars.by_ref() {
                if ('@'..='~').contains(&code) {
                    break;
                }
            }
        } else {
            result.push(ch);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_png_image_output_from_jupyter_mime_bundle() {
        let output = serde_json::json!({
            "output_type": "display_data",
            "data": {
                "image/png": "aGVsbG8=",
                "text/plain": "<Figure>"
            }
        });
        let (mime, encoded) = image_data(&output).unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(encoded, "aGVsbG8=");
    }

    #[test]
    fn recognizes_jpeg_image_output() {
        let output = serde_json::json!({
            "output_type": "execute_result",
            "data": { "image/jpeg": "aGVsbG8=" }
        });
        assert_eq!(image_data(&output), Some(("image/jpeg", "aGVsbG8=")));
    }

    #[test]
    fn parses_pandas_style_html_table() {
        let html = r#"<table><thead><tr><th></th><th>Name</th><th>Age</th></tr></thead><tbody><tr><th>0</th><td>Alice</td><td>22</td></tr><tr><th>1</th><td>Bob</td><td>25</td></tr></tbody></table>"#;
        let rows = parse_html_table(html);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["", "Name", "Age"]);
        assert_eq!(rows[1], vec!["0", "Alice", "22"]);
        assert_eq!(rows[2], vec!["1", "Bob", "25"]);
    }

    #[test]
    fn decodes_common_html_entities() {
        assert_eq!(clean_cell("A &amp; B&nbsp;"), "A & B");
    }
}
