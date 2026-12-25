use bytes::Bytes;
use std::sync::atomic::{AtomicU64, Ordering};

/// A multipart form. Use named files for endpoint-specific fields or
/// `attachment` for Discord's numbered `files[n]` fields.
#[derive(Clone, Debug, Default)]
pub struct MultipartForm {
    parts: Vec<Part>,
}

#[derive(Clone, Debug)]
struct Part {
    name: String,
    filename: Option<String>,
    content_type: Option<String>,
    data: Bytes,
}

impl MultipartForm {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a UTF-8 form field. Repeated names are preserved.
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parts.push(Part {
            name: name.into(),
            filename: None,
            content_type: None,
            data: Bytes::from(value.into()),
        });
        self
    }

    /// Adds a file with the exact field name required by the endpoint.
    pub fn file(
        mut self,
        name: impl Into<String>,
        filename: impl Into<String>,
        data: impl Into<Bytes>,
        content_type: Option<String>,
    ) -> Self {
        self.parts.push(Part {
            name: name.into(),
            filename: Some(filename.into()),
            content_type,
            data: data.into(),
        });
        self
    }

    /// Adds a Discord attachment. Its index corresponds to the attachment ID
    /// in the JSON payload.
    pub fn attachment(
        self,
        index: usize,
        filename: impl Into<String>,
        data: impl Into<Bytes>,
        content_type: Option<String>,
    ) -> Self {
        self.file(format!("files[{index}]"), filename, data, content_type)
    }

    pub(crate) fn encode(&self, json: Option<&Bytes>) -> Result<(String, Bytes), String> {
        if self.parts.is_empty() && json.is_none() {
            return Err("multipart form has no parts".into());
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);

        // Avoid a delimiter appearing inside any part, including binary data.
        let boundary = loop {
            let candidate = format!("oxicord-{:016x}", NEXT.fetch_add(1, Ordering::Relaxed));
            let needle = candidate.as_bytes();
            let contains = |data: &[u8]| data.windows(needle.len()).any(|w| w == needle);
            if !self.parts.iter().any(|p| contains(&p.data)) && !json.is_some_and(|j| contains(j)) {
                break candidate;
            }
        };
        let mut out = Vec::new();

        if let Some(json) = json {
            out.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n").as_bytes());
            out.extend_from_slice(json);
            out.extend_from_slice(b"\r\n");
        }

        for part in &self.parts {
            let name = quoted(&part.name)?;
            let filename = part.filename.as_deref().map(quoted).transpose()?;

            out.extend_from_slice(
                format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"")
                    .as_bytes(),
            );

            if let Some(filename) = filename {
                out.extend_from_slice(format!("; filename=\"{filename}\"").as_bytes());
            }
            if let Some(content_type) = &part.content_type {
                hyper::header::HeaderValue::from_str(content_type)
                    .map_err(|_| "invalid part content type".to_string())?;
                out.extend_from_slice(format!("\r\nContent-Type: {content_type}").as_bytes());
            }

            out.extend_from_slice(b"\r\n\r\n");
            out.extend_from_slice(&part.data);
            out.extend_from_slice(b"\r\n");
        }

        out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

        Ok((
            format!("multipart/form-data; boundary={boundary}"),
            Bytes::from(out),
        ))
    }
}

fn quoted(value: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err("control character in multipart name or filename".into());
    }
    Ok(value.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_named_file_and_fields() {
        let form = MultipartForm::new()
            .field("label", "one")
            .field("label", "two")
            .file(
                "target_users_file",
                "users.csv",
                "123\n456\n",
                Some("text/csv".into()),
            );
        let (content_type, body) = form.encode(None).unwrap();
        let boundary = content_type
            .strip_prefix("multipart/form-data; boundary=")
            .unwrap();
        let body = std::str::from_utf8(&body).unwrap();
        assert!(body.contains("name=\"target_users_file\"; filename=\"users.csv\"\r\nContent-Type: text/csv\r\n\r\n123\n456\n\r\n"));
        assert_eq!(body.matches("name=\"label\"").count(), 2);
        assert!(body.ends_with(&format!("--{boundary}--\r\n")));
    }

    #[test]
    fn encodes_json_and_binary_attachments() {
        let form = MultipartForm::new().attachment(
            0,
            "image.png",
            Bytes::from_static(&[0, 255, 13]),
            None,
        );
        let json = Bytes::from_static(b"{\"content\":\"hello\"}");
        let (_, body) = form.encode(Some(&json)).unwrap();
        assert!(
            body.windows(b"name=\"payload_json\"".len())
                .any(|w| w == b"name=\"payload_json\"")
        );
        assert!(
            body.windows(b"name=\"files[0]\"; filename=\"image.png\"".len())
                .any(|w| w == b"name=\"files[0]\"; filename=\"image.png\"")
        );
        assert!(body.windows(3).any(|w| w == [0, 255, 13]));
    }

    #[test]
    fn rejects_invalid_part_headers() {
        assert!(
            MultipartForm::new()
                .field("bad\r\nname", "x")
                .encode(None)
                .is_err()
        );
        assert!(
            MultipartForm::new()
                .file("f", "x", "x", Some("text/plain\r\nx: y".into()))
                .encode(None)
                .is_err()
        );
        assert!(MultipartForm::new().encode(None).is_err());
    }
}
