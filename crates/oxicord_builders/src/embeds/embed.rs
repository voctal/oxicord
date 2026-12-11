use std::ops::RangeBounds;

use jiff::Timestamp;
use oxicord_api_types::v10::embeds::{
    ApiEmbed, ApiEmbedAuthor, ApiEmbedField, ApiEmbedFooter, ApiEmbedImage, ApiEmbedThumbnail,
};

/// Builder for embeds.
#[derive(Debug)]
pub struct EmbedBuilder {
    title: Option<String>,
    description: Option<String>,
    url: Option<String>,
    timestamp: Option<String>,
    color: Option<u32>,
    footer: Option<ApiEmbedFooter>,
    image_url: Option<String>,
    thumbnail_url: Option<String>,
    author: Option<ApiEmbedAuthor>,
    fields: Option<Vec<ApiEmbedField>>,
}

impl EmbedBuilder {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            url: None,
            timestamp: None,
            color: None,
            footer: None,
            image_url: None,
            thumbnail_url: None,
            author: None,
            fields: None,
        }
    }

    /// Sets the `title`.
    pub fn title(mut self, title: Option<String>) -> Self {
        self.title = title;
        self
    }

    /// Sets the `description`.
    pub fn description(mut self, description: Option<String>) -> Self {
        self.description = description;
        self
    }

    /// Sets the `url`.
    pub fn url(mut self, url: Option<String>) -> Self {
        self.url = url;
        self
    }

    /// Sets the `timestamp`.
    pub fn timestamp(mut self, timestamp: Option<Timestamp>) -> Self {
        self.timestamp = timestamp.map(|ts| ts.to_string());
        self
    }

    /// Sets the `color`.
    pub fn color(mut self, color: Option<u32>) -> Self {
        self.color = color;
        self
    }

    /// Sets the image URL.
    pub fn image(mut self, url: Option<String>) -> Self {
        self.image_url = url;
        self
    }

    /// Sets the thumbnail URL.
    pub fn thumbnail(mut self, url: Option<String>) -> Self {
        self.thumbnail_url = url;
        self
    }

    /// Sets the author.
    pub fn author(mut self, name: String, url: Option<String>, icon_url: Option<String>) -> Self {
        self.author = Some(ApiEmbedAuthor {
            name,
            url,
            icon_url,
            proxy_icon_url: None,
        });
        self
    }

    /// Removes the author.
    pub fn clear_author(mut self) -> Self {
        self.author = None;
        self
    }

    /// Sets the footer.
    pub fn footer(mut self, text: String, icon_url: Option<String>) -> Self {
        self.footer = Some(ApiEmbedFooter {
            text,
            icon_url,
            proxy_icon_url: None,
        });
        self
    }

    /// Removes the footer.
    pub fn clear_footer(mut self) -> Self {
        self.footer = None;
        self
    }

    /// Adds a field.
    pub fn field(mut self, name: String, value: String, inline: Option<bool>) -> Self {
        let mut fields = self.fields.unwrap_or_else(|| vec![]);

        fields.push(ApiEmbedField {
            name,
            value,
            inline,
        });

        self.fields = Some(fields);
        self
    }

    /// Sets the fields.
    pub fn fields(mut self, fields: Option<Vec<ApiEmbedField>>) -> Self {
        self.fields = fields;
        self
    }

    /// Replaces the specified range with the new fields.
    pub fn splice_fields<R: RangeBounds<usize>>(
        mut self,
        range: R,
        new_fields: Vec<ApiEmbedField>,
    ) -> Self {
        let mut fields = self.fields.unwrap_or_else(|| vec![]);

        fields.splice(range, new_fields);
        self.fields = if fields.is_empty() {
            None
        } else {
            Some(fields)
        };

        self
    }

    /// Build the component.
    pub fn build(self) -> ApiEmbed {
        ApiEmbed {
            title: self.title,
            embed_type: None,
            description: self.description,
            url: self.url,
            timestamp: self.timestamp,
            color: self.color,
            footer: self.footer,
            image: self.image_url.map(|url| ApiEmbedImage {
                url,
                proxy_url: None,
                width: None,
                height: None,
            }),
            thumbnail: self.thumbnail_url.map(|url| ApiEmbedThumbnail {
                url,
                proxy_url: None,
                width: None,
                height: None,
            }),
            video: None,
            provider: None,
            author: self.author,
            fields: self.fields,
        }
    }
}
