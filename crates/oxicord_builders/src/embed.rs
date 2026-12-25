use std::ops::RangeBounds;

use jiff::Timestamp;
use oxicord_api_types::v10::embeds::{
    ApiEmbed, ApiEmbedAuthor, ApiEmbedField, ApiEmbedFooter, ApiEmbedImage, ApiEmbedThumbnail,
};

/// Builder for embeds.
///
/// See <https://docs.discord.com/developers/resources/message#embed-object>
#[derive(Debug)]
pub struct EmbedBuilder {
    title: Option<String>,
    description: Option<String>,
    url: Option<String>,
    timestamp: Option<Timestamp>,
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
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Removes the `title` field.
    pub fn clear_title(mut self) -> Self {
        self.title = None;
        self
    }

    /// Sets the `description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Removes the `description` field.
    pub fn clear_description(mut self) -> Self {
        self.description = None;
        self
    }

    /// Sets the `url`.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Removes the `url` field.
    pub fn clear_url(mut self) -> Self {
        self.url = None;
        self
    }

    /// Sets the `timestamp`.
    pub fn timestamp(mut self, timestamp: Timestamp) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    /// Sets the `timestamp` to the current time.
    pub fn current_timestamp(mut self) -> Self {
        self.timestamp = Some(Timestamp::now());
        self
    }

    /// Removes the `timestamp` field.
    pub fn clear_timestamp(mut self) -> Self {
        self.timestamp = None;
        self
    }

    /// Sets the `color`.
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }

    /// Removes the `color` field.
    pub fn clear_color(mut self) -> Self {
        self.color = None;
        self
    }

    /// Sets the image URL.
    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.image_url = Some(url.into());
        self
    }

    /// Removes the image field.
    pub fn clear_image(mut self) -> Self {
        self.image_url = None;
        self
    }

    /// Sets the thumbnail URL.
    pub fn thumbnail(mut self, url: impl Into<String>) -> Self {
        self.thumbnail_url = Some(url.into());
        self
    }

    /// Removes the thumbnail field.
    pub fn clear_thumbnail(mut self) -> Self {
        self.thumbnail_url = None;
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

    /// Removes the author field.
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

    /// Removes the footer field.
    pub fn clear_footer(mut self) -> Self {
        self.footer = None;
        self
    }

    /// Adds a field.
    pub fn field(mut self, field: impl Into<ApiEmbedField>) -> Self {
        self.fields.get_or_insert_with(Vec::new).push(field.into());
        self
    }

    /// Adds a field from its individual properties.
    pub fn field_from_parts(mut self, name: String, value: String, inline: Option<bool>) -> Self {
        self.fields
            .get_or_insert_with(Vec::new)
            .push(ApiEmbedField {
                name,
                value,
                inline,
            });
        self
    }

    /// Sets the fields.
    pub fn fields<I, F>(mut self, fields: I) -> Self
    where
        I: IntoIterator<Item = F>,
        F: Into<ApiEmbedField>,
    {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }

    /// Removes all fields.
    pub fn clear_fields(mut self) -> Self {
        self.fields = None;
        self
    }

    /// Replaces the specified range with the new fields.
    pub fn splice_fields<R, I, F>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = F>,
        F: Into<ApiEmbedField>,
    {
        self.fields
            .get_or_insert_with(Vec::new)
            .splice(range, replace_with.into_iter().map(Into::into));
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiEmbed {
        ApiEmbed {
            title: self.title,
            kind: None,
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

impl From<EmbedBuilder> for ApiEmbed {
    fn from(builder: EmbedBuilder) -> Self {
        builder.build()
    }
}
