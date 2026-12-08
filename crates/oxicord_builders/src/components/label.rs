// TODO: add missing components.

use oxicord_api_types::v10::components::{ApiComponent, ApiLabelComponent, ComponentType};

use crate::{
    CheckboxBuilder, CheckboxGroupBuilder, FileUploadBuilder, MentionableSelectBuilder,
    RadioGroupBuilder, StringSelectBuilder, TextInputBuilder,
};

/// Builder for labels.
#[derive(Debug)]
pub struct LabelBuilder {
    id: Option<i32>,
    label: String,
    description: Option<String>,
    component: Box<ApiComponent>,
}

impl LabelBuilder {
    pub fn new(label: impl Into<String>, component: impl Into<Box<ApiComponent>>) -> Self {
        Self {
            id: None,
            label: label.into(),
            description: None,
            component: component.into(),
        }
    }

    /// Sets the `id`.
    pub fn id(mut self, id: Option<i32>) -> Self {
        self.id = id;
        self
    }

    /// Sets the `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets the `description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a checkbox component to this label.
    pub fn checkbox<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(CheckboxBuilder) -> CheckboxBuilder,
    {
        self.component = Box::new(ApiComponent::Checkbox(
            f(CheckboxBuilder::new(custom_id)).build(),
        ));
        self
    }

    /// Sets a checkbox group component to this label.
    pub fn checkbox_group<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(CheckboxGroupBuilder) -> CheckboxGroupBuilder,
    {
        self.component = Box::new(ApiComponent::CheckboxGroup(
            f(CheckboxGroupBuilder::new(custom_id)).build(),
        ));
        self
    }

    /// Sets a file upload component to this label.
    pub fn file_upload<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(FileUploadBuilder) -> FileUploadBuilder,
    {
        self.component = Box::new(ApiComponent::FileUpload(
            f(FileUploadBuilder::new(custom_id)).build(),
        ));
        self
    }

    /// Sets a mentionable select component to this label.
    pub fn mentionable_select<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(MentionableSelectBuilder) -> MentionableSelectBuilder,
    {
        self.component = Box::new(ApiComponent::MentionableSelect(
            f(MentionableSelectBuilder::new(custom_id)).build(),
        ));
        self
    }

    // Sets a radio group component to this label.
    pub fn radio_group<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(RadioGroupBuilder) -> RadioGroupBuilder,
    {
        self.component = Box::new(ApiComponent::RadioGroup(
            f(RadioGroupBuilder::new(custom_id)).build(),
        ));
        self
    }

    // Sets a string select component to this label.
    pub fn string_select<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(StringSelectBuilder) -> StringSelectBuilder,
    {
        self.component = Box::new(ApiComponent::StringSelect(
            f(StringSelectBuilder::new(custom_id)).build(),
        ));
        self
    }

    // Sets a text input component to this label.
    pub fn text_input<F>(mut self, custom_id: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(TextInputBuilder) -> TextInputBuilder,
    {
        self.component = Box::new(ApiComponent::TextInput(
            f(TextInputBuilder::new(custom_id)).build(),
        ));
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiLabelComponent {
        ApiLabelComponent {
            component_type: ComponentType::Label,
            id: self.id,
            label: self.label,
            description: self.description,
            component: self.component,
        }
    }
}
