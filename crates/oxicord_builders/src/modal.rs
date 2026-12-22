use std::ops::RangeBounds;

use oxicord_api_types::v10::{
    components::{ApiComponent, ApiLabelComponent},
    interactions::RestInteractionResponseModal,
};

use crate::LabelBuilder;

/// Builder for modals.
///
/// See <https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-modal>
#[derive(Debug)]
pub struct ModalBuilder {
    custom_id: String,
    title: String,
    components: Vec<ApiComponent>,
}

impl ModalBuilder {
    pub fn new(custom_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            title: title.into(),
            components: Vec::new(),
        }
    }

    /// Sets the `custom_id`.
    pub fn custom_id(mut self, custom_id: impl Into<String>) -> Self {
        self.custom_id = custom_id.into();
        self
    }

    /// Sets the `title`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Adds a component to the modal.
    pub fn component(mut self, component: impl Into<ApiComponent>) -> Self {
        self.components.push(component.into());
        self
    }

    /// Sets the components, replacing any previously set.
    pub fn components(mut self, components: Vec<impl Into<ApiComponent>>) -> Self {
        self.components = components.into_iter().map(Into::into).collect();
        self
    }

    /// Clears all components.
    pub fn clear_components(mut self) -> Self {
        self.components.clear();
        self
    }

    /// Adds a label component.
    pub fn label(mut self, option: impl Into<ApiLabelComponent>) -> Self {
        self.components.push(ApiComponent::Label(option.into()));
        self
    }

    /// Adds a label component.
    pub fn label_with<F>(
        mut self,
        label: impl Into<String>,
        component: impl Into<ApiComponent>,
        f: F,
    ) -> Self
    where
        F: FnOnce(LabelBuilder) -> LabelBuilder,
    {
        self.components.push(ApiComponent::Label(
            f(LabelBuilder::new(label, component)).build(),
        ));
        self
    }

    /// Sets the labels, replacing any previously set components.
    pub fn labels<I, O>(mut self, labels: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<ApiLabelComponent>,
    {
        self.components = labels
            .into_iter()
            .map(|label| ApiComponent::Label(label.into()))
            .collect();
        self
    }

    /// Replaces, removes, or inserts options in the specified range, like Vec::splice.
    pub fn splice_labels<R, I, O>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = O>,
        O: Into<ApiLabelComponent>,
    {
        self.components.splice(
            range,
            replace_with
                .into_iter()
                .map(|label| ApiComponent::Label(label.into())),
        );
        self
    }

    /// Build the modal.
    pub fn build(self) -> RestInteractionResponseModal {
        RestInteractionResponseModal {
            custom_id: self.custom_id,
            title: self.title,
            components: self.components,
        }
    }
}

impl From<ModalBuilder> for RestInteractionResponseModal {
    fn from(builder: ModalBuilder) -> Self {
        builder.build()
    }
}
