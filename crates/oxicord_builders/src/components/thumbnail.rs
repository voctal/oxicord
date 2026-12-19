use oxicord_api_types::v10::components::{
    ApiThumbnailComponent, ApiUnfurledMediaItem, ComponentType, ThumbnailSize,
};

/// Builder for thumbnails.
///
/// See <https://discord.com/developers/docs/components/reference#thumbnail>
#[derive(Debug)]
pub struct ThumbnailBuilder {
    id: Option<i32>,
    url: String,
    description: Option<String>,
    spoiler: Option<bool>,
    size: Option<ThumbnailSize>,
}

impl ThumbnailBuilder {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            id: None,
            url: url.into(),
            description: None,
            spoiler: None,
            size: None,
        }
    }

    /// Sets the `id`.
    pub fn id(mut self, id: i32) -> Self {
        self.id = Some(id);
        self
    }

    /// Removes the `id` field.
    pub fn clear_id(mut self) -> Self {
        self.id = None;
        self
    }

    /// Sets the media `url`.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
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

    /// Sets the `spoiler` property.
    pub fn spoiler(mut self, spoiler: bool) -> Self {
        self.spoiler = Some(spoiler);
        self
    }

    /// Removes the `spoiler` field.
    pub fn clear_spoiler(mut self) -> Self {
        self.spoiler = None;
        self
    }

    /// Sets the `size` property.
    pub fn size(mut self, size: ThumbnailSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Removes the `size` field.
    pub fn clear_size(mut self) -> Self {
        self.size = None;
        self
    }

    pub fn build(self) -> ApiThumbnailComponent {
        ApiThumbnailComponent {
            kind: ComponentType::Thumbnail,
            id: self.id,
            media: ApiUnfurledMediaItem {
                url: self.url,
                proxy_url: None,
                height: None,
                width: None,
                placeholder: None,
                placeholder_version: None,
                content_type: None,
                flags: None,
                attachment_id: None,
            },
            description: self.description,
            spoiler: self.spoiler,
            size: self.size,
        }
    }
}
