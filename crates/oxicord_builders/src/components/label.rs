use oxicord_api_types::v10::components::{ApiComponent, ApiLabelComponent, ComponentType};

use crate::{
    ChannelSelectBuilder, CheckboxBuilder, CheckboxGroupBuilder, ColorPickerBuilder,
    FileUploadBuilder, MentionableSelectBuilder, RadioGroupBuilder, RoleSelectBuilder,
    StringSelectBuilder, TextInputBuilder, UserSelectBuilder,
};

/// Builder for labels.
///
/// See <https://docs.discord.com/developers/components/reference#label>
#[derive(Debug)]
pub struct LabelBuilder {
    id: Option<i32>,
    label: String,
    description: Option<String>,
    component: Box<ApiComponent>,
}

impl LabelBuilder {
    pub fn new(label: impl Into<String>, component: impl Into<ApiComponent>) -> Self {
        Self {
            id: None,
            label: label.into(),
            description: None,
            component: Box::new(component.into()),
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

    /// Removes the `description` field.
    pub fn clear_description(mut self) -> Self {
        self.description = None;
        self
    }

    /// Sets the `component`.
    pub fn component(mut self, component: impl Into<ApiComponent>) -> Self {
        self.component = Box::new(component.into());
        self
    }

    impl_component_builder_methods! {
        set component {
            /// Sets a text input component to this label.
            text_input_with(custom_id: impl Into<String>): TextInputBuilder = TextInputBuilder::new(custom_id) => TextInput;
            /// Sets a string select component to this label.
            string_select_with(custom_id: impl Into<String>): StringSelectBuilder = StringSelectBuilder::new(custom_id) => StringSelect;
            /// Sets a user select component to this label.
            user_select_with(custom_id: impl Into<String>): UserSelectBuilder = UserSelectBuilder::new(custom_id) => UserSelect;
            /// Sets a role select component to this label.
            role_select_with(custom_id: impl Into<String>): RoleSelectBuilder = RoleSelectBuilder::new(custom_id) => RoleSelect;
            /// Sets a mentionable select component to this label.
            mentionable_select_with(custom_id: impl Into<String>): MentionableSelectBuilder = MentionableSelectBuilder::new(custom_id) => MentionableSelect;
            /// Sets a channel select component to this label.
            channel_select_with(custom_id: impl Into<String>): ChannelSelectBuilder = ChannelSelectBuilder::new(custom_id) => ChannelSelect;
            /// Sets a file upload component to this label.
            file_upload_with(custom_id: impl Into<String>): FileUploadBuilder = FileUploadBuilder::new(custom_id) => FileUpload;
            /// Sets a radio group component to this label.
            radio_group_with(custom_id: impl Into<String>): RadioGroupBuilder = RadioGroupBuilder::new(custom_id) => RadioGroup;
            /// Sets a checkbox group component to this label.
            checkbox_group_with(custom_id: impl Into<String>): CheckboxGroupBuilder = CheckboxGroupBuilder::new(custom_id) => CheckboxGroup;
            /// Sets a checkbox component to this label.
            checkbox_with(custom_id: impl Into<String>): CheckboxBuilder = CheckboxBuilder::new(custom_id) => Checkbox;
            /// Sets a color picker component to this label.
            color_picker_with(custom_id: impl Into<String>): ColorPickerBuilder = ColorPickerBuilder::new(custom_id) => ColorPicker;
        }
    }

    /// Build the component.
    pub fn build(self) -> ApiLabelComponent {
        ApiLabelComponent {
            kind: ComponentType::Label,
            id: self.id,
            label: self.label,
            description: self.description,
            component: self.component,
        }
    }
}
