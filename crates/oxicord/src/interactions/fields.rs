use oxicord_api_types::v10::{
    channel::{ApiAttachment, ApiChannel},
    guild::ApiPartialGuildMember,
    interactions::{ApiModalSubmitComponent, ApiModalSubmitInteractionData, ApiResolvedData},
    role::ApiRole,
    user::ApiUser,
};

use super::Mentionable;

/// An utility to get submitted modal fields.
#[derive(Clone, Copy)]
pub struct ModalFields<'a> {
    data: &'a ApiModalSubmitInteractionData,
}

impl<'a> ModalFields<'a> {
    pub(crate) fn new(data: &'a ApiModalSubmitInteractionData) -> Self {
        Self { data }
    }

    /// Finds a submitted component by custom ID.
    pub fn get(&self, custom_id: &str) -> Option<&'a ApiModalSubmitComponent> {
        fn find<'a>(
            component: &'a ApiModalSubmitComponent,
            id: &str,
        ) -> Option<&'a ApiModalSubmitComponent> {
            use ApiModalSubmitComponent::*;
            let current = match component {
                ActionRow(row) => return row.components.iter().find_map(|child| find(child, id)),
                Label(label) => return find(&label.component, id),
                StringSelect(field) => &field.custom_id,
                TextInput(field) => &field.custom_id,
                UserSelect(field) => &field.custom_id,
                RoleSelect(field) => &field.custom_id,
                MentionableSelect(field) => &field.custom_id,
                ChannelSelect(field) => &field.custom_id,
                FileUpload(field) => &field.custom_id,
                RadioGroup(field) => &field.custom_id,
                CheckboxGroup(field) => &field.custom_id,
                Checkbox(field) => &field.custom_id,
                ColorPicker(field) => &field.custom_id,
                _ => return None,
            };
            (current == id).then_some(component)
        }
        self.data
            .components
            .iter()
            .find_map(|component| find(component, custom_id))
    }
}

macro_rules! field_value {
    ($method:ident, $variant:ident, $ty:ty, $field:ident => $value:expr) => {
        impl<'a> ModalFields<'a> {
            #[doc = concat!("Gets the submitted `", stringify!($variant), "` value.")]
            pub fn $method(&self, custom_id: &str) -> Option<$ty> {
                match self.get(custom_id)? {
                    ApiModalSubmitComponent::$variant($field) => Some($value),
                    _ => None,
                }
            }
        }
    };
}

field_value!(get_text_input, TextInput, &'a str, field => field.value.as_str());
field_value!(get_string_select, StringSelect, &'a [String], field => field.values.as_slice());
field_value!(get_checkbox_group, CheckboxGroup, &'a [String], field => field.values.as_slice());
field_value!(get_checkbox, Checkbox, bool, field => field.value);

impl<'a> ModalFields<'a> {
    /// Returns the selected radio value, if one was selected.
    pub fn get_radio_group(&self, custom_id: &str) -> Option<&'a str> {
        match self.get(custom_id)? {
            ApiModalSubmitComponent::RadioGroup(field) => field.value.as_deref(),
            _ => None,
        }
    }

    /// Returns the selected RGB color, if one was selected.
    pub fn get_color_picker(&self, custom_id: &str) -> Option<u32> {
        match self.get(custom_id)? {
            ApiModalSubmitComponent::ColorPicker(field) => field.value,
            _ => None,
        }
    }

    /// Returns resolved data supplied with the submission.
    pub fn resolved(&self) -> Option<&'a ApiResolvedData> {
        self.data.resolved.as_ref()
    }
}

macro_rules! resolved_fields {
    ($method:ident, $variant:ident, $ty:ty, $map:ident) => {
        impl<'a> ModalFields<'a> {
            #[doc = concat!("Gets the resolved `", stringify!($variant), "` selections. Returns None if any selection cannot be resolved.")]
            pub fn $method(&self, custom_id: &str) -> Option<Vec<&'a $ty>> {
                let ApiModalSubmitComponent::$variant(field) = self.get(custom_id)? else {
                    return None;
                };
                if field.values.is_empty() {
                    return Some(Vec::new());
                }
                let map = self.resolved()?.$map.as_ref()?;
                field.values.iter().map(|id| map.get(&id.cast())).collect()
            }
        }
    };
}

resolved_fields!(get_selected_users, UserSelect, ApiUser, users);
resolved_fields!(
    get_selected_members,
    UserSelect,
    ApiPartialGuildMember,
    members
);
resolved_fields!(get_selected_roles, RoleSelect, ApiRole, roles);
resolved_fields!(get_selected_channels, ChannelSelect, ApiChannel, channels);
resolved_fields!(get_uploaded_files, FileUpload, ApiAttachment, attachments);

impl<'a> ModalFields<'a> {
    /// Resolves selected users and roles in submission order.
    pub fn get_selected_mentionables(&self, custom_id: &str) -> Option<Vec<Mentionable<'a>>> {
        let ApiModalSubmitComponent::MentionableSelect(field) = self.get(custom_id)? else {
            return None;
        };

        if field.values.is_empty() {
            return Some(Vec::new());
        }

        let resolved = self.resolved()?;
        field
            .values
            .iter()
            .map(|id| {
                if let Some(user) = resolved.users.as_ref().and_then(|map| map.get(&id.cast())) {
                    return Some(Mentionable::User(user));
                }
                resolved
                    .roles
                    .as_ref()
                    .and_then(|map| map.get(&id.cast()))
                    .map(Mentionable::Role)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_fields_and_preserves_empty_selections() {
        let data: ApiModalSubmitInteractionData = serde_json::from_str(r#"{
            "custom_id": "form",
            "components": [
                {"type": 18, "id": 1, "component": {"type": 4, "id": 2, "custom_id": "name", "value": "Ada"}},
                {"type": 1, "id": 3, "components": [
                    {"type": 22, "id": 4, "custom_id": "choices", "values": []}
                ]},
                {"type": 21, "id": 5, "custom_id": "radio", "value": null},
                {"type": 23, "id": 6, "custom_id": "agree", "value": false},
                {"type": 6, "id": 7, "custom_id": "roles", "values": []},
                {"type": 19, "id": 8, "custom_id": "files", "values": ["123"]}
            ]
        }"#).unwrap();
        let fields = ModalFields::new(&data);
        assert_eq!(fields.get_text_input("name"), Some("Ada"));
        assert_eq!(fields.get_checkbox_group("choices"), Some([].as_slice()));
        assert_eq!(fields.get_radio_group("radio"), None);
        assert_eq!(fields.get_checkbox("agree"), Some(false));
        assert!(fields.get_selected_roles("roles").unwrap().is_empty());
        assert!(fields.get_uploaded_files("files").is_none());
        assert!(fields.get_text_input("agree").is_none());
        assert!(fields.get("missing").is_none());
    }
}
