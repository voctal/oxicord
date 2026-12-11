use std::ops::RangeBounds;

use oxicord_api_types::v10::components::{
    ApiMediaGalleryComponent, ApiMediaGalleryItem, ApiUnfurledMediaItem, ComponentType,
};

/// Builder for media galleries.
///
/// See <https://docs.discord.com/developers/components/reference#media-gallery>
#[derive(Debug)]
pub struct MediaGalleryBuilder {
    id: Option<i32>,
    items: Vec<ApiMediaGalleryItem>,
}

impl MediaGalleryBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            items: Vec::new(),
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

    /// Adds a single item to the gallery.
    pub fn item(mut self, item: impl Into<ApiMediaGalleryItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds a media URL to the gallery (max 10).
    pub fn item_from_url(mut self, url: impl Into<String>) -> Self {
        self.items.push(MediaGalleryItemBuilder::new(url).build());
        self
    }

    /// Adds a configured item to the gallery (max 10).
    pub fn item_with<F>(mut self, url: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(MediaGalleryItemBuilder) -> MediaGalleryItemBuilder,
    {
        self.items
            .push(f(MediaGalleryItemBuilder::new(url)).build());
        self
    }

    /// Sets the gallery items, replacing any previously set.
    pub fn items<I, T>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<ApiMediaGalleryItem>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Removes all gallery items.
    pub fn clear_items(mut self) -> Self {
        self.items.clear();
        self
    }

    /// Removes, replaces, or inserts media gallery items in range, like Vec::splice.
    pub fn splice_items<R, I, T>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = T>,
        T: Into<ApiMediaGalleryItem>,
    {
        self.items
            .splice(range, replace_with.into_iter().map(Into::into));
        self
    }

    pub fn build(self) -> ApiMediaGalleryComponent {
        ApiMediaGalleryComponent {
            component_type: ComponentType::MediaGallery,
            id: self.id,
            items: self.items,
        }
    }
}

/// Builder for media gallery items.
///
/// See <https://docs.discord.com/developers/components/reference#media-gallery>
#[derive(Debug)]
pub struct MediaGalleryItemBuilder {
    url: String,
    description: Option<String>,
    spoiler: Option<bool>,
}

impl MediaGalleryItemBuilder {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            description: None,
            spoiler: None,
        }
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

    pub fn build(self) -> ApiMediaGalleryItem {
        ApiMediaGalleryItem {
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
        }
    }
}

impl From<MediaGalleryItemBuilder> for ApiMediaGalleryItem {
    fn from(builder: MediaGalleryItemBuilder) -> Self {
        builder.build()
    }
}
